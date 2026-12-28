//! The app: its settings, its prices and the one view both windows draw.
//!
//! Every change ends in [`App::send`], which builds a view and hands it to the
//! shell under one lock, so views go out one at a time and an older one never
//! lands after a newer one; a view like the last one sent is not sent again.
//! The lock over the state is never held while the shell is called, but for
//! its clocks.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use eh_core::Rewards;
use eh_watch::ListReader;
use ep_prices::PriceTable;
use serde_json::Value;

use crate::glue::{Screen, Shell};
use crate::league::offered;
use crate::prices::{read_reply, Prices};
use crate::settings::{read_patch, Settings};
use crate::store::{Store, StoreError};
use crate::view::{Labels, LastList, NoPrices, Status, View};

/// How often the app looks whether the prices' age reads differently.
pub const TICK_EVERY: Duration = Duration::from_secs(60);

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
}

/// What changes while the app runs.
struct State {
    settings: Settings,
    prices: Prices,
    /// Said while the switch is on; off has its own line.
    status: Status,
    last: LastList,
    labels: Option<Labels>,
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
    /// Held while the settings are written, so the newest are written last.
    saving: Mutex<()>,
    started: AtomicBool,
    stopped: AtomicBool,
    /// Dropped to end the slow tick.
    ticking: Mutex<Option<Sender<()>>>,
    start: Duration,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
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
        } = config;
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
            prices: Prices::at_start(shell.now_utc()),
            status: Status::NotInFront,
            last: LastList::nothing_read(),
            labels: None,
        };
        Arc::new(App {
            start: shell.steady(),
            shell,
            store,
            version,
            looking: Mutex::new(looking),
            state: Mutex::new(state),
            sent: Mutex::new(None),
            saving: Mutex::new(()),
            started: AtomicBool::new(false),
            stopped: AtomicBool::new(false),
            ticking: Mutex::new(None),
        })
    }

    /// Starts the run: the log's start line, the one price request and the
    /// slow tick, each of the two on a thread of its own. Only the first call
    /// does anything.
    pub fn start(self: &Arc<Self>) {
        if self.started.swap(true, Ordering::SeqCst) {
            return;
        }
        let (enabled, theme, asking) = {
            let s = lock(&self.state);
            let asking = match s.prices {
                Prices::Asking { hour } => Some(hour),
                _ => None,
            };
            (s.settings.enabled, s.settings.theme, asking)
        };
        self.diag(&format!(
            "start: Expedition Helper {}, labels {}, theme {}, screen {}",
            self.version,
            if enabled { "on" } else { "off" },
            theme.name(),
            if lock(&self.looking).is_some() {
                "given"
            } else {
                "none"
            },
        ));
        match asking {
            Some(hour) => self.ask(hour),
            None => self.diag(
                "prices: nothing was asked, the clock is behind the first hour there is to ask for",
            ),
        }
        self.tick_slowly();
        self.send();
    }

    /// Sends the request on a thread of its own, which reads the answer.
    fn ask(self: &Arc<Self>, hour: u64) {
        let app = Arc::downgrade(self);
        let shell = Arc::clone(&self.shell);
        self.diag(&format!("prices: asking for the hour starting {hour}"));
        let asker = move || {
            let from = shell.steady();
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

    /// Sends the view if it reads differently by now: the prices' age.
    pub fn tick(&self) {
        self.send();
    }

    /// Everything both windows show, as it stands now.
    pub fn view(&self) -> View {
        let now = self.shell.now_utc();
        let s = lock(&self.state);
        let Settings {
            enabled,
            league,
            theme,
        } = s.settings.clone();
        View {
            theme,
            version: self.version.clone(),
            enabled,
            leagues: offered(s.prices.leagues(), &league),
            prices: s.prices.line(&league, now),
            league,
            status: if enabled { &s.status } else { &Status::Off }.line(),
            last: s.last.clone(),
            labels: s.labels.clone().filter(|_| enabled),
        }
    }

    /// The prices of the league chosen; `None` while they are asked for and
    /// when there are none.
    pub fn prices(&self) -> Option<PriceTable> {
        let s = lock(&self.state);
        s.prices.of(&s.settings.league).ok().flatten().cloned()
    }

    /// Changes settings, saves them and tells the pages. A patch that does not
    /// fit is refused whole, with the reason; so is a league that is not
    /// offered, since the app could not say what the answer holds for it.
    pub fn update_settings(&self, patch: &Value) -> Result<(), String> {
        let patch = read_patch(patch)?;
        {
            let mut s = lock(&self.state);
            if let Some(league) = patch.league {
                if !offered(s.prices.leagues(), &s.settings.league).contains(&league) {
                    return Err("that league is not offered".to_string());
                }
                s.settings.league = league;
            }
            if let Some(enabled) = patch.enabled {
                s.settings.enabled = enabled;
            }
            if let Some(theme) = patch.theme {
                s.settings.theme = theme;
            }
        }
        self.save();
        self.send();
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

    /// Hands the shell the view as it is now, unless it is the last one sent
    /// or the app has stopped.
    fn send(&self) {
        let mut sent = lock(&self.sent);
        if self.stopped() {
            return;
        }
        let view = self.view();
        if sent.as_ref() != Some(&view) {
            self.shell.send_view(&view);
            *sent = Some(view);
        }
    }

    fn stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }

    /// Ends the run: the log's stop line, and nothing after it. A request that
    /// is still out is left to end on its own, and its answer is dropped.
    pub fn shutdown(&self) {
        if self.stopped.swap(true, Ordering::SeqCst) {
            return;
        }
        lock(&self.ticking).take();
        let ran = self.shell.steady().saturating_sub(self.start).as_secs();
        self.diag(&format!("stop: after {ran} s"));
    }

    /// Writes one line to the log. It never holds text read off the screen,
    /// nor the name of a league.
    pub fn diag(&self, line: &str) {
        write_line(self.store.as_ref(), line);
    }
}
