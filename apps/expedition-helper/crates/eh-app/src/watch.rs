//! The watch: when the app looks at the game, and what its looks come to.
//!
//! [`Watch::tick`] does what is due and says how long to wait for the next.
//! [`crate::App::start`] runs it on a thread of its own; a test takes the
//! watch ([`crate::App::watch`]) and ticks it by hand, on its own clock.
//!
//! **A look** comes every [`LOOK_EVERY`] while the switch is on. It asks which
//! window is in front and copies nothing unless that is the game.
//!
//! - *No list open*: one copy of the reader's small area. Only when that says
//!   that a list is open is the list's area copied, too, and read.
//! - *A list open*: one copy of the list's area and no other. The OCR runs only
//!   when the reader says that it shows other rows than the copy read last.
//!   When only the marks on their runes differ, those alone are looked at
//!   ([`Read::with_marks_of`]), and each row keeps the reward it read.
//! - *Something like a list, and no row in it*: read once. The next look copies
//!   the list's area once more, in case the first fell into the moment the
//!   panel was drawn. After that it is copied only when the small area changed.
//!   Neither copy is read unless it shows another picture than the one read.
//!
//! **Two reads alike** settle a list, and only a settled one gets labels. A
//! look that shows the picture just read counts as the second: the same picture
//! would read the same, so a still list is read once. That leans on the
//! reader's `same_list` and `same_rows`: a scrollbar that came or moved has to
//! make other rows of it, or what the first read said of hidden rows is never
//! asked again.
//!
//! **The rewards and the runes settle apart** ([`Watch::come_to`]), so that a
//! rune that reads otherwise never delays a value label or takes one away. Only a
//! picture that changed too much for the reader to call its rows the same takes
//! them away while it is read, whatever changed in it.
//!
//!
//! - *The rewards* settle by two looks that agree on the rows' rewards, the ends
//!   and the places ([`Read::same_rewards`]), or by one that shows the same rows,
//!   whatever their marks. The value labels, the note, the last list and the
//!   status line go by them alone.
//! - *The runes* settle by two looks in a row that agree on all of that and on
//!   every row's runes ([`Read::same_runes`]), or by one that shows the same
//!   picture, marks too. The rune labels and the last list's runes go by them
//!   ([`ShownRunes`]). Once shown they stay while looks differ, and can lose a
//!   name and not gain one; when a row names other runes than are shown for it,
//!   all of them go, and the wait begins anew.
//!
//! Rewards that do not agree start both over.
//!
//! **The labels** go on the first look that shows other rows, before those are
//! read, and within [`POINTER_EVERY`] when the mouse pointer comes onto the
//! list or its scrollbar. They come back only by a look that shows the rows
//! they stand beside, with the game still in front and the pointer elsewhere,
//! both asked right before. A look at the marks alone takes none down.
//!
//! **The app's own labels** are never read as a part of the list. They stand
//! outside of what is copied; but the game's window may move under them. So
//! their window's real place is asked for before each copy, and when it lies in
//! that copy the labels go and the look ends without one. The next look comes
//! after they left the screen.
//!
//! **The memory** of a list that scrolls ([`eh_core::memory`]) takes in every
//! read, settled or not, so that rows scrolled past count, and with each row the
//! runes it passes on ([`passed_on`]) or why they have no name, which can take
//! away the names of earlier reads. A look at the marks alone is such a read, too.
//! It is told, besides, in which look the runes settled ([`Watch::come_to`]), as
//! only such a one can give them back. What a read says of the list's ends holds
//! until a later one says otherwise. It is lost with the list, and when [`NO_LOOK_FOR`] passed without a look that saw it: the list
//! may have been closed and another one opened meanwhile.
//!
//! **What a look costs** is counted ([`Minute`]) and logged every
//! [`MINUTE_EVERY`], in copies, their pixels, reads and this thread's own CPU
//! time: a copy spends most of its 10 ms waiting. What Windows' OCR or the pages
//! do on other threads is not in that time.

use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Weak};
use std::time::Duration;

use eh_core::memory::Entry;
use eh_core::runes::{RowSeen, Seen, Tile, TileAt};
use eh_core::{
    read_or_why, End, Memory, PassedOn, Rewards, RowRead, Runes, Stretch, Unnamed, WhyUnnamed,
    WhyUnread,
};
use eh_watch::{
    Areas, BackendError, ClientSize, Image, List, ListRead, ListReader, Look, Mark, OddRow,
    PixelRect, Unseen,
};

use crate::app::{App, Looking};
use crate::glue::{CallFailed, Client, Screen};
use crate::list::{Beside, LastSettled, ShownRunes, Whys};
use crate::place::Place;
use crate::view::{Status, Task, BLACK_COPIES, UNSETTLED_SECONDS};

/// From the start of one look to the start of the next.
pub const LOOK_EVERY: Duration = Duration::from_millis(500);
/// How often the pointer is asked for while labels are up.
pub const POINTER_EVERY: Duration = Duration::from_millis(100);
/// After this long without a look that saw it, a list counts as another one
/// (chosen, not measured: three looks missed).
pub const NO_LOOK_FOR: Duration = Duration::from_secs(2);
/// How often the log says what the looks cost.
pub const MINUTE_EVERY: Duration = Duration::from_secs(60);
/// How far apart two reads may see an edge of the same row, in pixels: the row
/// under the mouse has another border (chosen, not measured).
const STILL: i32 = 2;

/// What the looks tell the app.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Watched {
    /// What the app is doing or cannot do, but for the labels' own part, which
    /// depends on the prices and on the label window.
    pub(crate) status: Status,
    /// The last list whose rewards settled; it stays after it was closed.
    pub(crate) list: Option<LastSettled>,
    /// The rows of [`Watched::list`] on the screen, while it is open.
    pub(crate) beside: Option<Beside>,
    /// The labels may stand: this look saw their rows, and the pointer is not
    /// on the list.
    pub(crate) up: bool,
}

/// The screen's calls that can fail, in the order the status line says them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Call {
    Window,
    Copy,
    English,
    Read,
    Scale,
    Pointer,
    Labels,
}

impl Call {
    fn task(self) -> Task {
        match self {
            Call::Window => Task::FindTheWindow,
            Call::Copy => Task::SeeTheGame,
            Call::English | Call::Read => Task::ReadTheList,
            Call::Scale | Call::Pointer | Call::Labels => Task::ShowTheLabels,
        }
    }
}

/// One read of a list, without the text it came from.
#[derive(Clone)]
struct Read {
    panel: PixelRect,
    list: PixelRect,
    /// The whole rows top to bottom.
    boxes: Vec<PixelRect>,
    /// Of all rows, the cut ones too, whether each is whole and what it gives:
    /// a tile is known by its row's place among them.
    all: Vec<(bool, Result<RowRead<'static>, WhyUnread>)>,
    /// Which of those is the first whole one.
    first_whole: usize,
    /// What the whole rows give and pass on, row for row.
    rows: Stretch<'static>,
    /// Why each of them did not read, or its runes got no name. For the log and
    /// the memory: another reason makes no other read.
    whys: Vec<Whys>,
    /// Why the list's fixed rune has no name, when it has none. For the memory
    /// alone.
    fixed_unnamed: Option<WhyUnnamed>,
    /// How many of them gave any text.
    with_text: usize,
    /// Rows that neither the view's edge cuts nor a known height fits. For the
    /// log alone, too.
    odd: Vec<OddRow>,
}

impl Read {
    /// `None` for a list that shows no whole row.
    fn of(list: List) -> Option<Read> {
        let first = list.rows.iter().position(|r| r.whole)?;
        let whole = list.rows[first..].iter().take_while(|r| r.whole);
        let whole: Vec<_> = whole.collect();
        // A cut row is one the app has not read.
        let end = |cut: bool, unseen: Unseen| match unseen {
            _ if cut => End::MoreRows,
            Unseen::No => End::Reached,
            Unseen::Yes => End::MoreRows,
            Unseen::Unknown => End::Unknown,
        };
        let text = |r: &&eh_watch::Row| r.text.as_deref().is_some_and(|t| !t.trim().is_empty());
        let read = |r: &eh_watch::Row| match r.text.as_deref() {
            Some(text) if r.whole => read_or_why(Rewards::shipped(), text),
            _ => Err(WhyUnread::NoText),
        };
        let all: Vec<_> = list.rows.iter().map(|r| (r.whole, read(r))).collect();
        let reads = || all[first..].iter().take(whole.len()).map(|(_, read)| read);
        let mut read = Read {
            panel: list.panel,
            list: list.list,
            boxes: whole.iter().map(|r| r.rect).collect(),
            first_whole: first,
            with_text: whole.iter().copied().filter(text).count(),
            odd: list.odd.clone(),
            whys: reads()
                .map(|read| Whys {
                    unread: read.err(),
                    unnamed: None,
                })
                .collect(),
            fixed_unnamed: None,
            rows: Stretch {
                rows: reads()
                    .map(|read| Entry {
                        read: read.ok(),
                        runes: None,
                    })
                    .collect(),
                above: end(first > 0, list.above),
                below: end(first + whole.len() < list.rows.len(), list.below),
            },
            all,
        };
        read.name_the_runes(&list);
        Some(read)
    }

    /// Takes the runes, and why they have no names, from the marks in `list`,
    /// whose rows are this read's.
    fn name_the_runes(&mut self, list: &List) {
        let reads: Vec<_> = self.all.iter().map(|(_, read)| *read).collect();
        let runes = passed_on(list, &reads);
        let rows = self.rows.rows.iter_mut().zip(&mut self.whys);
        for ((row, whys), runes) in rows.zip(runes.rows.into_iter().skip(self.first_whole)) {
            whys.unnamed = runes.as_ref().err().copied();
            row.runes = runes.ok();
        }
        self.fixed_unnamed = runes.fixed.err();
    }

    /// This read with the marks of `list`, a look that read no text; `None` when
    /// that has other whole rows.
    fn with_marks_of(&self, list: &List) -> Option<Read> {
        let whole = list.rows.iter().map(|row| row.whole);
        if !whole.eq(self.all.iter().map(|(whole, _)| *whole)) {
            return None;
        }
        let mut read = self.clone();
        read.name_the_runes(list);
        Some(read)
    }

    /// Why the memory gets no names from it, where it has none.
    fn unnamed(&self) -> Unnamed {
        Unnamed {
            rows: self.whys.iter().map(|whys| whys.unnamed).collect(),
            list: self.fixed_unnamed,
        }
    }

    /// Whether the two show rows with the same rewards in the same places, and
    /// the same ends.
    fn same_rewards(&self, other: &Read) -> bool {
        let near = |a: i32, b: i32| a.abs_diff(b) <= STILL.unsigned_abs();
        let still = |a: &PixelRect, b: &PixelRect| {
            near(a.left, b.left)
                && near(a.top, b.top)
                && near(a.right, b.right)
                && near(a.bottom, b.bottom)
        };
        let rewards = |read: &Read| -> Vec<Option<RowRead<'static>>> {
            read.rows.rows.iter().map(|row| row.read).collect()
        };
        rewards(self) == rewards(other)
            && (self.rows.above, self.rows.below) == (other.rows.above, other.rows.below)
            && still(&self.panel, &other.panel)
            && self
                .boxes
                .iter()
                .zip(&other.boxes)
                .all(|(a, b)| still(a, b))
    }

    /// Whether the rows of two reads with the same rewards pass on the same
    /// runes. Why one has no name is no part of it.
    fn same_runes(&self, other: &Read) -> bool {
        self.rows == other.rows
    }
}

/// The runes each row of a list passes on, and its fixed one, or why they have no
/// name: the reader's marks, given to the rules of [`eh_core::runes`]. `reads`:
/// what each of its rows gives.
fn passed_on(list: &List, reads: &[Result<RowRead<'static>, WhyUnread>]) -> PassedOn<'static> {
    let seen = |mark: Mark| match mark {
        Mark::Yes => Seen::Yes,
        Mark::No => Seen::No,
        Mark::Unsure => Seen::Unsure,
    };
    let tile = |tile: &eh_watch::Tile| Tile {
        carried: seen(tile.gold),
        fixed: seen(tile.blue),
    };
    let row = |(row, read): (&eh_watch::Row, &Result<RowRead<'static>, _>)| RowSeen {
        read: read.ok(),
        tiles: row.tiles.iter().map(tile).collect(),
    };
    let rows: Vec<RowSeen<'_>> = list.rows.iter().zip(reads).map(row).collect();
    let at = |at: TileAt| eh_watch::TileAt {
        row: at.row,
        tile: at.tile,
    };
    let alike = |a: TileAt, b: TileAt| match list.looks.between(at(a), at(b)) {
        Look::Alike => Some(true),
        Look::Different => Some(false),
        Look::Unsure => None,
    };
    Runes::shipped().passed_on(&rows, alike)
}

/// The list that is open.
struct Open {
    /// The copy whose text was read last. A picture with other marks has the same
    /// rows only by this one, or small changes could add up.
    copy: Image,
    /// The copy whose marks were looked at last, when its text was not read. A
    /// still list is compared with it alone.
    marks: Option<Image>,
    /// The rewards of the one, and the runes of the other.
    read: Read,
    /// Which remembered row its first one is.
    first: usize,
    /// When a look last saw the list.
    seen: Duration,
    /// Since when no two reads had the same rewards; `None` once two had.
    unsettled: Option<Duration>,
    /// What is to be shown of the runes, once the rewards settled.
    runes: ShownRunes,
    /// The look that the wait for the runes began with.
    waiting: Duration,
}

impl Open {
    /// The first look at a list, or at other rows of it.
    fn new(copy: Image, read: Read, first: usize, now: Duration) -> Open {
        Open {
            copy,
            marks: None,
            read,
            first,
            seen: now,
            unsettled: Some(now),
            runes: ShownRunes::Waiting,
            waiting: now,
        }
    }

    /// Takes away what the last look does not leave standing of the runes shown,
    /// and says whether there was any: the names of what is refused, or all of
    /// them when a row names others. It adds none. `memory` has taken in that
    /// look; `moved`: its rows have other places in it than before.
    fn lose_runes(&mut self, memory: &Memory<'static>, moved: bool, now: Duration) -> bool {
        let ShownRunes::Settled(shown) = &mut self.runes else {
            return false;
        };
        let mut seen = self
            .read
            .rows
            .rows
            .iter()
            .zip(shown.iter().skip(self.first));
        let others = |(row, shown): (&Entry<'static>, &Option<_>)| matches!((&row.runes, shown), (Some(a), Some(b)) if a != b);
        if moved || shown.len() != memory.rows().len() || seen.any(others) {
            self.runes = ShownRunes::Waiting;
            self.waiting = now;
            return true;
        }
        let mut lost = false;
        for (k, runes) in shown.iter_mut().enumerate() {
            if memory.refused(k).is_some() {
                lost |= runes.take().is_some();
            }
        }
        lost
    }
}

/// In what a look at the open list agrees with the look before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Agrees {
    /// Not in the rewards.
    InNothing,
    /// Not in the runes. `lost`: it took runes away that were shown.
    InTheRewards { lost: bool },
    /// In every row's runes, too.
    InAll,
}

/// Something the small area takes for a list, and no row in it.
struct Nothing {
    small: Image,
    list: Image,
    /// Looks in a row that found none.
    looks: u32,
}

/// What a copy of the list's area held.
enum Held {
    Rows(Image, Box<Read>),
    Nothing(Image),
    /// The OCR failed; it is noted.
    Failed,
}

/// Which area a copy is of.
#[derive(Clone, Copy)]
enum Of {
    Small,
    List,
}

/// What was done since the last minute line.
struct Minute {
    since: Duration,
    /// The thread's CPU time then, or the call that failed.
    cpu: Result<Duration, CallFailed>,
    looks: u32,
    /// Copies and their pixels, of the small area and of the list's.
    copies: [(u32, u64); 2],
    reads: u32,
    ocr_calls: u32,
}

/// See the module.
pub struct Watch {
    app: Weak<App>,
    screen: Box<dyn Screen>,
    reader: Box<dyn ListReader>,
    /// The switch as the last tick found it ([`App::permit`]).
    permit: Option<u64>,
    last_look: Option<Duration>,
    /// Whether Windows' OCR reads English, once asked.
    english: Option<bool>,
    /// The client's size at the last look.
    size: Option<ClientSize>,
    /// The client's size when the game was last in front, if the reader has no
    /// place for the list in it. It stays while the game is not in front.
    unplaced: Option<ClientSize>,
    /// What is said when nothing keeps the app from working.
    ordinary: Status,
    /// The calls that failed and have not worked since, by their own names.
    failed: BTreeMap<Call, String>,
    /// Black copies in a row.
    blacks: u32,
    /// How the last list did not read, until one does.
    misread: Option<Status>,
    open: Option<Open>,
    memory: Memory<'static>,
    nothing: Option<Nothing>,
    /// As in [`Watched`].
    list: Option<LastSettled>,
    beside: Option<Beside>,
    up: bool,
    /// The log's lines about the rows in view in these places, so that each is
    /// written once, however the runes alternate.
    logged: Vec<String>,
    /// The heights the log named of the open list's odd rows, so that each is
    /// named once.
    odd_logged: Vec<i32>,
    minute: Option<Minute>,
    /// The last minute line said that nothing was copied: no need to repeat it.
    said_idle: bool,
}

/// Ticks `watch` until the app stops or `woken` has no sender left; a message
/// is a tick before its time.
pub(crate) fn run(mut watch: Watch, woken: &Receiver<()>) {
    while let Some(wait) = watch.tick() {
        match woken.recv_timeout(wait) {
            Ok(()) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

impl Watch {
    pub(crate) fn new(app: &Arc<App>, looking: Looking) -> Watch {
        Watch {
            app: Arc::downgrade(app),
            screen: looking.screen,
            reader: looking.reader,
            permit: None,
            last_look: None,
            english: None,
            size: None,
            unplaced: None,
            ordinary: Status::FirstLook,
            failed: BTreeMap::new(),
            blacks: 0,
            misread: None,
            open: None,
            memory: Memory::default(),
            nothing: None,
            list: None,
            beside: None,
            up: false,
            logged: Vec::new(),
            odd_logged: Vec::new(),
            minute: None,
            said_idle: false,
        }
    }

    /// Does what is due, and gives how long to wait for the next; `None` once
    /// the app has stopped.
    pub fn tick(&mut self) -> Option<Duration> {
        let app = self.app.upgrade().filter(|app| !app.stopped())?;
        let app = app.as_ref();
        let now = app.steady();
        let permit = app.permit();
        if permit != self.permit {
            if permit.is_some() != self.permit.is_some() {
                self.say_minute(app, now);
            }
            self.start_over();
            self.permit = permit;
        }
        // Before the look that belongs to the next minute.
        if self
            .minute
            .as_ref()
            .is_some_and(|m| now >= m.since + MINUTE_EVERY)
        {
            self.say_minute(app, now);
        }
        if self.minute.is_none() {
            self.minute = Some(self.new_minute(now));
        }
        if self.permit.is_some() && self.english != Some(false) {
            if self.last_look.is_none_or(|at| now >= at + LOOK_EVERY) {
                self.last_look = Some(now);
                self.look(app, now);
            } else if self.up {
                self.mind_the_pointer(app);
            }
        }

        let now = app.steady();
        let mut next = self.minute.as_ref().map_or(now, |m| m.since) + MINUTE_EVERY;
        if self.permit.is_some() && self.english != Some(false) {
            next = next.min(self.last_look.map_or(now, |at| at + LOOK_EVERY));
            if self.up {
                next = next.min(now + POINTER_EVERY);
            }
        }
        Some(next.saturating_sub(now))
    }

    /// Forgets everything but what Windows' OCR can read and the last list.
    fn start_over(&mut self) {
        self.close();
        self.size = None;
        self.unplaced = None;
        self.ordinary = Status::FirstLook;
        self.failed.clear();
        self.blacks = 0;
        self.misread = None;
    }

    /// The list is closed, or may be: its labels and what was remembered of it
    /// go.
    fn close(&mut self) {
        self.open = None;
        self.memory.forget();
        self.nothing = None;
        self.beside = None;
        self.up = false;
        self.logged.clear();
        self.odd_logged.clear();
    }

    // -----------------------------------------------------------------------
    // One look.

    fn look(&mut self, app: &App, now: Duration) {
        self.count(|m| m.looks += 1);
        // Whatever this look comes to, its end puts a window astray right.
        self.own_labels(app);
        if let Some((client, areas)) = self.find_the_game(app) {
            if self
                .open
                .as_ref()
                .is_some_and(|o| now.saturating_sub(o.seen) > NO_LOOK_FOR)
            {
                self.start_the_memory_over(now);
            }
            match self.open.take() {
                Some(open) => self.look_at_the_list(app, now, &client, areas, open),
                None => self.look_for_a_list(app, now, &client, areas, None),
            }
        }
        self.tell(app);
    }

    /// The game's window when it is in front, and what to copy of it.
    fn find_the_game(&mut self, app: &App) -> Option<(Client, Areas)> {
        if self.english.is_none() {
            let english = self.screen.reads_english();
            self.english = self.worked(app, Call::English, english);
            match self.english {
                Some(true) => {}
                Some(false) => {
                    app.diag("watch: Windows has no English OCR, so nothing is looked at");
                    return None;
                }
                None => {
                    self.ordinary = Status::FirstLook;
                    return None;
                }
            }
        }
        let front = self.screen.game_in_front();
        let Some(front) = self.worked(app, Call::Window, front) else {
            self.close();
            self.ordinary = Status::FirstLook;
            return None;
        };
        let Some(client) = front else {
            self.close();
            self.size = None;
            self.ordinary = Status::NotInFront;
            return None;
        };
        if self.ordinary == Status::NotInFront {
            self.ordinary = Status::FirstLook;
        }
        let size = client.size();
        let areas = self.reader.areas(size);
        self.unplaced = areas.is_none().then_some(size);
        if self.size.replace(size) != Some(size) {
            self.close();
            app.diag(&format!(
                "watch: the game is in front, {}x{}{}",
                size.width,
                size.height,
                if areas.is_none() {
                    ", a size the list has no known place in"
                } else {
                    ""
                }
            ));
        }
        if areas.is_none() {
            self.ordinary = Status::FirstLook;
        }
        Some((client, areas?))
    }

    /// No list is open: one copy of the small area, and the list's area when
    /// that says it is. `empty`: the list's area as this look already read it,
    /// and found no row.
    fn look_for_a_list(
        &mut self,
        app: &App,
        now: Duration,
        client: &Client,
        areas: Areas,
        empty: Option<Image>,
    ) {
        let size = client.size();
        let Some(small) = self.copy(app, client, areas.small, Of::Small) else {
            return;
        };
        if !self.reader.panel_open(size, &small) {
            self.nothing = None;
            self.ordinary = Status::Ready;
            if self.misread == Some(Status::NoRowsFound) {
                self.misread = None;
            }
            return;
        }
        self.ordinary = Status::Reading;
        let before = self.nothing.take();
        let looks = before.as_ref().map_or(0, |n| n.looks);
        let unchanged = before.as_ref().filter(|n| n.small == small);
        if empty.is_none() && looks >= 2 && unchanged.is_some() {
            self.nothing = before;
            return;
        }
        let list = match empty {
            Some(copy) => copy,
            None => {
                let Some(copy) = self.copy(app, client, areas.list, Of::List) else {
                    self.nothing = before;
                    return;
                };
                let before = before.as_ref();
                match before.is_some_and(|n| self.reader.same_list(size, &n.list, &copy)) {
                    true => copy,
                    false => match self.read(app, size, copy) {
                        Held::Nothing(copy) => copy,
                        Held::Rows(copy, read) => {
                            let first = self.memory.see(read.rows.clone(), &read.unnamed());
                            self.open = Some(Open::new(copy, *read, first, now));
                            self.log_the_list(app);
                            return;
                        }
                        Held::Failed => {
                            self.ordinary = Status::FirstLook;
                            return;
                        }
                    },
                }
            }
        };
        if looks >= 1 {
            self.misread = Some(Status::NoRowsFound);
        }
        self.nothing = Some(Nothing {
            small,
            list,
            looks: looks + 1,
        });
    }

    /// A list is open: one copy of its area.
    fn look_at_the_list(
        &mut self,
        app: &App,
        now: Duration,
        client: &Client,
        areas: Areas,
        mut open: Open,
    ) {
        let size = client.size();
        let Some(copy) = self.copy(app, client, areas.list, Of::List) else {
            self.up = false;
            self.open = Some(open);
            return;
        };
        let looked_at = open.marks.as_ref().unwrap_or(&open.copy);
        if self.reader.same_list(size, looked_at, &copy) {
            open.seen = now;
            self.come_to(app, now, open, Agrees::InAll);
            self.stand(app, client, areas);
            return;
        }
        if self.reader.same_rows(size, &open.copy, &copy) {
            if let Some(read) = self.look_at_the_marks(size, &copy, &open.read) {
                open.marks = Some(copy);
                let agrees = self.take_in(&mut open, read, now);
                self.come_to(app, now, open, agrees);
                self.stand(app, client, areas);
                return;
            }
        }
        // Gone before the read, which takes a while.
        self.up = false;
        self.tell(app);
        match self.read(app, size, copy) {
            Held::Rows(copy, read) => {
                (open.copy, open.marks) = (copy, None);
                let agrees = self.take_in(&mut open, *read, now);
                self.come_to(app, now, open, agrees);
                if agrees != Agrees::InNothing {
                    self.stand(app, client, areas);
                }
            }
            Held::Nothing(copy) => {
                self.close();
                self.look_for_a_list(app, now, client, areas, Some(copy));
            }
            Held::Failed => {
                self.close();
                self.ordinary = Status::FirstLook;
            }
        }
    }

    /// `before` with the marks of a copy that shows the same rows, looked at
    /// without the OCR; `None` when that finds other rows than were read.
    fn look_at_the_marks(&mut self, size: ClientSize, copy: &Image, before: &Read) -> Option<Read> {
        let read = self.reader.read_list(size, copy, &mut |_| Ok(Vec::new()));
        self.count(|m| m.reads += 1);
        match read {
            Ok(ListRead::List(list)) => before.with_marks_of(&list),
            _ => None,
        }
    }

    /// Puts a new read in the place of `open`'s last one and into the memory, and
    /// says how far the two agree.
    fn take_in(&mut self, open: &mut Open, read: Read, now: Duration) -> Agrees {
        let rewards = open.read.same_rewards(&read);
        let runes = open.read.same_runes(&read);
        let first = self.memory.see(read.rows.clone(), &read.unnamed());
        let moved = open.first != first;
        (open.read, open.first, open.seen) = (read, first, now);
        match (rewards, runes) {
            (false, _) => Agrees::InNothing,
            (true, true) => Agrees::InAll,
            (true, false) => Agrees::InTheRewards {
                lost: open.lose_runes(&self.memory, moved, now),
            },
        }
    }

    /// What a look at the open list comes to. The one place where the rewards
    /// settle, and the runes, each by a rule of its own (see the module).
    fn come_to(&mut self, app: &App, now: Duration, mut open: Open, agrees: Agrees) {
        let too_long =
            |since: Duration| now.saturating_sub(since) >= Duration::from_secs(UNSETTLED_SECONDS);
        if agrees == Agrees::InNothing {
            let since = *open.unsettled.get_or_insert(now);
            // These rows are looked at for the first time: the wait for their
            // runes does not count a scroll that led to them.
            (open.runes, open.waiting) = (ShownRunes::Waiting, now);
            if too_long(since) {
                self.misread = Some(Status::Unsettled);
            }
            self.other_rows_to_log();
            self.open = Some(open);
            self.log_the_list(app);
            return;
        }
        let first_settled = open.unsettled.take().is_some();
        let rows = open.read.boxes.len();
        self.misread = (open.read.with_text == 0).then_some(Status::NoTextRead { rows });
        if agrees == Agrees::InAll {
            self.memory
                .settled(open.first, &open.read.rows, &open.read.unnamed());
            let runes = self.memory.rows().iter().map(|row| row.runes.clone());
            open.runes = ShownRunes::Settled(runes.collect());
        } else if open.runes == ShownRunes::Waiting && too_long(open.waiting) {
            open.runes = ShownRunes::NotRead;
            app.diag(&format!(
                "watch: the runes of the open list did not read alike twice in \
                 {UNSETTLED_SECONDS} seconds; its rows say Rune not read"
            ));
        }
        self.list = Some(LastSettled {
            memory: self.memory.clone(),
            runes: open.runes.clone(),
        });
        self.open = Some(open);
        // After the rewards settled, only what the rune labels then say is news.
        if first_settled || matches!(agrees, Agrees::InAll | Agrees::InTheRewards { lost: true }) {
            self.log_the_list(app);
        }
        self.log_odd_rows(app);
    }

    /// Lets the log say again of other rows, or of other places, what it said
    /// before; only the last line is not written twice in a row.
    fn other_rows_to_log(&mut self) {
        self.logged.drain(..self.logged.len().saturating_sub(1));
    }

    /// The log's line about the open list, unless it was written of these rows in
    /// these places before.
    fn log_the_list(&mut self, app: &App) {
        let Some(open) = &self.open else { return };
        let line = app.list_line(&self.memory, open.first, &open.read.whys);
        if !self.logged.contains(&line) {
            app.diag(&line);
            self.logged.push(line);
        }
    }

    /// One line in the log for each height of an odd row, once per list. Only
    /// once the list settled, since one look may show a row half drawn. That
    /// makes such a line rarer and does not rule it out: two reads are alike by
    /// their whole rows ([`Read::same_rewards`]), so an odd row's height may still
    /// be a passing one.
    fn log_odd_rows(&mut self, app: &App) {
        let Some(open) = &self.open else { return };
        for OddRow { height, known } in &open.read.odd {
            // The same row under the mouse is higher by its two borders.
            let near = |h: &i32| h.abs_diff(*height) <= 2 * STILL.unsigned_abs();
            if !self.odd_logged.iter().any(near) {
                app.diag(&format!(
                    "watch: a row of the list is {height} px high and clear of the view's edges; \
                     the known heights are {} and {} px, so it counts as cut",
                    known[0], known[1]
                ));
                self.odd_logged.push(*height);
            }
        }
    }

    /// Lets the labels of the settled list stand, which this look saw, unless
    /// the pointer is on the list.
    fn stand(&mut self, app: &App, client: &Client, areas: Areas) {
        let was_up = std::mem::take(&mut self.up);
        let scale = self.screen.scale_percent(client);
        let Some(scale_percent) = self.worked(app, Call::Scale, scale) else {
            return;
        };
        let Some(open) = &self.open else { return };
        self.beside = Some(Beside {
            first: open.first,
            place: Place {
                client: client.area,
                scale_percent,
                panel: open.read.panel,
                copied: [areas.small, areas.list],
                rows: open.read.boxes.clone(),
            },
        });
        // The read may have taken long enough to change windows; the next look
        // says so, if it did.
        if !was_up && self.screen.game_in_front() != Ok(Some(*client)) {
            return;
        }
        self.up = !self.pointer_on_the_list(app);
    }

    /// Between two looks: the labels step aside for the pointer.
    fn mind_the_pointer(&mut self, app: &App) {
        if self.pointer_on_the_list(app) {
            self.up = false;
            self.tell(app);
        }
    }

    /// Whether the pointer is on the list or its scrollbar; yes when it cannot
    /// be told.
    fn pointer_on_the_list(&mut self, app: &App) -> bool {
        let pointer = self.screen.pointer();
        let Some((x, y)) = self.worked(app, Call::Pointer, pointer) else {
            return true;
        };
        let (Some(open), Some(beside)) = (&self.open, &self.beside) else {
            return true;
        };
        let (list, client) = (open.read.list, beside.place.client);
        let (x, y) = (x - client.left, y - client.top);
        (list.left..list.right).contains(&x) && (list.top..list.bottom).contains(&y)
    }

    /// No look saw the open list for a while: only the rows of its last read
    /// are known to be in it, once two reads are alike again; and its runes are
    /// waited for anew.
    fn start_the_memory_over(&mut self, now: Duration) {
        self.memory.forget();
        self.odd_logged.clear();
        self.other_rows_to_log();
        if let Some(open) = &mut self.open {
            open.first = self
                .memory
                .see(open.read.rows.clone(), &open.read.unnamed());
            open.unsettled = Some(now);
            (open.runes, open.waiting) = (ShownRunes::Waiting, now);
        }
    }

    // -----------------------------------------------------------------------
    // The calls.

    /// Where the app's own label window is, `None` inside while it is not shown;
    /// `None` when that cannot be told.
    fn own_labels(&mut self, app: &App) -> Option<Option<PixelRect>> {
        let screen = &mut self.screen;
        let place = app.labels_are(|| screen.labels_place());
        self.worked(app, Call::Labels, place)
    }

    /// One copy, or `None` when there is none to go on with: the call failed,
    /// it came back black, the game's window or the app's labels were in the
    /// wrong place for it, or the switch went off since the look began.
    fn copy(&mut self, app: &App, client: &Client, area: PixelRect, of: Of) -> Option<Image> {
        if app.permit() != self.permit {
            return None;
        }
        let (left, top) = (client.area.left, client.area.top);
        let on_screen = PixelRect::new(
            left + area.left,
            top + area.top,
            left + area.right,
            top + area.bottom,
        );
        if self
            .own_labels(app)?
            .is_some_and(|w| w.intersects(&on_screen))
        {
            self.up = false;
            self.tell(app);
            return None;
        }
        self.count(|m| {
            let (copies, pixels) = &mut m.copies[of as usize];
            *copies += 1;
            *pixels +=
                u64::from(area.width().unsigned_abs()) * u64::from(area.height().unsigned_abs());
        });
        let copy = self.screen.copy(client, area);
        let Some(copy) = self.worked(app, Call::Copy, copy) else {
            if self.open.is_none() && self.ordinary == Status::Ready {
                self.ordinary = Status::FirstLook;
            }
            return None;
        };
        let copy = copy?;
        if copy.is_black() {
            self.blacks = self.blacks.saturating_add(1);
            return None;
        }
        self.blacks = 0;
        Some(copy)
    }

    fn read(&mut self, app: &App, size: ClientSize, copy: Image) -> Held {
        let (mut calls, mut error) = (0, None);
        let screen = &mut self.screen;
        let read = self.reader.read_list(size, &copy, &mut |image| {
            calls += 1;
            screen.read_text(image).map_err(|e| {
                let message = e.to_string();
                error = Some(e);
                BackendError::new(message)
            })
        });
        self.count(|m| {
            m.reads += 1;
            m.ocr_calls += calls;
        });
        let read =
            read.map_err(|e| error.unwrap_or_else(|| CallFailed::new("read_list", e.message)));
        match self.worked(app, Call::Read, read) {
            None => Held::Failed,
            Some(ListRead::NoList) => Held::Nothing(copy),
            Some(ListRead::List(list)) => match Read::of(list) {
                Some(read) => Held::Rows(copy, Box::new(read)),
                None => Held::Nothing(copy),
            },
        }
    }

    /// The call's answer; `None` when it failed, which is logged once and said
    /// on the status line until the same call works.
    fn worked<T>(&mut self, app: &App, call: Call, answer: Result<T, CallFailed>) -> Option<T> {
        match answer {
            Ok(answer) => {
                self.failed.remove(&call);
                Some(answer)
            }
            Err(e) => {
                // While the app closes its windows cannot be reached, which is
                // no fault.
                if self.failed.get(&call) != Some(&e.call) && !app.stopped() {
                    app.diag(&format!("error: watch: {e}"));
                }
                self.failed.insert(call, e.call);
                None
            }
        }
    }

    // -----------------------------------------------------------------------
    // What is told.

    fn status(&self) -> Status {
        if self.english == Some(false) {
            Status::NoEnglishOcr
        } else if let Some((call, name)) = self.failed.first_key_value() {
            Status::CallFailed {
                task: call.task(),
                call: name.clone(),
            }
        } else if let Some(ClientSize { width, height }) = self.unplaced {
            Status::UnplacedSize { width, height }
        } else if self.blacks >= BLACK_COPIES {
            Status::BlackCopies
        } else {
            self.misread.as_ref().unwrap_or(&self.ordinary).clone()
        }
    }

    fn tell(&self, app: &App) {
        let Some(permit) = self.permit else { return };
        let watched = Watched {
            status: self.status(),
            list: self.list.clone(),
            beside: self.beside.clone(),
            up: self.up,
        };
        app.watched(permit, watched);
    }

    fn count(&mut self, what: impl FnOnce(&mut Minute)) {
        if let Some(minute) = &mut self.minute {
            what(minute);
        }
    }

    fn new_minute(&mut self, now: Duration) -> Minute {
        Minute {
            since: now,
            cpu: self.screen.cpu_time(),
            looks: 0,
            copies: [(0, 0); 2],
            reads: 0,
            ocr_calls: 0,
        }
    }

    /// Ends the minute, or the part of one there was, with its line in the log.
    /// Of minutes in a row without a copy only the first is said.
    fn say_minute(&mut self, app: &App, now: Duration) {
        let Some(m) = self.minute.take() else { return };
        let [small, list] = m.copies;
        let idle = small.0 + list.0 == 0;
        if std::mem::replace(&mut self.said_idle, idle) && idle {
            return;
        }
        let cpu = m
            .cpu
            .and_then(|before| Ok(self.screen.cpu_time()?.saturating_sub(before)));
        let cpu = match cpu {
            Ok(used) => format!(
                "{:.3} s of CPU time on the watch's own thread",
                used.as_secs_f64()
            ),
            Err(e) => format!("CPU time not known, {e}"),
        };
        app.diag(&format!(
            "watch: minute: {} s, {} looks, {} small copies of {} px, {} list copies of {} px, \
             {} reads with {} OCR calls, {cpu}",
            now.saturating_sub(m.since).as_secs(),
            m.looks,
            small.0,
            small.1,
            list.0,
            list.1,
            m.reads,
            m.ocr_calls,
        ));
    }
}
