//! The screen backend and the watch thread.
//!
//! [`ScreenBackend`] is what the app needs from the screen, implemented by
//! the glue over the quest tracker's Windows capture and by a fake in the
//! tests: the game's window when it is the window in front, its client
//! area in physical pixels, or why not (another window is in front, the
//! game is minimized); whether Windows' OCR reads English; and a read of
//! the item tooltips in the game's client area (`ch-watch`'s
//! [`ch_watch::Reader`] over the capture's calls). The glue reads the
//! window in front and its title and compares the title with
//! [`GAME_WINDOW_TITLE`] where it reads it; another window's title never
//! reaches this crate. It is optional in [`crate::AppConfig`]: without one
//! the overlay never shows and nothing is read, as in M5.
//!
//! The backend is moved to one watch thread, which `App::start` starts and
//! `App::shutdown` ends within [`WATCH_STOP_DEADLINE`] (a call in flight is
//! not interrupted; past the deadline the shutdown logs `error: watch: did
//! not end within <n> ms` and returns), and is called there alone. What it
//! is called for is one of three ([`Watching`]): a guided craft; the reveal
//! window alone, while no craft is guided and *Show tiers without a craft* is
//! on with what it needs (below); or nothing, and then the thread calls
//! nothing.
//!
//! `App` sends it a demand, without waiting, on every change of what it is
//! called for and whether to read (the guide active, `screen_watch`
//! on, English OCR not refused), and while a craft is guided on every grab and
//! every change it
//! keeps, each with a new generation number and a copy of the item the
//! current step was shown on. While guiding the thread looks at the game's
//! window every [`WINDOW_EVERY`]; while it should read and the game is in
//! front, it reads the tooltips at most every [`READ_EVERY`] (asking once
//! whether the OCR reads English first), runs the matcher
//! ([`ch_watch::judge_step`]) on the demand's copy of the item
//! with what the current step can add to it and remove from it, and reports
//! what it saw. A hover whose lines read more than one way is the item as the
//! craft holds it when they can say that; else that bound settles it, a
//! hybrid modifier a step has just landed above all. A hover settled so
//! assumes the player took the step shown, while a grab reads the item
//! itself. After a step that leaves or finishes a Forgemark or Bloodmark,
//! and on an item that holds one, no read is a change: the watch line asks
//! for a grab ([`MARK_LINE`]). An item with an unrevealed modifier is read at
//! two steps alone: at its reveal, and after the bone that leaves one, when the
//! step's omen or the item's room says on which side. Where nothing says it,
//! or a modifier the item held is not in the tooltip, the line asks for a grab
//! too ([`BONE_LINE`]). A change is confirmed when a later read, at least
//! [`CONFIRM_AFTER`] after the first, gives the same read item (rarity,
//! explicit modifier ids and tiers, an unrevealed one's side); it is reported
//! once per generation.
//!
//! A read refused for what the copy showed (a line nobody knows, say) may read
//! well at the next one, so it does not reach the watch line at once: only
//! after such reads followed each other for [`REFUSED_FOR`], or for
//! [`REFUSED_FOR_IF_READ`] when the item read well shortly before them
//! ([`READ_WELL_WITHIN`]). Until then the line stays as it was. Whatever else a
//! read says shows at once and ends the row: a good read, no tooltip, another
//! item, a covered one, a black copy, and a reason another hover cannot help (one
//! of the item itself, a bone's work). The log is not held back: a refusal's
//! line names its reason and what the matcher can tell of it
//! ([`RefusalDetail`]), a new one for each change of either. All this changes
//! only what is said; what confirms a change does not depend on it.
//!
//! Once a minute while it is called it reports its counts and its busy time, in how
//! many reads text below the tooltip was left out as the scene's, and
//! for a minute in which the reveal window was wanted (below) how many looks
//! a reader answered, how many found it and how far the others got. A minute
//! cut short by a craft's start or end, or by a switch, is reported then, if it
//! had such looks.
//!
//! `App` drops a report of an older generation, so a grab, which moves the
//! generation on, wins over a read in flight. No backend call, matcher run
//! or sleep happens with `App`'s lock held: a report takes the lock
//! briefly, applies, releases it, and only then calls the shell.
//!
//! At a reveal step with *Label the reveal options* on, the demand also says
//! to look for the game's reveal window (the Well of Souls), and with a craft
//! guided only then. Each read is then [`ScreenBackend::read_reveal`],
//! given the places of the app's own badges: from one copy of the client it
//! gives the window's options or, when the window is not there, the tooltips,
//! which go on as above. The options are matched against the item's
//! ([`ch_watch::RevealPool`]) and tracked on this thread
//! ([`crate::reveal`]): the thread reports whether it looks for the window
//! (not when the item's text does not say what it can reveal, nor over a
//! backend with no reader for it, which only a look that did not fail
//! shows), that the options are being read, that they show no text (a look
//! that asked for it and got the window alone), what they differ in when they
//! do not settle, an option under the guide overlay or the badges' own window, a
//! set that counts, a set that stands elsewhere, and that the window is gone.
//! Once a set is confirmed its text is read at most every
//! [`crate::reveal::REVEAL_TEXT_EVERY`]. Another item, step or craft, the
//! game leaving the front and a client of another size start it over.
//!
//! With no craft guided and *Show tiers without a craft*, *Label the reveal
//! options* and *Read the item from the screen* on (and English OCR not
//! refused), the reveal window is all that is looked for, for as long as the
//! game is in front: every [`LOOK_EVERY`] while it is not there, every
//! [`READ_EVERY`] once it is. No tooltip is looked for or read, there is no
//! item to match, and the reader runs no OCR before it found the window's
//! frame. The options are read by their own text and tracked by the same rules
//! ([`crate::reveal`]); a set that counts is reported in words, with nothing for
//! the engine. Each look also says whether the game's window can be copied, which
//! Settings tells the player when it cannot.
//!
//! With [`ScreenSetup::manual`] the thread looks (and reads, with no rate
//! limit) only when [`crate::App::tick_watch`] asks, and
//! [`ScreenSetup::with_clock`] gives it the clock the confirmation and the
//! minute line count with, so tests and the fixtures decide when the
//! backend is called and how much time passed.
//!
//! Copies, crops and OCR lines stay inside the backend's read; the thread
//! keeps only the matcher's verdict and the read item, and nothing here
//! formats OCR text, a pixel or a window title into a line.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Weak;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use ch_engine::ch_item::Item;
use ch_engine::{RevealOption, RevealSet};
use ch_watch::{
    item_key, judge_step, read_without_item, ItemKey, LooseRead, OptionBox, OptionRead, ReadCounts,
    ReadKind, RefusalDetail, RevealPool, StepChange, TooltipRead, Unreadable, UnrevealedChange,
};

use crate::app::App;
use crate::reveal::{
    tiers_only, Confirmed, LookCounts, RevealAsk, RevealLayout, RevealLook, RowRead, TiersOnly,
    Tracked, Tracker, Unsettled,
};
use crate::updates::{Clock, SteadyClock};

/// The game's window title (measured 2026-10-28, the waystone roller's
/// Live 3; `docs/RUNTIME_DATA_MODELS.md` § "Item search box (stash and
/// vendor)"). The glue compares the window in front with it.
pub const GAME_WINDOW_TITLE: &str = "Path of Exile 2";

/// How often the watch thread looks at the game's window while it is called at
/// all (a starting value; a change is recorded in the research note).
pub const WINDOW_EVERY: Duration = Duration::from_millis(250);

/// The shortest time between two tooltip reads on the thread's own clock
/// (a starting value; a change is recorded in the research note).
pub const READ_EVERY: Duration = Duration::from_millis(500);

/// The shortest time between two looks for the reveal window while no craft is
/// guided and it is not there. Our choice: each is a copy of the client and the
/// search for the window's frame, for as long as the game is played, and the
/// player looks at the options for longer than this.
pub const LOOK_EVERY: Duration = Duration::from_secs(1);

/// A changed read is confirmed by a later read of the same item at least
/// this long after the first.
pub const CONFIRM_AFTER: Duration = Duration::from_millis(400);

/// How long reads refused for what the copy showed follow each other before the
/// watch line says so. Our choice: with a read every [`READ_EVERY`], more than
/// one says the same by then.
pub const REFUSED_FOR: Duration = Duration::from_secs(1);

/// The same when the item read well shortly before the first of them
/// ([`READ_WELL_WITHIN`]). Our choice: in Live 3 (2026-12-27) the refusals
/// between good reads of one item lasted 0.5 to 3.7 s.
pub const REFUSED_FOR_IF_READ: Duration = Duration::from_secs(5);

/// How long before the first refusal a good read may be for
/// [`REFUSED_FOR_IF_READ`] to hold. Our choice.
pub const READ_WELL_WITHIN: Duration = Duration::from_secs(10);

/// How often the thread reports its counts while it is called (`watch:
/// minute: …`).
pub const MINUTE_EVERY: Duration = Duration::from_secs(60);

/// Black copies in a row after which the watch says it cannot copy the
/// game's window.
pub const BLACK_IN_A_ROW: u32 = 10;

/// How long `App::shutdown` waits for the watch thread to end.
pub const WATCH_STOP_DEADLINE: Duration = Duration::from_secs(2);

/// A window's client area on the screen, in physical pixels (`right` and
/// `bottom` are exclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl ClientRect {
    pub fn width(&self) -> u32 {
        (i64::from(self.right) - i64::from(self.left)).clamp(0, i64::from(u32::MAX)) as u32
    }

    pub fn height(&self) -> u32 {
        (i64::from(self.bottom) - i64::from(self.top)).clamp(0, i64::from(u32::MAX)) as u32
    }
}

/// Where the game's window is, as the backend found it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameWindow {
    /// The game is the window in front: its handle (for the backend's own
    /// later reads of it) and its client area.
    InFront { handle: isize, client: ClientRect },
    /// Another window is in front.
    NotInFront,
    /// The game is in front but minimized: it has no client area.
    Minimized,
}

/// Whether Windows' OCR reads English.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OcrReadiness {
    /// Ready, with the language tag it reads (`en-US`).
    Ready { language: String },
    /// No English OCR is installed: the watch reads nothing.
    NoEnglish,
}

/// A system call of the backend failed: which, and the system's error.
/// Logged as `error: watch: <call> failed: <error>`, once until a call
/// succeeds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchFailure {
    pub call: String,
    pub error: String,
}

/// What the app needs from the screen. `Send`: it is moved to the watch
/// thread and called there alone, never with the app's lock held.
pub trait ScreenBackend: Send {
    /// The game's window if it is the window in front, or why not.
    fn game_window(&mut self) -> Result<GameWindow, WatchFailure>;
    /// Whether Windows' OCR reads English. Asked once, before the first
    /// read.
    fn ocr_readiness(&mut self) -> Result<OcrReadiness, WatchFailure>;
    /// The item tooltips in the game's client area `client` (physical
    /// screen pixels) of the window `handle` the last
    /// [`ScreenBackend::game_window`] gave: `ch-watch`'s read, which
    /// reports a tooltip under the overlay's window as covered. Its copies,
    /// crops and lines stay in memory and are dropped after the read.
    fn read_tooltips(
        &mut self,
        handle: isize,
        client: ClientRect,
    ) -> Result<TooltipRead, WatchFailure>;
    /// One look for the game's reveal window (the Well of Souls) in one copy
    /// of the client, asked at a guided craft's reveal step and, while no craft
    /// is guided, with *Show tiers without a craft* on. When the
    /// window is not there the same copy's tooltips are the answer
    /// ([`RevealLook::NoWindow`]), so one copy serves both; when it is, no
    /// tooltip is read, since the window shows the item's own frame (a static
    /// reading), which could pass for one. Without a craft `ask` wants no
    /// tooltips, and none are looked for ([`RevealLook::NotThere`]). `ask`
    /// gives the app's own badges,
    /// whose pixels are not the game's, and says whether to read the options'
    /// text or only whether the window is there. An option under the overlay's
    /// window is [`RevealLook::Covered`]. As with the tooltips, its copies,
    /// crops and lines are dropped after the read. A backend without a reader
    /// for the window has this one, which answers with the tooltips and says
    /// that nothing was looked for ([`RevealLook::NoReader`]).
    fn read_reveal(
        &mut self,
        handle: isize,
        client: ClientRect,
        ask: &RevealAsk,
    ) -> Result<RevealLook, WatchFailure> {
        if !ask.tooltips {
            return Ok(RevealLook::NoReader(TooltipRead::NoTooltip));
        }
        self.read_tooltips(handle, client).map(RevealLook::NoReader)
    }
    /// The reader's counts since they were last taken (copies, tooltips,
    /// OCR calls), for the minute line.
    fn take_counts(&mut self) -> ReadCounts;
}

/// The screen backend [`crate::AppConfig`] takes, how its thread ticks and
/// the clock it counts with.
pub struct ScreenSetup {
    pub(crate) backend: Box<dyn ScreenBackend>,
    pub(crate) manual: bool,
    pub(crate) clock: Box<dyn Clock>,
}

impl ScreenSetup {
    /// The thread ticks on its own clock ([`WINDOW_EVERY`]).
    pub fn new(backend: Box<dyn ScreenBackend>) -> ScreenSetup {
        ScreenSetup {
            backend,
            manual: false,
            clock: Box::new(SteadyClock::new()),
        }
    }

    /// The thread ticks only on [`crate::App::tick_watch`] (tests and the
    /// fixtures), and reads on every tick it may.
    pub fn manual(backend: Box<dyn ScreenBackend>) -> ScreenSetup {
        ScreenSetup {
            manual: true,
            ..ScreenSetup::new(backend)
        }
    }

    /// The clock the confirmation, the read interval and the minute line
    /// count with, in place of the monotonic clock (tests).
    pub fn with_clock(self, clock: Box<dyn Clock>) -> ScreenSetup {
        ScreenSetup { clock, ..self }
    }
}

/// What the backend is called for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Watching {
    /// Nothing: it is not called.
    #[default]
    Nothing,
    /// A guided craft, whatever its guide says.
    Craft,
    /// The reveal window alone, while no craft is guided, for the tiers of its
    /// options.
    RevealAlone,
}

impl Watching {
    /// Whether the backend is called at all.
    pub(crate) fn any(self) -> bool {
        self != Watching::Nothing
    }
}

/// The shortest time between two reads on the thread's own clock, `there`
/// being whether the last look without a craft found the reveal window.
fn read_every(watching: Watching, there: bool) -> Duration {
    if watching == Watching::RevealAlone && !there {
        LOOK_EVERY
    } else {
        READ_EVERY
    }
}

/// What the thread should do now, from `App`.
#[derive(Debug, Clone)]
pub(crate) struct Demand {
    pub(crate) generation: u64,
    pub(crate) watching: Watching,
    /// Read while the game is in front: the tooltips, and the reveal window
    /// as `reveal` says.
    pub(crate) read: bool,
    /// Look for the reveal window first, while reading: the step is a reveal
    /// and its options are to be labelled; or no craft is guided, and it is all
    /// there is to look for.
    pub(crate) reveal: bool,
    /// The item the current step was shown on, while reading.
    pub(crate) item: Option<Box<Item>>,
    /// What that step can do to it, while reading.
    pub(crate) step: StepChange,
}

impl Demand {
    fn idle() -> Demand {
        Demand {
            generation: 0,
            watching: Watching::Nothing,
            read: false,
            reveal: false,
            item: None,
            step: StepChange::default(),
        }
    }
}

/// Whether the reveal window is looked for at a step that wants it, and why
/// not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Looks {
    Looking,
    /// The item's text does not say what its reveal can offer (not exactly
    /// one unrevealed modifier, or one with no side).
    NotSaid,
    /// The backend has no reader for the window.
    NoReader,
}

impl Looks {
    /// Its `diag.log` line.
    pub(crate) fn diag_line(self) -> &'static str {
        match self {
            Looks::Looking => "reveal: looking",
            Looks::NotSaid => "reveal: not looking (the item does not say what it can reveal)",
            Looks::NoReader => "reveal: not looking (no reader)",
        }
    }
}

/// What the looks for the reveal window tell `App`.
#[derive(Debug)]
pub(crate) enum RevealReport {
    /// Whether the window is looked for.
    Looks(Looks),
    /// The window is there and its options are being read, or read again.
    Reading,
    /// The window is there and its options show no text.
    Blank,
    /// They were read many times and gave no set by two reads alike: what
    /// the reads differ in.
    Unsettled(Unsettled),
    /// An option lies under the guide overlay.
    Covered,
    /// These options, counted from 0, were left unread by one look because
    /// the badges' own window lay over them
    /// ([`crate::RevealOptions::under_labels`]).
    UnderLabels(Vec<usize>),
    /// A set was confirmed: what was read, the items it offers for the
    /// engine, and the options its last read left as
    /// [`RevealReport::UnderLabels`] says.
    Set(Box<Confirmed>, RevealSet, Vec<usize>),
    /// A set was confirmed while no craft is guided: the tiers its options may
    /// be, in words, or why there are none.
    Tiers(Box<TiersOnly>),
    /// The confirmed set stands elsewhere.
    Moved(RevealLayout),
    /// The window is not there.
    Gone,
    /// [`BLACK_IN_A_ROW`] black copies in a row: whether it is there is not
    /// known.
    NotRead,
}

/// What one read saw, as `App` keeps it for the watch line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Seen {
    NoTooltip,
    Covered,
    AnotherItem,
    /// Unreadable, and whether the reason comes from the demand's item
    /// itself ([`from_the_item`]), so that no hover can read it.
    Unreadable {
        why: Unreadable,
        from_item: bool,
    },
    /// The bone was used, and no hover can tell what it did
    /// ([`bone_unclear`]).
    BoneUnclear,
    Unchanged,
    /// The item, changed: the read item's key.
    Changed(ItemKey),
    /// [`BLACK_IN_A_ROW`] black copies in a row, or more.
    Black,
}

impl Seen {
    /// Its `diag.log` line. A refusal's names its reason in fixed words, then
    /// `detail`, the matcher's: counts, places and ids of the app's data, never
    /// a word or a number the OCR read.
    pub(crate) fn diag_line(&self, detail: Option<&RefusalDetail>) -> String {
        let refused = |why: &str| match detail {
            Some(detail) => format!("watch: tooltip unreadable ({why}; {detail})"),
            None => format!("watch: tooltip unreadable ({why})"),
        };
        let state = match self {
            Seen::Black => return format!("watch: black: {BLACK_IN_A_ROW} copies in a row"),
            Seen::NoTooltip => "none",
            Seen::Covered => "covered by the overlay",
            Seen::AnotherItem => "another item",
            Seen::Unreadable { why, .. } => return refused(why.as_str()),
            Seen::BoneUnclear => return refused("what the bone did cannot be told"),
            Seen::Unchanged => "unchanged",
            Seen::Changed(_) => "changed",
        };
        format!("watch: tooltip {state}")
    }
}

/// What the thread tells `App`, with the demand's generation.
#[derive(Debug)]
pub(crate) enum Report {
    /// A look at the game's window.
    Window(Result<GameWindow, WatchFailure>),
    /// Whether the OCR reads English.
    Ocr(Result<OcrReadiness, WatchFailure>),
    /// A read: what it saw, what the log can say more of a refusal, whether
    /// the watch line stays as it was all the same ([`REFUSED_FOR`]) and, when
    /// a change was read twice alike, the read item and its key.
    Read {
        seen: Seen,
        detail: Option<RefusalDetail>,
        off_the_line: bool,
        confirmed: Option<(Box<Item>, ItemKey)>,
    },
    /// The reveal window's part of a read.
    Reveal(RevealReport),
    /// A look without a craft: whether its copy of the game's window was black
    /// for the [`BLACK_IN_A_ROW`]th time in a row, or more, or its call's
    /// failure.
    Copied(Result<bool, WatchFailure>),
    /// The read's call failed.
    ReadFailed(WatchFailure),
    /// A minute's counts, with the reads that left out text below
    /// the tooltip, and the looks for the reveal window when it was wanted at
    /// any time in it.
    Minute {
        counts: ReadCounts,
        busy_ms: u64,
        left_out: u32,
        looks: Option<LookCounts>,
    },
}

pub(crate) enum WatchMsg {
    Demand(Demand),
    /// One tick now (manual ticks), acknowledged once its reports applied.
    Tick(Sender<()>),
}

/// The watch thread and the way to it; dropping `tx` ends the thread.
pub(crate) struct Watch {
    pub(crate) tx: Sender<WatchMsg>,
    pub(crate) handle: JoinHandle<()>,
    pub(crate) manual: bool,
}

/// Starts the watch thread over `setup`'s backend.
pub(crate) fn spawn(app: Weak<App>, setup: ScreenSetup) -> std::io::Result<Watch> {
    let (tx, rx) = mpsc::channel::<WatchMsg>();
    let manual = setup.manual;
    let handle = std::thread::Builder::new()
        .name("ch-watch".to_string())
        .spawn(move || run(app, rx, setup))?;
    Ok(Watch { tx, handle, manual })
}

/// The thread: waits for a demand; while that watches anything, ticks each
/// [`WINDOW_EVERY`] (or on each manual tick). Ends when `App` drops its
/// sender or is gone.
fn run(app: Weak<App>, rx: Receiver<WatchMsg>, setup: ScreenSetup) {
    let ScreenSetup {
        backend,
        manual,
        clock,
    } = setup;
    let mut w = Watcher {
        app,
        backend,
        clock,
        manual,
        demand: Demand::idle(),
        ocr: None,
        pending: None,
        reported: None,
        refused: None,
        read_well: None,
        blacks: 0,
        last_read: None,
        minute: None,
        busy: Duration::ZERO,
        left_out: 0,
        counted: None,
        tracker: Tracker::default(),
        alone: Tracker::default(),
        there: false,
        pool: None,
        looks: None,
        client_size: None,
    };
    let mut next: Option<Instant> = None;
    loop {
        let msg = match next {
            Some(at) if !manual && w.demand.watching.any() => {
                rx.recv_timeout(at.saturating_duration_since(Instant::now()))
            }
            _ => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match msg {
            Ok(WatchMsg::Demand(d)) => {
                next = match (w.demand.watching.any(), d.watching.any()) {
                    (_, false) => None,
                    (false, true) => Some(Instant::now()),
                    (true, true) => next,
                };
                w.set_demand(d);
            }
            Ok(WatchMsg::Tick(ack)) => {
                if w.demand.watching.any() && !w.tick() {
                    return;
                }
                let _ = ack.send(());
                continue;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if manual || !w.demand.watching.any() {
            continue;
        }
        if next.is_some_and(|at| Instant::now() >= at) {
            if !w.tick() {
                return;
            }
            next = Some(Instant::now() + WINDOW_EVERY);
        }
    }
}

/// The thread's state.
struct Watcher {
    app: Weak<App>,
    backend: Box<dyn ScreenBackend>,
    clock: Box<dyn Clock>,
    manual: bool,
    demand: Demand,
    /// The OCR reads English (`Some(true)`) or not, once asked.
    ocr: Option<bool>,
    /// A change read once in this generation: its key and when (clock ms).
    pending: Option<(ItemKey, u64)>,
    /// The change already reported in this generation.
    reported: Option<ItemKey>,
    /// The refusals that may keep off the watch line, while they follow each
    /// other.
    refused: Option<Refused>,
    /// The last good read, as long as the current step is shown on the item it
    /// read: that item's key and when (clock ms).
    read_well: Option<(ItemKey, u64)>,
    /// Black copies in a row.
    blacks: u32,
    /// The last read (clock ms), for [`read_every`].
    last_read: Option<u64>,
    /// When the current minute began (clock ms), while anything is watched.
    minute: Option<u64>,
    /// Time spent in backend calls and the matcher this minute.
    busy: Duration,
    /// This minute's reads that left out text below the tooltip.
    left_out: u32,
    /// This minute's looks for the reveal window; `None` while it was not
    /// wanted in it.
    counted: Option<LookCounts>,
    /// What the reads of the reveal window came to in this generation, at a
    /// guided craft's step.
    tracker: Tracker,
    /// The same while no craft is guided.
    alone: Tracker<LooseRead>,
    /// The last look without a craft found the window.
    there: bool,
    /// What the demand's item may be offered, once asked for in this
    /// generation; `Some(None)` when its text does not say.
    pool: Option<Option<RevealPool>>,
    /// Whether the reveal window is looked for, as this generation last
    /// reported it.
    looks: Option<Looks>,
    /// The client's size at the last look at the game's window in front.
    client_size: Option<(u32, u32)>,
}

/// Refused reads that follow each other.
struct Refused {
    /// When the first was read (clock ms).
    since: u64,
    /// How long they keep off the watch line.
    keep_off: Duration,
}

/// What a look for the reveal window leaves for the rest of the read.
enum Looked {
    /// The window is not there: the tooltips of the same copy, or the call's
    /// failure.
    Tooltips(Result<TooltipRead, WatchFailure>),
    /// The window is there: there is no tooltip to read.
    Window,
    /// The app is gone.
    AppGone,
}

fn ms(d: Duration) -> u64 {
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}

/// What a look that found the reveal window changes, each option read with
/// `read` and a set that counts reported by `set`, which is given the options
/// left as [`RevealReport::UnderLabels`] says.
fn followed<R: RowRead>(
    tracker: &mut Tracker<R>,
    now: u64,
    look: RevealLook,
    ask: &RevealAsk,
    read: impl Fn(&OptionBox) -> R,
    set: impl FnOnce(Box<Confirmed<R>>, Vec<usize>) -> RevealReport,
) -> Vec<RevealReport> {
    let mut under_labels = Vec::new();
    let tracked = match look {
        RevealLook::NoReader(_) | RevealLook::NoWindow(..) | RevealLook::NotThere(_) => None,
        // Its text not asked for, the window says nothing new; asked for, the
        // options show none.
        RevealLook::There => ask.text.then(|| tracker.blank()),
        RevealLook::Covered => Some(tracker.covered()),
        RevealLook::Options(mut options) => {
            under_labels = std::mem::take(&mut options.under_labels);
            let reads: Vec<R> = options.set.options.iter().map(read).collect();
            // The text ends here; the places go on.
            let (layout, complete) = (options.layout(), options.set.complete);
            drop(options);
            tracker.text(now, reads, complete, layout, &ask.badges)
        }
    };
    let under = (!under_labels.is_empty()).then(|| RevealReport::UnderLabels(under_labels.clone()));
    let unsettled = tracker.take_unsettled().map(RevealReport::Unsettled);
    let changed = tracked.map(|t| match t {
        Tracked::Reading => RevealReport::Reading,
        Tracked::Blank => RevealReport::Blank,
        Tracked::Covered => RevealReport::Covered,
        Tracked::Set(confirmed) => set(confirmed, under_labels),
        Tracked::Moved(layout) => RevealReport::Moved(layout),
        Tracked::Gone => RevealReport::Gone,
    });
    under.into_iter().chain(unsettled).chain(changed).collect()
}

/// The set as the engine ranks it: for each option the item revealing it, by
/// `pool`, would leave.
fn offered(pool: Option<&RevealPool>, set: &Confirmed) -> RevealSet {
    let option = |read: &OptionRead| match read {
        OptionRead::NoFit => RevealOption::NoFit,
        read => {
            let items: Option<Vec<Item>> = read
                .offers()
                .iter()
                .map(|o| pool.and_then(|p| p.revealed(o)))
                .collect();
            match items {
                Some(items) if !items.is_empty() => RevealOption::Offers(items),
                _ => RevealOption::Unread,
            }
        }
    };
    RevealSet {
        options: set.reads.iter().map(option).collect(),
        complete: set.complete,
        earlier_set: set.earlier_set,
    }
}

impl Watcher {
    fn set_demand(&mut self, d: Demand) {
        if d.generation != self.demand.generation {
            self.pending = None;
            self.reported = None;
            self.refused = None;
            // The item a step left is most often the one just read.
            if let Some((read, _)) = &self.read_well {
                if d.item.as_deref().and_then(item_key).as_ref() != Some(read) {
                    self.read_well = None;
                }
            }
            // What the app shows of the reveal window until the next look is
            // only known there: a look that finds none says so.
            self.start_over(d.reveal);
            self.pool = None;
            self.looks = None;
        }
        if d.watching != self.demand.watching {
            // A reveal is often a craft's last step: its looks are said.
            if self.counted.as_ref().is_some_and(LookCounts::any) {
                self.say_minute();
            }
            self.counted = None;
            self.minute = None;
            self.last_read = None;
            self.blacks = 0;
        }
        self.demand = d;
        self.count_looks();
    }

    /// What was read of the reveal window is forgotten; `told` is whether the
    /// app still shows something of it ([`Tracker::start_over`]).
    fn start_over(&mut self, told: bool) {
        self.tracker.start_over(told);
        self.alone.start_over(told);
        self.there = false;
    }

    /// From here on this minute's looks are counted, when the reveal window
    /// is wanted.
    fn count_looks(&mut self) {
        if self.demand.reveal {
            self.counted.get_or_insert_with(LookCounts::default);
        }
    }

    /// Reports the counts so far, which start over; false when the app is
    /// gone.
    fn say_minute(&mut self) -> bool {
        let counts = self.backend.take_counts();
        let busy_ms = ms(std::mem::take(&mut self.busy));
        let left_out = std::mem::take(&mut self.left_out);
        let looks = self.counted.take();
        self.report(Report::Minute {
            counts,
            busy_ms,
            left_out,
            looks,
        })
    }

    /// One tick while anything is watched: a look at the game's window, a read
    /// when one is wanted and due, the minute line when a minute passed. False
    /// when the app is gone.
    fn tick(&mut self) -> bool {
        let now = self.clock.now_ms();
        if self.minute.is_none() {
            // The counts of an earlier craft are not this minute's.
            let _ = self.backend.take_counts();
            self.busy = Duration::ZERO;
            self.left_out = 0;
            self.minute = Some(now);
        }
        let started = Instant::now();
        let window = self.backend.game_window();
        self.busy += started.elapsed();
        let front = match &window {
            Ok(GameWindow::InFront { handle, client }) => Some((*handle, *client)),
            _ => None,
        };
        if front.is_none() {
            // Nothing is read until it is back: no refusal follows another.
            self.refused = None;
        }
        let size = front.map(|(_, client)| (client.width(), client.height()));
        if size != self.client_size {
            // Nothing measured in the other client holds in this one. With
            // the game out of front the app forgot the options itself.
            self.start_over(self.demand.reveal && size.is_some());
            self.client_size = size;
        }
        if !self.report(Report::Window(window)) {
            return false;
        }
        if let Some((handle, client)) = front {
            let every = ms(read_every(self.demand.watching, self.there));
            let due = self.manual
                || self
                    .last_read
                    .is_none_or(|at| now.saturating_sub(at) >= every);
            if self.demand.read && due && !self.read(now, handle, client) {
                return false;
            }
        }
        if let Some(start) = self.minute {
            if now.saturating_sub(start) >= ms(MINUTE_EVERY) {
                self.minute = Some(now);
                let alive = self.say_minute();
                self.count_looks();
                return alive;
            }
        }
        true
    }

    /// One read, asking first whether the OCR reads English: at a reveal step
    /// the look for the reveal window, then the tooltips when it is not
    /// there; the matcher's verdict reported. Without a craft that look alone.
    /// False when the app is gone.
    fn read(&mut self, now: u64, handle: isize, client: ClientRect) -> bool {
        let alone = self.demand.watching == Watching::RevealAlone;
        if alone {
            // A question that fails is not asked again at every tick.
            self.last_read = Some(now);
        }
        if self.ocr.is_none() {
            let started = Instant::now();
            let ready = self.backend.ocr_readiness();
            self.busy += started.elapsed();
            if let Ok(r) = &ready {
                self.ocr = Some(matches!(r, OcrReadiness::Ready { .. }));
            }
            if !self.report(Report::Ocr(ready)) {
                return false;
            }
        }
        if self.ocr != Some(true) {
            return true;
        }
        if alone {
            return self.look_alone(now, handle, client);
        }
        if self.demand.item.is_none() {
            return true;
        }
        self.last_read = Some(now);
        let read = if self.demand.reveal {
            match self.look(now, handle, client) {
                Looked::Tooltips(read) => read,
                Looked::Window => return true,
                Looked::AppGone => return false,
            }
        } else {
            self.tooltips(handle, client)
        };
        let read = match read {
            Ok(read) => read,
            Err(failure) => {
                self.refused = None;
                self.tracker.start_over(false);
                return self.report(Report::ReadFailed(failure));
            }
        };
        self.blacks = if read == TooltipRead::Black {
            self.blacks.saturating_add(1)
        } else {
            0
        };
        // A black copy or two says nothing of the reveal window; a row of
        // them, that it can no longer be followed.
        let reveal = match self.blacks {
            0 => self.tracker.gone().map(|_| RevealReport::Gone),
            BLACK_IN_A_ROW.. => self.tracker.gone().map(|_| RevealReport::NotRead),
            _ => None,
        };
        if let Some(reveal) = reveal {
            if !self.report(Report::Reveal(reveal)) {
                return false;
            }
        }
        let Some(item) = self.demand.item.as_deref() else {
            return true;
        };
        let started = Instant::now();
        let judged = judge_step(&read, item, self.demand.step);
        drop(read);
        self.left_out += u32::from(judged.left_out);
        let (seen, confirmed) = self.judge(judged.kind, now);
        let off_the_line = self.keeps_off(&seen, now);
        self.busy += started.elapsed();
        self.report(Report::Read {
            seen,
            detail: judged.detail,
            off_the_line,
            confirmed,
        })
    }

    /// Whether the watch line stays as it was over this read: a refusal of what
    /// the copy showed, until such reads followed each other long enough
    /// ([`REFUSED_FOR`]). Anything else ends their row.
    fn keeps_off(&mut self, seen: &Seen, now: u64) -> bool {
        let read = match seen {
            Seen::Unreadable {
                from_item: false, ..
            } => {
                let read_well = self.read_well.as_ref();
                let refused = self.refused.get_or_insert_with(|| Refused {
                    since: now,
                    keep_off: match read_well {
                        Some((_, at)) if now.saturating_sub(*at) <= ms(READ_WELL_WITHIN) => {
                            REFUSED_FOR_IF_READ
                        }
                        _ => REFUSED_FOR,
                    },
                });
                return now.saturating_sub(refused.since) < ms(refused.keep_off);
            }
            Seen::Changed(key) => Some(key.clone()),
            Seen::Unchanged => self.demand.item.as_deref().and_then(item_key),
            _ => None,
        };
        self.refused = None;
        if let Some(key) = read {
            self.read_well = Some((key, now));
        }
        false
    }

    /// The tooltips in a copy of the client.
    fn tooltips(
        &mut self,
        handle: isize,
        client: ClientRect,
    ) -> Result<TooltipRead, WatchFailure> {
        let started = Instant::now();
        let read = self.backend.read_tooltips(handle, client);
        self.busy += started.elapsed();
        read
    }

    /// One look for the reveal window, with what it changes reported. The
    /// item's text decides what can be on offer; when it does not say, the
    /// window is not looked for and the tooltips are read as at any step.
    fn look(&mut self, now: u64, handle: isize, client: ClientRect) -> Looked {
        let item = self.demand.item.as_deref();
        let pool = self
            .pool
            .get_or_insert_with(|| item.and_then(RevealPool::of))
            .is_some();
        if !pool {
            if !self.say_looks(Looks::NotSaid) {
                return Looked::AppGone;
            }
            return Looked::Tooltips(self.tooltips(handle, client));
        }
        // The badges stand where the app last put them; read before the
        // copy, with no lock held across it.
        let badges = match self.app.upgrade() {
            Some(app) => app.reveal_badges(),
            None => return Looked::AppGone,
        };
        let ask = RevealAsk {
            badges,
            text: self.tracker.wants_text(now),
            tooltips: true,
        };
        let started = Instant::now();
        let look = self.backend.read_reveal(handle, client, &ask);
        self.busy += started.elapsed();
        let look = match look {
            Ok(look) => look,
            // Whether there is a reader is not known from it.
            Err(failure) => return Looked::Tooltips(Err(failure)),
        };
        if let Some(counted) = &mut self.counted {
            counted.add(&look);
        }
        let looks = match &look {
            RevealLook::NoReader(_) => Looks::NoReader,
            _ => Looks::Looking,
        };
        if !self.say_looks(looks) {
            return Looked::AppGone;
        }
        let look = match look {
            RevealLook::NoReader(read) | RevealLook::NoWindow(read, _) => {
                return Looked::Tooltips(Ok(read));
            }
            RevealLook::NotThere(_) => return Looked::Tooltips(Ok(TooltipRead::NoTooltip)),
            found => found,
        };
        let started = Instant::now();
        let pool = self.pool.as_ref().and_then(Option::as_ref);
        let reports = followed(
            &mut self.tracker,
            now,
            look,
            &ask,
            |o| pool.map_or(OptionRead::Unread, |p| p.read(o)),
            |set, under_labels| {
                let offered = offered(pool, &set);
                RevealReport::Set(set, offered, under_labels)
            },
        );
        self.busy += started.elapsed();
        // The window covers any hover: no change is half read, and the copy
        // was not black.
        self.blacks = 0;
        self.pending = None;
        self.refused = None;
        if self.report_reveal(reports) {
            Looked::Window
        } else {
            Looked::AppGone
        }
    }

    /// One look for the reveal window while no craft is guided, with what it
    /// changes reported: no tooltip is wanted, and no item says what can be on
    /// offer. False when the app is gone.
    fn look_alone(&mut self, now: u64, handle: isize, client: ClientRect) -> bool {
        let badges = match self.app.upgrade() {
            Some(app) => app.reveal_badges(),
            None => return false,
        };
        let ask = RevealAsk {
            badges,
            text: self.alone.wants_text(now),
            tooltips: false,
        };
        let started = Instant::now();
        let look = self.backend.read_reveal(handle, client, &ask);
        self.busy += started.elapsed();
        let look = match look {
            Ok(look) => look,
            Err(failure) => {
                self.start_over(false);
                return self.report(Report::Copied(Err(failure)));
            }
        };
        if let Some(counted) = &mut self.counted {
            counted.add(&look);
        }
        let looks = match &look {
            RevealLook::NoReader(_) => Looks::NoReader,
            _ => Looks::Looking,
        };
        let black = matches!(&look, RevealLook::NoWindow(TooltipRead::Black, _));
        self.blacks = if black {
            self.blacks.saturating_add(1)
        } else {
            0
        };
        let copied = Ok(self.blacks >= BLACK_IN_A_ROW);
        if !self.say_looks(looks) || !self.report(Report::Copied(copied)) {
            return false;
        }
        let found = matches!(
            &look,
            RevealLook::There | RevealLook::Covered | RevealLook::Options(_)
        );
        if !black {
            self.there = found;
        }
        let reports = if found {
            let started = Instant::now();
            let reports = followed(
                &mut self.alone,
                now,
                look,
                &ask,
                read_without_item,
                |set, under_labels| RevealReport::Tiers(Box::new(tiers_only(*set, &under_labels))),
            );
            self.busy += started.elapsed();
            reports
        } else {
            // As at a craft's step: a black copy or two says nothing of the
            // window; a row of them, that it can no longer be followed.
            let gone = match self.blacks {
                0 => self.alone.gone().map(|_| RevealReport::Gone),
                BLACK_IN_A_ROW.. => self.alone.gone().map(|_| RevealReport::NotRead),
                _ => None,
            };
            gone.into_iter().collect()
        };
        self.report_reveal(reports)
    }

    /// Reports each of `reports`; false when the app is gone.
    fn report_reveal(&self, reports: Vec<RevealReport>) -> bool {
        reports.into_iter().all(|r| self.report(Report::Reveal(r)))
    }

    /// Reports whether the reveal window is looked for when that changed in
    /// this generation; false when the app is gone.
    fn say_looks(&mut self, looks: Looks) -> bool {
        self.looks.replace(looks) == Some(looks)
            || self.report(Report::Reveal(RevealReport::Looks(looks)))
    }

    /// What a read saw, and the change it confirms: a change read again at
    /// least [`CONFIRM_AFTER`] after it was first read, not yet reported in
    /// this generation.
    fn judge(&mut self, kind: ReadKind, now: u64) -> (Seen, Option<(Box<Item>, ItemKey)>) {
        let item = match kind {
            ReadKind::Changed(item) => item,
            other => {
                self.pending = None;
                let seen = match other {
                    ReadKind::NoTooltip if self.blacks >= BLACK_IN_A_ROW => Seen::Black,
                    ReadKind::NoTooltip => Seen::NoTooltip,
                    ReadKind::Covered => Seen::Covered,
                    ReadKind::AnotherItem => Seen::AnotherItem,
                    ReadKind::Unreadable(why) => {
                        let step = self.demand.step;
                        let from_item = from_the_item(why, self.demand.item.as_deref(), step);
                        if !from_item && bone_unclear(why, step) {
                            Seen::BoneUnclear
                        } else {
                            Seen::Unreadable { why, from_item }
                        }
                    }
                    _ => Seen::Unchanged,
                };
                return (seen, None);
            }
        };
        // The read item joins by construction; one that does not cannot be
        // told from another.
        let Some(key) = item_key(&item) else {
            self.pending = None;
            return (
                Seen::Unreadable {
                    why: Unreadable::Ambiguous,
                    from_item: false,
                },
                None,
            );
        };
        if self.reported.as_ref() == Some(&key) {
            return (Seen::Changed(key), None);
        }
        match &self.pending {
            Some((k, at)) if *k == key => {
                if now.saturating_sub(*at) >= ms(CONFIRM_AFTER) {
                    self.pending = None;
                    self.reported = Some(key.clone());
                    (Seen::Changed(key.clone()), Some((item, key)))
                } else {
                    (Seen::Changed(key), None)
                }
            }
            _ => {
                self.pending = Some((key.clone(), now));
                (Seen::Changed(key), None)
            }
        }
    }

    /// Hands `report` to the app; false when the app is gone.
    fn report(&self, report: Report) -> bool {
        match self.app.upgrade() {
            Some(app) => {
                app.watch_report(self.demand.generation, report);
                true
            }
            None => false,
        }
    }
}

/// Joins `handle` if it ends before `deadline`.
pub(crate) fn join_by(handle: JoinHandle<()>, deadline: Instant) -> bool {
    while !handle.is_finished() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    handle.join().is_ok()
}

// ---------------------------------------------------------------------------
// The watch line (`ui-design.md` § "The screen watch's line"): Rust's copy.

pub const WATCHING_LINE: &str = "Watching: after the step, hover the item in the game.";
/// In place of [`WATCHING_LINE`] at a reveal step whose options are to be
/// labelled, while the reveal window is not looked for.
pub const NO_LABELS_LINE: &str =
    "No labels for these options: after the step, hover the item in the game.";
pub const UNCHANGED_LINE: &str = "Watching: the item has not changed yet.";
pub const ANOTHER_ITEM_LINE: &str =
    "Watching: that is another item; hover the one you are crafting.";
pub const CHECKING_LINE: &str = "Checking the change: keep hovering the item.";
pub const COVERED_LINE: &str =
    "The overlay covers the item: move it in Settings, or grab the item.";
pub const UNEXPECTED_LINE: &str =
    "The item changed in a way the guide did not expect: grab it to check.";
pub const BLACK_LINE: &str = "Can't copy the game's window: grab the item after each step.";
pub const NO_OCR_LINE: &str =
    "Can't read the screen (no English OCR): grab the item after each step.";
pub const WATCH_OFF_LINE: &str = "Screen reading is off: grab the item after each step.";
pub const NO_BACKEND_LINE: &str = "Screen reading is not available: grab the item after each step.";
/// On an item with a Forgemark or Bloodmark, and on a step that leaves or
/// finishes one, before any hover too: in [`item_unreadable_line`]'s form.
pub const MARK_LINE: &str =
    "Can't read the item (a Forgemark or Bloodmark): grab the item after each step.";
/// After a bone whose work no hover can tell, and at its step before any
/// hover when neither the item nor an omen says on which side the bone leaves
/// its modifier.
pub const BONE_LINE: &str = "Can't tell what the bone did: grab the item after this step.";
pub const NOT_IN_FRONT_LINE: &str = "Paused: the game is not in front.";
pub const MINIMIZED_LINE: &str = "Paused: the game is minimized.";
pub const STUCK_LINE: &str = "Paused: the guide is stuck.";

/// The unreadable line for a reason the read brought: `Can't read the item
/// (<reason>): hover it without Alt, or grab it.` The plain tooltip reads
/// best: with Alt held OCR lost some values in the owner's shots.
pub fn unreadable_line(why: Unreadable) -> String {
    format!(
        "Can't read the item ({}): hover it without Alt, or grab it.",
        unreadable_words(why)
    )
}

/// The unreadable line for a reason that comes from the item itself, which
/// no other hover can read: `Can't read the item (<reason>): grab the item
/// after each step.`
pub fn item_unreadable_line(why: Unreadable) -> String {
    format!(
        "Can't read the item ({}): grab the item after each step.",
        unreadable_words(why)
    )
}

/// Whether `why` comes from the item the step was shown on (`item`, the
/// demand's), not from the read: a modifier of it the data does not hold,
/// a fractured modifier it has itself, an unrevealed one that `step` does not
/// reveal or whose side its text does not say, a Forgemark, a Bloodmark or an
/// unknown mark it holds, or a `step` that leaves or finishes one. A
/// `NotEstablished` the read brought, on a plain item or at the reveal, does
/// not.
pub(crate) fn from_the_item(why: Unreadable, item: Option<&Item>, step: StepChange) -> bool {
    // The side an unrevealed modifier's reveal is read by, as the matcher
    // asks for it.
    let revealed_here = |i: &Item| {
        step.unrevealed == UnrevealedChange::Reveals
            && item_key(i).is_some_and(|key| key.unrevealed.is_some())
    };
    match why {
        Unreadable::UnknownModifier => true,
        Unreadable::NotEstablished => {
            step.marks_or_forges
                || item.is_some_and(|i| {
                    i.has_fractured()
                        || i.has_bench_mark()
                        || (i.has_unrevealed() && !revealed_here(i))
                })
        }
        _ => false,
    }
}

/// Whether `why`, which does not come from the item itself
/// ([`from_the_item`]), says that the bone of this `step` was used and no other
/// hover can tell what it did: the side of the modifier it left cannot be
/// told, or one the item held is not in the tooltip, taken by the bone or
/// lost by the OCR.
fn bone_unclear(why: Unreadable, step: StepChange) -> bool {
    why == Unreadable::NotEstablished && matches!(step.unrevealed, UnrevealedChange::Leaves(_))
}

/// The matcher's reason in the watch line's words.
pub fn unreadable_words(why: Unreadable) -> &'static str {
    match why {
        Unreadable::UnaccountedLine => "a line it does not know",
        Unreadable::MissingLine => "a line is missing",
        Unreadable::AmbiguousTier => "two tiers fit",
        Unreadable::Ambiguous => "the lines read more than one way",
        Unreadable::Rarity => "the rarity is unclear",
        Unreadable::NoBaseType => "the item has no base type",
        Unreadable::NoItemLevel => "the item has no item level",
        Unreadable::Cut => "it may be cut off at the window's edge",
        Unreadable::SeveralTooltips => "two tooltips show the item",
        Unreadable::NotEstablished => "an unrevealed or fractured modifier",
        Unreadable::UnknownModifier => "a modifier it does not know",
    }
}
