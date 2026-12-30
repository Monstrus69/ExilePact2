//! The app: its settings, its prices, what the watch saw and the one view both
//! windows draw.
//!
//! Every change ends in [`App::send`], which puts the label window where the
//! state wants it, builds a view and hands it to the shell, all under one lock:
//! views go out one at a time, an older one never lands after a newer one, and
//! a view has labels only while their window is up. A view like the last one
//! sent is not sent again. The lock over the state is never held while the
//! shell is called, but for its clocks.
//!
//! What the watch tells ([`App::watched`]) counts only under the switch it
//! looked by ([`App::permit`]): a look that was under way when the switch went
//! off brings no label back.
//!
//! The other switch, *Get prices*, is the permission to ask GGG. Whether a
//! request goes out is decided in one step with the switch's move, under the
//! state's lock ([`Prices::ask_anew`]), so that many moves at once are one
//! request; and the request's own thread looks at the switch once more right
//! before it sends ([`App::may_still_ask`]).
//!
//! The third, *Automatically check for updates*, is the permission to ask
//! GitHub by itself; everything about updates is in [`updates`].

mod updates;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use eh_core::{Memory, Rewards};
use eh_watch::{ListReader, PixelRect};
use ep_prices::PriceTable;
use ep_update::{turned_line, AppSettingsView, Updater, Version};
use serde_json::Value;

use crate::glue::{CallFailed, Screen, Shell};
use crate::league::offered;
use crate::list::{Judged, PricesNow, ShownRunes, Whys};
use crate::prices::{read_reply, Prices};
use crate::settings::{read_patch, Settings};
use crate::store::{Store, StoreError};
use crate::view::{Labels, LastList, Line, NoPrices, PricesState, ScreenBox, Status, Task, View};
use crate::watch::{self, Watch, Watched};

pub use updates::UpdateSetup;

/// How often the app looks whether the prices' age reads differently, and
/// whether an update check is due.
pub const TICK_EVERY: Duration = Duration::from_secs(60);
/// How long [`App::shutdown`] waits for the watch's thread to end.
pub const WATCH_STOP_DEADLINE: Duration = Duration::from_secs(2);

/// What the app needs to look at the game: the screen, and what finds the
/// list in a copy of it.
pub struct Looking {
    pub screen: Box<dyn Screen>,
    pub reader: Box<dyn ListReader>,
}

/// What an [`App`] is made of.
pub struct AppConfig {
    /// Without one the app runs on its defaults, saves nothing and has no log
    /// file; why goes to standard error.
    pub store: Result<Store, StoreError>,
    pub shell: Arc<dyn Shell>,
    /// `1.0.0`.
    pub version: String,
    /// `None`: the app never looks at the screen, whatever the switch says.
    pub looking: Option<Looking>,
    pub updates: UpdateSetup,
}

/// What changes while the app runs.
struct State {
    settings: Settings,
    /// Counts the moves of *Label the combinations* ([`App::permit`]).
    moves: u64,
    /// What the app holds. What it may use and show of that is for
    /// [`State::prices_now`], [`State::leagues`] and [`State::prices_line`] to
    /// say.
    prices: Prices,
    /// What the watch told last, while the switch was on.
    watched: Watched,
    /// The watch's thread is gone, and nothing looks at the game any more.
    watch_broke: bool,
    /// Where the label window is up. Written under the lock views go out under.
    window: Option<ScreenBox>,
    /// The last look found the label window elsewhere ([`App::labels_are`]).
    window_astray: bool,
    /// The label window's call that failed, by its own name, until one works.
    window_failed: Option<String>,
    /// The label window was shown once, and no call about it failed since.
    window_worked: bool,
}

/// Before the first look, and from the switch's move to the next one.
fn not_looked() -> Watched {
    Watched {
        status: Status::NotInFront,
        list: None,
        beside: None,
        up: false,
    }
}

impl State {
    /// The prices of the league chosen, for whatever uses one: none with the
    /// switch off, whatever the app holds.
    fn prices_now(&self) -> PricesNow<'_> {
        if !self.settings.prices {
            return Err(NoPrices::Off);
        }
        self.prices.of(&self.settings.league)
    }

    /// The leagues offered: with the switch off the one chosen alone, since the
    /// others' names are the answer's.
    fn leagues(&self) -> Vec<String> {
        let answered: &[String] = if self.settings.prices {
            self.prices.leagues()
        } else {
            &[]
        };
        offered(answered, &self.settings.league)
    }

    fn prices_line(&self, now: u64) -> Line {
        let league = &self.settings.league;
        if !self.settings.prices {
            let off = PricesState::None {
                why: NoPrices::Off,
                hour_end: "",
                league,
            };
            return off.line();
        }
        self.prices.line(league, now)
    }

    /// The last list by the prices there are now.
    fn judged(&self) -> Option<Judged<'_>> {
        let list = self.watched.list.as_ref()?;
        Some(Judged::of(&list.memory, &list.runes, self.prices_now()))
    }

    /// The labels of the rows on the screen, up or not; `None` without room.
    fn labels(&self) -> Option<Labels> {
        self.judged()?.labels(self.watched.beside.as_ref()?)
    }

    /// The labels that have to be up now.
    fn wanted(&self) -> Option<Labels> {
        let up = self.settings.enabled && self.watched.up;
        up.then(|| self.labels()).flatten()
    }

    /// The first that holds, in the design's order (§ "When the app cannot
    /// look or read").
    fn status(&self) -> Status {
        let failed = |task, call: &str| Status::CallFailed {
            task,
            call: call.to_string(),
        };
        if !self.settings.enabled {
            return Status::Off;
        }
        if self.watch_broke {
            return failed(Task::SeeTheGame, "the app's own watch");
        }
        let told = &self.watched.status;
        match (told, &self.window_failed) {
            (Status::NoEnglishOcr | Status::CallFailed { .. }, _) => return told.clone(),
            (_, Some(call)) => return failed(Task::ShowTheLabels, call),
            (Status::UnplacedSize { .. } | Status::BlackCopies, _)
            | (Status::NoRowsFound | Status::NoTextRead { .. } | Status::Unsettled, _) => {
                return told.clone()
            }
            _ => {}
        }
        let Some(beside) = &self.watched.beside else {
            return told.clone();
        };
        match self.labels() {
            None => Status::NoRoom,
            Some(_) if self.window_worked => Status::Labels {
                count: beside.place.rows.len(),
            },
            // The rows are read, and no label window was ever seen to work.
            Some(_) => told.clone(),
        }
    }
}

/// The watch's thread, as long as the app runs.
struct Watching {
    /// A message is a look before its time; dropped to end the thread.
    wake: Sender<()>,
    /// Hung up by the thread as it ends.
    ended: Receiver<()>,
}

/// See the module.
pub struct App {
    shell: Arc<dyn Shell>,
    store: Option<Store>,
    version: String,
    looking: Mutex<Option<Looking>>,
    state: Mutex<State>,
    /// The last view sent, and the lock views go out under.
    sent: Mutex<Option<View>>,
    /// Checks and installs, behind a lock of its own that calls nothing.
    updater: Updater,
    /// The same as `sent`, for what the section *Updates* shows.
    sent_app_settings: Mutex<Option<AppSettingsView>>,
    /// An install put a new version in place and asked for it to be started.
    restart_requested: AtomicBool,
    /// Held while the settings are written, so the newest are written last.
    saving: Mutex<()>,
    started: AtomicBool,
    stopped: AtomicBool,
    /// Dropped to end the slow tick.
    ticking: Mutex<Option<Sender<()>>>,
    watching: Mutex<Option<Watching>>,
    start: Duration,
}

fn on_the_screen(b: ScreenBox) -> PixelRect {
    let far = |start: i32, length: u32| start.saturating_add_unsigned(length);
    PixelRect::new(b.left, b.top, far(b.left, b.width), far(b.top, b.height))
}

fn screen_box(r: PixelRect) -> ScreenBox {
    ScreenBox {
        left: r.left,
        top: r.top,
        width: r.width().unsigned_abs(),
        height: r.height().unsigned_abs(),
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

fn on_or_off(on: bool) -> &'static str {
    if on {
        "on"
    } else {
        "off"
    }
}

/// One line in the store's log; on standard error when there is no log or it
/// cannot be written.
fn write_line(store: Option<&Store>, line: &str) {
    if !store.is_some_and(|s| s.diag().write(line).is_ok()) {
        eprintln!("expedition-helper: {line}");
    }
}

impl App {
    /// The app with its saved settings, before anything runs. A settings file
    /// that does not read is said in the log, and the defaults are used.
    pub fn new(config: AppConfig) -> Arc<App> {
        let AppConfig {
            store,
            shell,
            version,
            looking,
            updates,
        } = config;
        let running = Version::of_package(&version);
        let store = match store {
            Ok(store) => Some(store),
            Err(e) => {
                eprintln!("expedition-helper: {e}");
                None
            }
        };
        let settings = match store.as_ref().map(Store::load_settings) {
            Some(Ok(Some(file))) => Settings::load(&file),
            Some(Err(e)) => {
                write_line(store.as_ref(), &format!("error: settings: {e}"));
                Settings::default()
            }
            Some(Ok(None)) | None => Settings::default(),
        };
        let state = State {
            settings,
            moves: 0,
            prices: Prices::NotAsked,
            watched: not_looked(),
            watch_broke: false,
            window: None,
            window_astray: false,
            window_failed: None,
            window_worked: false,
        };
        Arc::new(App {
            start: shell.steady(),
            shell,
            store,
            version,
            looking: Mutex::new(looking),
            state: Mutex::new(state),
            sent: Mutex::new(None),
            updater: Updater::new(updates.product, running, updates.config),
            sent_app_settings: Mutex::new(None),
            restart_requested: AtomicBool::new(false),
            saving: Mutex::new(()),
            started: AtomicBool::new(false),
            stopped: AtomicBool::new(false),
            ticking: Mutex::new(None),
            watching: Mutex::new(None),
        })
    }

    /// Starts the run: the log's start line, a price request if *Get prices* is
    /// on, an update check if *Automatically check for updates* is, the slow tick
    /// and the watch, each of the four on a thread of its own. Only the first
    /// call does anything.
    pub fn start(self: &Arc<Self>) {
        if self.started.swap(true, Ordering::SeqCst) {
            return;
        }
        let (settings, asking, check) = {
            let mut s = lock(&self.state);
            // A page that turned the switch on before this has asked already.
            let asks = s.settings.prices && s.prices == Prices::NotAsked;
            let asking = asks.then(|| s.prices.ask_anew(self.shell.now_utc()));
            (s.settings.clone(), asking, self.begin_automatic(&s))
        };
        self.diag(&format!(
            "start: Expedition Helper {}, labels {}, prices {}, update checks {}, theme {}, screen {}",
            self.version,
            on_or_off(settings.enabled),
            on_or_off(settings.prices),
            on_or_off(settings.check_updates),
            settings.theme.name(),
            if lock(&self.looking).is_some() {
                "given"
            } else {
                "none"
            },
        ));
        if let Some(asking) = asking {
            self.ask(asking);
        }
        self.check(false, check);
        self.tick_slowly();
        self.watch_the_game();
        self.send();
    }

    /// The watch over the screen the app was given, for a caller that ticks it
    /// itself; `None` without a screen, and once it was taken.
    /// [`App::start`] takes it, unless a test did before.
    pub fn watch(self: &Arc<Self>) -> Option<Watch> {
        let looking = lock(&self.looking).take()?;
        Some(Watch::new(self, looking))
    }

    /// Runs the watch on a thread of its own until the app stops.
    fn watch_the_game(self: &Arc<Self>) {
        let Some(watch) = self.watch() else { return };
        let (wake, woken) = channel();
        let (ending, ended) = channel::<()>();
        *lock(&self.watching) = Some(Watching { wake, ended });
        let app = Arc::downgrade(self);
        let watcher = move || {
            // Dropped, and so hung up, whichever way the thread ends.
            let _ending = ending;
            let ran = catch_unwind(AssertUnwindSafe(|| watch::run(watch, &woken)));
            if let (Err(_), Some(app)) = (ran, app.upgrade()) {
                app.lose_the_watch("it panicked");
            }
        };
        let spawned = std::thread::Builder::new()
            .name("watch".to_string())
            .spawn(watcher);
        if let Err(e) = spawned {
            self.lose_the_watch(&format!("no thread: {e}"));
        }
    }

    /// Nothing looks at the game any more: said on the status line, and no
    /// label stays behind.
    fn lose_the_watch(&self, why: &str) {
        self.diag(&format!(
            "error: watch: {why}; the app does not look again until it is started again"
        ));
        {
            let mut s = lock(&self.state);
            s.watch_broke = true;
            s.watched.beside = None;
            s.watched.up = false;
        }
        self.send();
    }

    /// Under which move of the switch the app may look at the game; `None`
    /// while it is off.
    pub(crate) fn permit(&self) -> Option<u64> {
        let s = lock(&self.state);
        s.settings.enabled.then_some(s.moves)
    }

    /// What a look came to. Dropped when the switch moved since `permit` was
    /// given.
    pub(crate) fn watched(&self, permit: u64, watched: Watched) {
        {
            let mut s = lock(&self.state);
            if !s.settings.enabled || s.moves != permit {
                return;
            }
            // The last list outlives the switch, and the watch may have none yet.
            let list = watched.list.clone().or_else(|| s.watched.list.take());
            s.watched = Watched { list, ..watched };
        }
        self.send();
    }

    /// Where the label window really is, by `ask`. What the app believed of it
    /// is set right by that, so that the next view sent puts the window where it
    /// has to be: a call can fail halfway, and other programs move and hide
    /// windows. Asked under the lock the window is moved under, or one on its
    /// way would pass for one astray.
    pub(crate) fn labels_are(
        &self,
        ask: impl FnOnce() -> Result<Option<PixelRect>, CallFailed>,
    ) -> Result<Option<PixelRect>, CallFailed> {
        let _still = lock(&self.sent);
        let place = ask()?;
        let news = {
            let mut s = lock(&self.state);
            let astray = s.window.map(on_the_screen) != place;
            s.window = place.map(screen_box);
            !std::mem::replace(&mut s.window_astray, astray) && astray
        };
        if news {
            self.diag("labels: their window is not where it was put");
        }
        Ok(place)
    }

    /// The log's line about the rows of `memory` that the last read shows, from
    /// `first` on, with why it did not read each of them or name its runes.
    pub(crate) fn list_line(
        &self,
        memory: &Memory<'static>,
        first: usize,
        whys: &[Whys],
    ) -> String {
        let s = lock(&self.state);
        Judged::of(memory, &ShownRunes::Waiting, s.prices_now()).log_line(first, whys)
    }

    pub(crate) fn steady(&self) -> Duration {
        self.shell.steady()
    }

    /// Sends the request decided on ([`Prices::ask_anew`]) on a thread of its
    /// own, which reads the answer; or says in the log why none is sent.
    fn ask(self: &Arc<Self>, decided: Result<u64, &str>) {
        let hour = match decided {
            Ok(hour) => hour,
            Err(why) => return self.diag(&format!("prices: nothing was asked, {why}")),
        };
        let app = Arc::downgrade(self);
        let shell = Arc::clone(&self.shell);
        self.diag(&format!("prices: asking for the hour starting {hour}"));
        let asker = move || {
            let from = shell.steady();
            if !app.upgrade().is_some_and(|app| app.may_still_ask()) {
                return;
            }
            let reply = shell.ask_for_hour(hour);
            let took = shell.steady().saturating_sub(from).as_millis();
            // Not held while the request ran, so a slow one keeps nothing alive.
            let Some(app) = app.upgrade() else { return };
            if app.stopped() {
                return;
            }
            // The league cannot change meanwhile: before the answer the saved
            // one is the only one offered.
            let league = lock(&app.state).settings.league.clone();
            let (prices, log) = read_reply(hour, reply, &league, Rewards::shipped());
            app.diag(&format!("prices: {log}, {took} ms"));
            // Kept with the switch off, too, for when it goes on again.
            lock(&app.state).prices = prices;
            app.send();
        };
        let spawned = std::thread::Builder::new()
            .name("prices".to_string())
            .spawn(asker);
        if let Err(e) = spawned {
            self.diag(&format!("error: prices: no thread: {e}"));
            lock(&self.state).prices = Prices::Failed {
                hour,
                why: NoPrices::NoAnswer,
            };
        }
    }

    /// Whether the request decided on may still go out, asked by its thread
    /// right before it sends. One that may not gives up its place, so that the
    /// switch asks anew the next time it goes on.
    fn may_still_ask(&self) -> bool {
        if self.stopped() {
            return false;
        }
        let may = {
            let mut s = lock(&self.state);
            if !s.settings.prices {
                s.prices = Prices::NotAsked;
            }
            s.settings.prices
        };
        if !may {
            self.diag("prices: not sent, they were switched off first");
        }
        may
    }

    /// Runs [`App::tick`] every [`TICK_EVERY`] until the app stops.
    fn tick_slowly(self: &Arc<Self>) {
        let (hold, ended) = channel::<()>();
        *lock(&self.ticking) = Some(hold);
        let app = Arc::downgrade(self);
        let ticker = move || {
            while ended.recv_timeout(TICK_EVERY) == Err(RecvTimeoutError::Timeout) {
                match app.upgrade() {
                    Some(app) => app.tick(),
                    None => return,
                }
            }
        };
        let spawned = std::thread::Builder::new()
            .name("tick".to_string())
            .spawn(ticker);
        if let Err(e) = spawned {
            self.diag(&format!("error: tick: no thread: {e}"));
        }
    }

    /// Sends the view if it reads differently by now, the prices' age, and checks
    /// for updates if that is due.
    pub fn tick(self: &Arc<Self>) {
        self.check_if_due();
        self.send();
    }

    /// Everything both windows show, as it stands now.
    pub fn view(&self) -> View {
        let now = self.shell.now_utc();
        let s = lock(&self.state);
        let Settings {
            enabled,
            prices: prices_on,
            league,
            theme,
            check_updates: _,
        } = s.settings.clone();
        View {
            theme,
            version: self.version.clone(),
            enabled,
            prices_on,
            league,
            leagues: s.leagues(),
            prices: s.prices_line(now),
            status: s.status().line(),
            last: match s.judged() {
                Some(list) => list.last_list(),
                None => LastList::nothing_read(prices_on),
            },
            labels: s.wanted().filter(|l| s.window == Some(l.window)),
        }
    }

    /// The prices of the league chosen; `None` with the switch off, while they
    /// are asked for and when there are none.
    pub fn prices(&self) -> Option<PriceTable> {
        lock(&self.state).prices_now().ok().flatten().cloned()
    }

    /// Changes settings, saves them and tells the pages; *Get prices* going on
    /// asks for them, and *Automatically check for updates* going on checks if
    /// that is due. A patch that does not fit is refused whole, with the
    /// reason; so is a league that is not offered, since the app could not say
    /// what the answer holds for it.
    pub fn update_settings(self: &Arc<Self>, patch: &Value) -> Result<(), String> {
        let patch = read_patch(patch)?;
        let mut moved = false;
        // Where *Get prices* moved to, and what was decided with it.
        let mut switched = None;
        let mut asking = None;
        // The same for *Automatically check for updates*.
        let mut turned = None;
        {
            let mut s = lock(&self.state);
            if let Some(league) = patch.league {
                if !s.leagues().contains(&league) {
                    return Err("that league is not offered".to_string());
                }
                s.settings.league = league;
            }
            if let Some(enabled) = patch.enabled {
                moved = s.settings.enabled != enabled;
                s.settings.enabled = enabled;
            }
            if moved {
                // Whatever failed is forgotten, but for the missing OCR, which
                // is asked for once a run.
                s.moves += 1;
                s.window_failed = None;
                let before = std::mem::replace(&mut s.watched, not_looked());
                s.watched.list = before.list;
                if before.status == Status::NoEnglishOcr {
                    s.watched.status = before.status;
                }
            }
            if let Some(on) = patch.prices.filter(|on| *on != s.settings.prices) {
                s.settings.prices = on;
                switched = Some(on);
                asking = on.then(|| s.prices.ask_anew(self.shell.now_utc()));
            }
            if let Some(on) = patch
                .check_updates
                .filter(|on| *on != s.settings.check_updates)
            {
                s.settings.check_updates = on;
                turned = Some((on, self.begin_automatic(&s)));
            }
            if let Some(theme) = patch.theme {
                s.settings.theme = theme;
            }
        }
        if let Some(on) = switched {
            self.diag(&format!("prices: switched {}", on_or_off(on)));
        }
        if let Some(asking) = asking {
            self.ask(asking);
        }
        if let Some((on, check)) = turned {
            self.diag(turned_line(on));
            self.check(false, check);
            self.send_app_settings();
        }
        self.save();
        self.send();
        if let (true, Some(watching)) = (moved, &*lock(&self.watching)) {
            // A thread that is gone has said so.
            let _ = watching.wake.send(());
        }
        Ok(())
    }

    /// Writes the settings as they are now. A failure is logged, and the
    /// change holds for this run.
    fn save(&self) {
        let _one = lock(&self.saving);
        let file = lock(&self.state).settings.to_file();
        if let Some(Err(e)) = self.store.as_ref().map(|s| s.save_settings(&file)) {
            self.diag(&format!("error: settings: {e}"));
        }
    }

    /// Puts the label window where it belongs, then hands the shell the view as
    /// it is now, unless it is the last one sent or the app has stopped.
    fn send(&self) {
        let mut sent = lock(&self.sent);
        if self.stopped() {
            return;
        }
        self.put_the_labels();
        let view = self.view();
        if sent.as_ref() != Some(&view) {
            if sent.as_ref().is_none_or(|v| v.status != view.status) {
                self.diag(&format!("status: {}", view.status.text));
            }
            self.shell.send_view(&view);
            *sent = Some(view);
        }
    }

    /// Shows, moves or hides the label window, if it is not as it has to be.
    /// Called under the lock views go out under. One that failed is tried again
    /// the next time, a look later at most.
    fn put_the_labels(&self) {
        let (at, to) = {
            let s = lock(&self.state);
            (s.window, s.wanted().map(|l| l.window))
        };
        if at == to {
            return;
        }
        let outcome = match (at, to) {
            (None, Some(to)) => self.shell.show_labels(on_the_screen(to)),
            (Some(_), Some(to)) => self.shell.move_labels(on_the_screen(to)),
            (_, None) => self.shell.hide_labels(),
        };
        let (at, failed) = match outcome {
            Ok(()) => (to, None),
            // One that did not follow would stand beside the wrong rows.
            Err(e) => {
                let still_up = to.is_none() || self.shell.hide_labels().is_err();
                (at.filter(|_| still_up), Some(e))
            }
        };
        let news = {
            let mut s = lock(&self.state);
            let call = failed.as_ref().map(|e| e.call.clone());
            let news = s.window_failed != call;
            s.window = at;
            s.window_worked = failed.is_none() && (s.window_worked || to.is_some());
            s.window_failed = call;
            news
        };
        // While the app closes its windows cannot be reached, which is no fault.
        if let (true, Some(e), false) = (news, failed, self.stopped()) {
            self.diag(&format!("error: labels: {e}"));
        }
    }

    /// Whether the run has ended, or is about to ([`App::shutdown`]).
    pub fn stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }

    /// Ends the run: the watch, within [`WATCH_STOP_DEADLINE`], then the log's
    /// stop line, and nothing of the app after it. A request that is still out is
    /// left to end on its own, and its answer is dropped. An install that runs is
    /// told to stop and not waited for; what it leaves is removed at the next
    /// start.
    pub fn shutdown(&self) {
        if self.stopped.swap(true, Ordering::SeqCst) {
            return;
        }
        self.updater.stop();
        lock(&self.ticking).take();
        let watching = lock(&self.watching).take();
        if let Some(Watching { wake, ended }) = watching {
            drop(wake);
            if ended.recv_timeout(WATCH_STOP_DEADLINE) == Err(RecvTimeoutError::Timeout) {
                self.diag(&format!(
                    "error: watch: it did not end within {} ms",
                    WATCH_STOP_DEADLINE.as_millis()
                ));
            }
        }
        let ran = self.shell.steady().saturating_sub(self.start).as_secs();
        self.diag(&format!("stop: after {ran} s"));
    }

    /// Writes one line to the log. It never holds text read off the screen,
    /// nor the name of a league.
    pub fn diag(&self, line: &str) {
        write_line(self.store.as_ref(), line);
    }
}
