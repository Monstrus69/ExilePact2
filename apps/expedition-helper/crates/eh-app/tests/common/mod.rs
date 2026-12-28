//! Shared test support: a shell that records what the app asked of it and
//! answers the price request when the test says so, a store in a temporary
//! folder, and answers in the feed's shape.

#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use eh_app::eh_core::Rewards;
use eh_app::eh_watch::PixelRect;
use eh_app::{Answer, App, AppConfig, AskError, CallFailed, Shell, Store, View};
use serde_json::{json, Value};
use tempfile::TempDir;

/// 2026-12-28 17:20:00 UTC. The hour the app asks for then starts at
/// [`HOUR`], 15:00 to 16:00: the one before the last that ended.
pub const NOW: u64 = 1_798_478_400;
pub const HOUR: u64 = 1_798_470_000;
/// How the app writes the end of [`HOUR`].
pub const HOUR_END: &str = "16:00 UTC, 2026-12-28";

/// How long a test waits for the price thread before it fails.
const PATIENCE: Duration = Duration::from_secs(20);

pub type Reply = Result<Answer, AskError>;

/// See the module.
pub struct FakeShell {
    now: AtomicU64,
    started: Instant,
    /// The hour of every request sent, in order.
    pub asks: Mutex<Vec<u64>>,
    pub views: Mutex<Vec<View>>,
    replies: Mutex<Receiver<Reply>>,
    /// Set while a view is being sent, to catch two at once.
    sending: AtomicBool,
    pub overlapped: AtomicBool,
}

impl FakeShell {
    pub fn asks(&self) -> Vec<u64> {
        lock(&self.asks).clone()
    }

    pub fn views(&self) -> Vec<View> {
        lock(&self.views).clone()
    }

    pub fn set_now(&self, now: u64) {
        self.now.store(now, Ordering::SeqCst);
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

    fn show_labels(&self, _at: PixelRect) -> Result<(), CallFailed> {
        Ok(())
    }

    fn move_labels(&self, _at: PixelRect) -> Result<(), CallFailed> {
        Ok(())
    }

    fn hide_labels(&self) -> Result<(), CallFailed> {
        Ok(())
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

    fn steady(&self) -> Duration {
        self.started.elapsed()
    }
}

/// An app over a [`FakeShell`] and a store of its own.
pub struct Rig {
    pub app: Arc<App>,
    pub shell: Arc<FakeShell>,
    reply: Sender<Reply>,
    pub dir: TempDir,
}

impl Rig {
    /// Not started; no settings file; the clock at [`NOW`].
    pub fn new() -> Rig {
        Rig::with(NOW, None)
    }

    /// Not started, with this settings file.
    pub fn with(now: u64, settings: Option<Value>) -> Rig {
        let dir = tempfile::tempdir().unwrap();
        if let Some(file) = settings {
            std::fs::write(dir.path().join("settings.json"), file.to_string()).unwrap();
        }
        Rig::over(now, dir)
    }

    /// Not started, over a folder an earlier run may have left something in.
    pub fn over(now: u64, dir: TempDir) -> Rig {
        let (reply, replies) = channel();
        let shell = Arc::new(FakeShell {
            now: AtomicU64::new(now),
            started: Instant::now(),
            asks: Mutex::default(),
            views: Mutex::default(),
            replies: Mutex::new(replies),
            sending: AtomicBool::new(false),
            overlapped: AtomicBool::new(false),
        });
        let app = App::new(AppConfig {
            store: Store::open(dir.path()),
            shell: shell.clone(),
            version: "1.0.0".to_string(),
            looking: None,
        });
        Rig {
            app,
            shell,
            reply,
            dir,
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
        std::fs::read_to_string(self.dir.path().join("diag.log")).unwrap_or_default()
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
