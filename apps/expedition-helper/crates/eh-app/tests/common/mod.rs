//! Shared test support: a shell that records what the app asked of it and
//! answers a price request when the test says so, a GitHub that counts what it
//! is asked ([`github`]), a store and an exe in a temporary folder, answers in
//! the feed's shape, and a game on a screen that counts what is copied of it
//! ([`Game`]). Nothing here reaches the internet.

#![allow(dead_code)]

pub mod github;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use eh_app::eh_core::Rewards;
use eh_app::eh_watch::scripted::{ScriptedReader, SAMPLE_AREAS};
use eh_app::eh_watch::{
    Image, List, ListRead, ListReader, Look, Looks, Mark, PanelReader, PixelLine, PixelRect, Row,
    Tile, Unseen,
};
use eh_app::ep_update::{AppSettingsView, UpdateConfig, UpdateState};
use eh_app::watch::LOOK_EVERY;
use eh_app::{
    Answer, App, AppConfig, AskError, CallFailed, Client, Looking, Screen, Shell, Store,
    UpdateSetup, View, Watch,
};
use serde_json::{json, Value};
use tempfile::TempDir;

/// 2026-12-28 17:20:00 UTC. The hour the app asks for then starts at
/// [`HOUR`], 15:00 to 16:00: the one before the last that ended.
pub const NOW: u64 = 1_798_478_400;
pub const HOUR: u64 = 1_798_470_000;
/// How the app writes the end of [`HOUR`].
pub const HOUR_END: &str = "16:00 UTC, 2026-12-28";

/// How long a test waits for another thread before it fails.
const PATIENCE: Duration = Duration::from_secs(20);

pub type Reply = Result<Answer, AskError>;

/// A settings file that has nothing but *Get prices* on.
pub fn prices_on() -> Option<Value> {
    Some(json!({ "prices": true }))
}

fn log_in(dir: &TempDir) -> String {
    std::fs::read_to_string(dir.path().join("diag.log")).unwrap_or_default()
}

/// Waits until `holds`.
pub fn until(what: &str, holds: impl Fn() -> bool) {
    let end = Instant::now() + PATIENCE;
    while !holds() {
        assert!(Instant::now() < end, "never: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// See the module.
pub struct FakeShell {
    now: AtomicU64,
    started: Instant,
    /// The steady clock while a test sets it; else it runs.
    clock: Mutex<Option<Duration>>,
    /// The hour of every request sent, in order.
    pub asks: Mutex<Vec<u64>>,
    pub views: Mutex<Vec<View>>,
    /// What the main window was sent for its section *Updates*.
    pub app_settings: Mutex<Vec<AppSettingsView>>,
    /// How often the app asked to quit for a new version.
    pub quits: AtomicUsize,
    replies: Mutex<Receiver<Reply>>,
    /// Happens once, on the next request's own thread, before it is sent.
    pub before_the_request: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// Happens once, as the window is told that an update check runs: the check
    /// has begun, and the thread that sends its request is not started yet.
    pub as_a_check_begins: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// Set while a view is being sent, to catch two at once.
    sending: AtomicBool,
    pub overlapped: AtomicBool,
    /// Where the label window is up, which the screen sees too; what was
    /// called about it, by name; and the calls that fail.
    pub window: Arc<Mutex<Option<PixelRect>>>,
    pub window_calls: Mutex<Vec<&'static str>>,
    pub window_fails: Mutex<Vec<&'static str>>,
}

impl FakeShell {
    pub fn asks(&self) -> Vec<u64> {
        lock(&self.asks).clone()
    }

    pub fn views(&self) -> Vec<View> {
        lock(&self.views).clone()
    }

    pub fn app_settings(&self) -> Vec<AppSettingsView> {
        lock(&self.app_settings).clone()
    }

    pub fn set_now(&self, now: u64) {
        self.now.store(now, Ordering::SeqCst);
    }

    /// Sets the steady clock, which stands still from then on.
    pub fn set_clock(&self, since_the_start: Duration) {
        *lock(&self.clock) = Some(since_the_start);
    }

    /// The label window's part: `call` as it is told, and `after` when it does
    /// not fail.
    fn window(&self, call: &'static str, after: Option<PixelRect>) -> Result<(), CallFailed> {
        lock(&self.window_calls).push(call);
        if lock(&self.window_fails).contains(&call) {
            return Err(CallFailed::new(call, "a test"));
        }
        *lock(&self.window) = after;
        Ok(())
    }
}

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

impl Shell for FakeShell {
    fn send_view(&self, view: &View) {
        if self.sending.swap(true, Ordering::SeqCst) {
            self.overlapped.store(true, Ordering::SeqCst);
        }
        std::thread::yield_now();
        lock(&self.views).push(view.clone());
        self.sending.store(false, Ordering::SeqCst);
    }

    fn send_app_settings(&self, view: &AppSettingsView) {
        lock(&self.app_settings).push(view.clone());
        if view.update.state == UpdateState::Checking {
            let meanwhile = lock(&self.as_a_check_begins).take();
            if let Some(happens) = meanwhile {
                happens();
            }
        }
    }

    fn quit_to_restart(&self) {
        self.quits.fetch_add(1, Ordering::SeqCst);
    }

    fn show_labels(&self, at: PixelRect) -> Result<(), CallFailed> {
        self.window("show", Some(at))
    }

    fn move_labels(&self, at: PixelRect) -> Result<(), CallFailed> {
        self.window("move", Some(at))
    }

    fn hide_labels(&self) -> Result<(), CallFailed> {
        self.window("hide", None)
    }

    /// Blocks until the test replies, as the request blocks its thread.
    fn ask_for_hour(&self, hour: u64) -> Reply {
        lock(&self.asks).push(hour);
        lock(&self.replies)
            .recv_timeout(PATIENCE)
            .unwrap_or_else(|_| Err(AskError::NoAnswer("the test never replied".to_string())))
    }

    fn now_utc(&self) -> u64 {
        self.now.load(Ordering::SeqCst)
    }

    /// The first thing a request's thread asks for.
    fn steady(&self) -> Duration {
        if std::thread::current().name() == Some("prices") {
            let meanwhile = lock(&self.before_the_request).take();
            if let Some(happens) = meanwhile {
                happens();
            }
        }
        lock(&self.clock).unwrap_or_else(|| self.started.elapsed())
    }
}

/// An app over a [`FakeShell`] and a store of its own.
pub struct Rig {
    pub app: Arc<App>,
    pub shell: Arc<FakeShell>,
    pub github: Arc<github::GitHub>,
    reply: Sender<Reply>,
    pub dir: TempDir,
    /// The exe the app runs from, alone in its folder.
    pub exe: PathBuf,
    _bin: TempDir,
    /// How long the log was before this run.
    log_before: usize,
}

/// What stands in the exe until an install replaces it.
pub const RUNNING_EXE: &[u8] = b"the running expedition helper";

impl Rig {
    /// Not started; *Get prices* on, all else at its default; the clock at
    /// [`NOW`].
    pub fn new() -> Rig {
        Rig::with(NOW, prices_on())
    }

    /// Not started, with this settings file or none.
    pub fn with(now: u64, settings: Option<Value>) -> Rig {
        let dir = tempfile::tempdir().unwrap();
        if let Some(file) = settings {
            std::fs::write(dir.path().join("settings.json"), file.to_string()).unwrap();
        }
        Rig::over(now, dir)
    }

    /// Not started, over a folder an earlier run may have left something in.
    pub fn over(now: u64, dir: TempDir) -> Rig {
        Rig::looking(now, dir, Arc::default(), None)
    }

    fn looking(
        now: u64,
        dir: TempDir,
        window: Arc<Mutex<Option<PixelRect>>>,
        looking: Option<Looking>,
    ) -> Rig {
        let (reply, replies) = channel();
        let shell = Arc::new(FakeShell {
            now: AtomicU64::new(now),
            started: Instant::now(),
            clock: Mutex::default(),
            asks: Mutex::default(),
            views: Mutex::default(),
            app_settings: Mutex::default(),
            quits: AtomicUsize::new(0),
            replies: Mutex::new(replies),
            before_the_request: Mutex::default(),
            as_a_check_begins: Mutex::default(),
            sending: AtomicBool::new(false),
            overlapped: AtomicBool::new(false),
            window,
            window_calls: Mutex::default(),
            window_fails: Mutex::default(),
        });
        let log_before = log_in(&dir).len();
        let github = github::GitHub::new();
        let bin = tempfile::tempdir().unwrap();
        let exe = bin.path().join("Expedition Helper.exe");
        std::fs::write(&exe, RUNNING_EXE).unwrap();
        let app = App::new(AppConfig {
            store: Store::open(dir.path()),
            shell: shell.clone(),
            version: github::RUNNING.to_string(),
            looking,
            updates: UpdateSetup {
                config: UpdateConfig {
                    transport: Some(Box::new(github::WayTo(github.clone()))),
                    running: None,
                    exe_path: Some(exe.clone()),
                    public_key: Some(github::test_key()),
                },
                product: github::PRODUCT,
            },
        });
        Rig {
            app,
            shell,
            github,
            reply,
            dir,
            exe,
            _bin: bin,
            log_before,
        }
    }

    /// Answers the request, now or when it is sent.
    pub fn reply(&self, reply: Reply) {
        self.reply.send(reply).unwrap();
    }

    /// Answers with `body` and status 200, and waits until the app has read it.
    pub fn answer(&self, body: &Value) -> View {
        self.reply(ok(body));
        self.settled()
    }

    /// The hour of every request sent. Waits first until each one the log says
    /// was decided on was sent or given up, so that none is still on its way.
    pub fn asked(&self) -> Vec<u64> {
        until("every request decided on is sent or given up", || {
            let log = self.log();
            let given_up = log.matches("prices: not sent").count();
            log.matches("prices: asking").count() == self.shell.asks().len() + given_up
        });
        self.shell.asks()
    }

    /// Waits until no request's thread runs any more: each holds the shell.
    pub fn no_request_is_out(&self) {
        until("the request's thread ends", || {
            Arc::strong_count(&self.shell) == 2
        });
    }

    /// The view the pages were sent once the request was done with.
    pub fn settled(&self) -> View {
        let end = Instant::now() + PATIENCE;
        loop {
            let sent = self.shell.views().pop();
            if let Some(view) = sent.filter(|v| !v.prices.text.starts_with("Asking")) {
                return view;
            }
            assert!(Instant::now() < end, "the prices never came to rest");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    pub fn set(&self, patch: Value) {
        self.app.update_settings(&patch).unwrap();
    }

    pub fn log(&self) -> String {
        log_in(&self.dir)
    }

    /// What this run wrote of it.
    pub fn log_of_this_run(&self) -> String {
        self.log()[self.log_before..].to_string()
    }

    pub fn saved(&self) -> Value {
        let text = std::fs::read_to_string(self.dir.path().join("settings.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }
}

pub fn ok(body: &Value) -> Reply {
    Ok(Answer {
        status: 200,
        body: body.to_string().into_bytes(),
    })
}

/// One market of an answer: `units` of the reward `name` against `paid`
/// Exalted Orbs, in the fields the feed's own markets have.
pub fn market(league: &str, name: &str, units: u64, paid: u64) -> Value {
    let table = Rewards::shipped();
    let id = table.named(name).unwrap().id.clone().unwrap();
    let exalted = table.quotes().exalted.to_string();
    json!({
        "league": league,
        "market_id": format!("{id}|{exalted}"),
        "market_pair": [id, exalted],
        "volume_traded": { id.clone(): units, exalted.clone(): paid },
        "lowest_stock": { id.clone(): 1, exalted.clone(): 1 },
        "highest_stock": { id.clone(): 9, exalted.clone(): 9 },
        "lowest_ratio": { id.clone(): 1, exalted.clone(): 1 },
        "highest_ratio": { id: 1, exalted: 1 },
    })
}

/// An answer with these markets.
pub fn feed(markets: Vec<Value>) -> Value {
    json!({ "next_change_id": HOUR + 3600, "markets": markets })
}

// ---------------------------------------------------------------------------
// The game.

pub type Call<T> = Result<T, CallFailed>;

pub fn failing<T>(call: &str) -> Call<T> {
    Err(CallFailed::new(call, "a test"))
}

/// The game's client on the screen: 1600x900, off the corner.
pub const CLIENT: PixelRect = PixelRect::new(100, 50, 1700, 950);
/// The panel's box, and the list's with its scrollbar, in the client.
pub const PANEL: PixelRect = PixelRect::new(0, 0, 220, 360);
pub const LIST: PixelRect = PixelRect::new(10, 50, 210, 350);

/// What is on the screen, and what the app did to see it.
pub struct World {
    pub front: Call<Option<Client>>,
    pub english: Call<bool>,
    pub scale: Call<u32>,
    pub pointer: Call<(i32, i32)>,
    pub cpu: Call<Duration>,
    pub copying: Call<()>,
    pub reading: Call<()>,
    pub finding_the_labels: Call<()>,
    /// The client is not where it was when it was asked for.
    pub moved: bool,
    /// The reader's small area: any other copy is of the list's.
    pub small_area: PixelRect,
    /// The shade of the small area and of the list's: another shade is another
    /// picture, 0 a black copy.
    pub small: u8,
    pub list: u8,
    /// Every area copied, in order.
    pub copies: Vec<PixelRect>,
    pub ocr_calls: usize,
    pub asked_english: usize,
    /// Happens once, while the next text is read.
    pub meanwhile: Option<Box<dyn FnOnce() + Send>>,
}

/// The world, and where the label window is up.
struct FakeScreen(Arc<Mutex<World>>, Arc<Mutex<Option<PixelRect>>>);

impl Screen for FakeScreen {
    fn game_in_front(&mut self) -> Call<Option<Client>> {
        lock(&self.0).front.clone()
    }

    fn scale_percent(&mut self, _client: &Client) -> Call<u32> {
        lock(&self.0).scale.clone()
    }

    fn copy(&mut self, _client: &Client, area: PixelRect) -> Call<Option<Image>> {
        let mut w = lock(&self.0);
        w.copies.push(area);
        w.copying.clone()?;
        if w.moved {
            return Ok(None);
        }
        let shade = if area == w.small_area {
            w.small
        } else {
            w.list
        };
        let (width, height) = (area.width() as u32, area.height() as u32);
        Ok(Some(Image {
            width,
            height,
            bgra: vec![shade; (width * height * 4) as usize],
        }))
    }

    fn reads_english(&mut self) -> Call<bool> {
        let mut w = lock(&self.0);
        w.asked_english += 1;
        w.english.clone()
    }

    fn read_text(&mut self, _image: &Image) -> Call<Vec<PixelLine>> {
        let meanwhile = lock(&self.0).meanwhile.take();
        if let Some(happens) = meanwhile {
            happens();
        }
        let mut w = lock(&self.0);
        w.ocr_calls += 1;
        w.reading.clone().map(|()| Vec::new())
    }

    fn pointer(&mut self) -> Call<(i32, i32)> {
        lock(&self.0).pointer.clone()
    }

    fn cpu_time(&mut self) -> Call<Duration> {
        lock(&self.0).cpu.clone()
    }

    fn labels_place(&mut self) -> Call<Option<PixelRect>> {
        lock(&self.0).finding_the_labels.clone()?;
        Ok(*lock(&self.1))
    }
}

/// The game in front with no list open, and an app that looks at it.
pub struct Game {
    pub rig: Rig,
    pub world: Arc<Mutex<World>>,
    pub script: ScriptedReader,
    /// Ticked by the test; `None` once the app runs it on its own thread.
    pub watch: Option<Watch>,
}

impl Game {
    /// Prices for the usual rewards are in, and the test ticks the watch.
    pub fn new() -> Game {
        let game = Game::before_the_prices(NOW, prices_on());
        game.rig.answer(&usual_prices());
        game
    }

    /// The same with the price request still out, if the file has prices on.
    pub fn before_the_prices(now: u64, settings: Option<Value>) -> Game {
        let mut game = Game::not_started(now, settings);
        *lock(&game.rig.shell.clock) = Some(Duration::from_secs(1000));
        game.watch = game.rig.app.watch();
        game.rig.app.start();
        game
    }

    /// The app would run the watch on its own thread and on the real clock.
    pub fn not_started(now: u64, settings: Option<Value>) -> Game {
        let world = Arc::new(Mutex::new(World {
            front: Ok(Some(client(CLIENT))),
            english: Ok(true),
            scale: Ok(100),
            pointer: Ok((CLIENT.right - 5, CLIENT.bottom - 5)),
            cpu: Ok(Duration::ZERO),
            copying: Ok(()),
            reading: Ok(()),
            finding_the_labels: Ok(()),
            moved: false,
            small_area: SAMPLE_AREAS.small,
            small: 100,
            list: 100,
            copies: Vec::new(),
            ocr_calls: 0,
            asked_english: 0,
            meanwhile: None,
        }));
        let window = Arc::default();
        let script = ScriptedReader::new();
        let looking = Looking {
            screen: Box::new(FakeScreen(world.clone(), Arc::clone(&window))),
            reader: Box::new(script.clone()),
        };
        let dir = tempfile::tempdir().unwrap();
        if let Some(file) = settings {
            std::fs::write(dir.path().join("settings.json"), file.to_string()).unwrap();
        }
        Game {
            rig: Rig::looking(now, dir, window, Some(looking)),
            world,
            script,
            watch: None,
        }
    }

    pub fn world(&self) -> MutexGuard<'_, World> {
        lock(&self.world)
    }

    pub fn view(&self) -> View {
        self.rig.app.view()
    }

    pub fn status(&self) -> String {
        self.view().status.text
    }

    /// The game's client is there on the screen, and the app copies of it what
    /// its own reader asks for; the pointer is in its far corner.
    pub fn real_client(&self, area: PixelRect) {
        let client = client(area);
        let areas = PanelReader.areas(client.size()).expect("a size it places");
        self.script.set(|s| s.areas = Some(areas));
        let mut w = self.world();
        w.small_area = areas.small;
        w.pointer = Ok((area.right - 5, area.bottom - 5));
        w.front = Ok(Some(client));
    }

    /// Opens the panel with this in it, and looks until it settled.
    pub fn settle_on(&mut self, read: ListRead) {
        self.show(read);
        self.script.set(|s| s.open = true);
        self.world().small = 200;
        self.look();
        self.look();
    }

    /// Shows another picture of the list's area, which holds this.
    pub fn show(&self, read: ListRead) {
        self.script.set(|s| s.list = read);
        let mut w = self.world();
        w.list = 40 + (w.list + 7) % 200;
    }

    /// Opens the panel, or shows another list in it.
    pub fn open(&self, rows: &[&str], ends: (Unseen, Unseen)) {
        self.show(list(rows, ends));
        self.script.set(|s| s.open = true);
        self.world().small = 200;
    }

    /// Opens the list, and looks at it until it settled.
    pub fn settle(&mut self, rows: &[&str], ends: (Unseen, Unseen)) {
        self.open(rows, ends);
        self.look();
        self.look();
    }

    pub fn close(&self) {
        self.show(ListRead::NoList);
        self.script.set(|s| s.open = false);
        self.world().small = 100;
    }

    pub fn clock(&self) -> Duration {
        lock(&self.rig.shell.clock).unwrap()
    }

    pub fn pass(&self, time: Duration) {
        *lock(&self.rig.shell.clock) = Some(self.clock() + time);
    }

    pub fn tick(&mut self) -> Duration {
        let wait = self.watch.as_mut().unwrap().tick();
        wait.expect("the app runs")
    }

    /// One look, and the time to the next one passes.
    pub fn look(&mut self) {
        self.tick();
        self.pass(LOOK_EVERY);
    }

    /// Ticks as often as the watch asks for, for this long.
    pub fn run(&mut self, time: Duration) {
        let end = self.clock() + time;
        loop {
            let wait = self.tick().max(Duration::from_millis(1));
            if self.clock() + wait >= end {
                *lock(&self.rig.shell.clock) = Some(end);
                return;
            }
            self.pass(wait);
        }
    }

    /// Copies of the small area and of the list's, and OCR calls, since the
    /// last time this was asked.
    pub fn spent(&self) -> (usize, usize, usize) {
        let mut w = self.world();
        let copies = std::mem::take(&mut w.copies);
        let small = copies.iter().filter(|a| **a == w.small_area).count();
        let ocr = std::mem::take(&mut w.ocr_calls);
        (small, copies.len() - small, ocr)
    }

    /// Whether the label window is up, which the view has to agree with.
    pub fn up(&self) -> bool {
        let up = lock(&self.rig.shell.window).is_some();
        assert_eq!(self.view().labels.is_some(), up, "the view and the window");
        assert_eq!(self.rig.shell.views().last(), Some(&self.view()), "sent");
        up
    }

    /// Opens this list, its rows with these runes ([`with_runes`]), and looks
    /// until it settled.
    pub fn settle_on_runes(&mut self, rows: &[(&str, &str)], ends: (Unseen, Unseen)) {
        self.settle_on(runes_list(rows, ends));
    }

    /// The words of the rune labels and of the box above them, top to bottom.
    pub fn rune_labels(&self) -> Vec<String> {
        assert!(self.up());
        let line = |l: &eh_app::view::LabelLine| -> String {
            l.parts.iter().map(|p| p.text.as_str()).collect()
        };
        let labels = self.view().labels.unwrap();
        let words = |r: &eh_app::view::RuneLabelView| {
            let lines: Vec<String> = r.lines.iter().map(line).collect();
            lines.join(" / ")
        };
        labels.runes.iter().map(words).collect()
    }

    /// The tag and the words of each label and of the note, top to bottom.
    pub fn labels(&self) -> Vec<String> {
        assert!(self.up());
        let labels = self.view().labels.unwrap();
        let item = |i: &eh_app::view::LabelView| {
            let tag = i.tag.iter().map(|t| t.text.clone());
            let line = |l: &eh_app::view::LabelLine| -> String {
                l.parts.iter().map(|p| p.text.as_str()).collect()
            };
            tag.chain(i.lines.iter().map(line))
                .collect::<Vec<_>>()
                .join(" / ")
        };
        labels.items.iter().map(item).collect()
    }
}

pub fn client(area: PixelRect) -> Client {
    Client { window: 7, area }
}

/// A list of whole rows with these texts, 50 px from one to the next.
pub fn list(rows: &[&str], (above, below): (Unseen, Unseen)) -> ListRead {
    let row = |(k, text): (usize, &&str)| {
        let top = LIST.top + 5 + 50 * k as i32;
        Row {
            rect: PixelRect::new(LIST.left, top, LIST.right - 10, top + 40),
            whole: true,
            text: (!text.is_empty()).then(|| text.to_string()),
            tiles: vec![],
        }
    };
    ListRead::List(List {
        panel: PANEL,
        list: LIST,
        rows: rows.iter().enumerate().map(row).collect(),
        looks: Looks::default(),
        odd: vec![],
        above,
        below,
    })
}

/// A list as [`list`]'s, each row with its text and its runes.
pub fn runes_list(rows: &[(&str, &str)], ends: (Unseen, Unseen)) -> ListRead {
    let texts: Vec<&str> = rows.iter().map(|r| r.0).collect();
    let runes: Vec<&str> = rows.iter().map(|r| r.1).collect();
    with_runes(list(&texts, ends), &runes)
}

/// `read` with these runes in its rows, as the reader tells of a picture that
/// shows them: `Adaptive Death Sky~ Oath* Celestial`. A rune is written as the
/// glyph it is, whatever the app's table says; behind it `*` is the gold frame,
/// `~` the blue corners, and `*?` and `~?` are marks the reader is unsure of.
pub fn with_runes(read: ListRead, runes: &[&str]) -> ListRead {
    let ListRead::List(mut list) = read else {
        panic!("no list to put runes in");
    };
    assert_eq!(list.rows.len(), runes.len());
    let glyphs = runes.iter().map(|r| r.split_whitespace().collect());
    let glyphs: Vec<Vec<&str>> = glyphs.collect();
    let mark = |glyph: &str, mark: char| match glyph.split_once(mark) {
        None => Mark::No,
        Some((_, rest)) if rest.starts_with('?') => Mark::Unsure,
        Some(_) => Mark::Yes,
    };
    for (row, glyphs) in list.rows.iter_mut().zip(&glyphs) {
        let tile = |glyph: &&str| Tile {
            gold: mark(glyph, '*'),
            blue: mark(glyph, '~'),
        };
        row.tiles = glyphs.iter().map(tile).collect();
    }
    let counts: Vec<usize> = glyphs.iter().map(Vec::len).collect();
    list.looks = Looks::of(&counts, |a, b| {
        let name = |at: eh_app::eh_watch::TileAt| {
            glyphs[at.row][at.tile].trim_end_matches(['*', '~', '?'])
        };
        match name(a) == name(b) {
            true => Look::Alike,
            false => Look::Different,
        }
    });
    ListRead::List(list)
}

/// 400 Exalted Orbs for a Divine Orb, 9 for a Swift Alloy, 22.5 for a Runic
/// Alloy by few trades, 0.4 for an Orb of Alchemy.
pub fn usual_prices() -> Value {
    let league = "Conquerors of Wraeclast";
    feed(vec![
        market(league, "Divine Orb", 100, 40_000),
        market(league, "Swift Alloy", 100, 900),
        market(league, "Runic Alloy", 2, 45),
        market(league, "Orb of Alchemy", 1000, 400),
        market("Standard", "Swift Alloy", 100, 90_000),
    ])
}
