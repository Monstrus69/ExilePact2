//! The reveal window's labels: while a guided craft is on its reveal step,
//! the modifiers the game's reveal window (the Well of Souls) offers are
//! read, each gets a badge with its tier, and the one that is best for the
//! craft is marked and named in the watch line. With *Show tiers without a
//! craft* on and no craft guided, each gets its tier and nothing else.
//!
//! This module holds what has no state of `App`'s in it:
//!
//! - what the screen backend is asked and answers ([`RevealAsk`],
//!   [`RevealLook`], [`RevealOptions`]): one copy of the game's client serves
//!   the look for the reveal window and, when it is not there and a craft is
//!   guided, the tooltips;
//! - what several reads come to ([`Tracker`]): a set counts once two reads
//!   at least [`CONFIRM_AFTER`] apart gave the same options in the same
//!   order, or once [`SETTLE_READS`] in a row differ in nothing but rows
//!   that some of them could not read, which then count as unread, and in
//!   whether every option was found; from then on the text is read at most
//!   every [`REVEAL_TEXT_EVERY`], and the reads between only ask whether the
//!   window is still there;
//! - the words ([`RevealWords`], and [`TiersOnly`] without a craft): each
//!   badge's, the watch line's and the `diag.log` lines', as
//!   `docs/crafting-helper/ui-design.md` § "Reveal badges" gives them;
//! - where the badges go ([`place_badges`], pure).
//!
//! **The same offer or another.** Two reads of one row agree unless both
//! know it and differ: a row that turned unread, or a light that moved, is
//! the same offer, and what was read before is kept. A row that names
//! another modifier or another value is another offer: the badges go with the
//! first such read, and the new ones wait for a second one alike. A
//! *second set*, which spends the one reroll of Omen of Abyssal Echoes, is a
//! confirmed set that may miss no option and has a row that differs from the
//! complete set confirmed before it, while the window stayed open. When the
//! window closed, the game left the front or its client changed size, the
//! next set is a first one again: whether reopening the window shows the
//! same offer is not established, and the advice then stays conditional.
//!
//! **Without a craft** no item is known, so an option is read by its own text
//! alone ([`LooseRead`]) and says only what it may be on any item. The reads are
//! compared as they are, each row for itself; only a set that counts is brought
//! down to the tiers the options have on the items that could offer them all
//! ([`tiers_only`]), and those are the answers by the data, all of them named.
//! No engine ranks it, and nothing is recommended.
//!
//! **Options without text.** A look that asked for the text and got only the
//! window ([`RevealLook::There`]) says that what was read no longer stands
//! there: the badges go, and the text is asked for again on every look.
//!
//! **The app's own badges are in the picture.** They are drawn on or beside
//! the options, so each look is given their places ([`RevealAsk::badges`]),
//! and the backend ignores those pixels. Text that runs under one is read up
//! to its edge alone: the badges then go, and the options are read again
//! without them. Where the backend finds the badges' window elsewhere, the
//! options under it are unread, and `diag.log` says that the labels, not the
//! OCR, are why ([`RevealOptions::under_labels`]).
//!
//! Every rectangle here is in the game's client, in physical pixels from its
//! top-left corner ([`RevealRect`]); `App` adds the client's place on the
//! screen. The options' text stays with the read: once matched, only the
//! modifiers' ids, tiers and values and the places are kept, and no line of
//! `diag.log` names a modifier.

use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use ch_engine::chain::TOLERANCE;
use ch_engine::{
    NoPick, OfferStanding, OfferWorth, OptionWorth, RevealAnswer, RevealPick, RevealRank,
};
use ch_watch::{
    tiers_without_item, LooseRead, Offer, OptionRead, OptionSet, SetTiers, TierOf, TooltipRead,
};

use crate::craft::word_list;
use crate::screen::CONFIRM_AFTER;
use crate::view::{RevealBadgeKind, RevealBadgeView, RevealPlace, RevealView};

/// The shortest time between two reads of the options' text once a set is
/// confirmed; the reads between only look whether the window is there (a
/// starting value, as [`crate::screen::READ_EVERY`] is).
pub const REVEAL_TEXT_EVERY: Duration = Duration::from_millis(1000);

/// After this many reads of the text in a row that gave no set, what they
/// differ in is said, and a row that some of them could not read no longer
/// keeps the others waiting (a starting value: about three seconds).
const SETTLE_READS: usize = 6;

/// How far a measured edge may move between two reads, in physical pixels,
/// and still be the same place: the badges are not placed again for it.
const MOVED_PX: i32 = 3;

// ---------------------------------------------------------------------------
// Places.

/// A rectangle in the game's client: physical pixels from the client's
/// top-left corner (`right` and `bottom` are exclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevealRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl RevealRect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> RevealRect {
        RevealRect {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn width(&self) -> i32 {
        self.right.saturating_sub(self.left)
    }

    pub fn height(&self) -> i32 {
        self.bottom.saturating_sub(self.top)
    }

    /// Whether the two share a pixel; touching edges do not.
    pub fn intersects(&self, other: &RevealRect) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }

    pub fn contains(&self, other: &RevealRect) -> bool {
        self.left <= other.left
            && self.top <= other.top
            && self.right >= other.right
            && self.bottom >= other.bottom
    }

    /// Every edge moved out by `by` (in, when negative).
    fn grown(&self, by: i32) -> RevealRect {
        RevealRect {
            left: self.left.saturating_sub(by),
            top: self.top.saturating_sub(by),
            right: self.right.saturating_add(by),
            bottom: self.bottom.saturating_add(by),
        }
    }

    fn union(&self, other: &RevealRect) -> RevealRect {
        RevealRect {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    fn moved_from(&self, other: &RevealRect) -> bool {
        let far = |a: i32, b: i32| a.abs_diff(b) > MOVED_PX as u32;
        far(self.left, other.left)
            || far(self.top, other.top)
            || far(self.right, other.right)
            || far(self.bottom, other.bottom)
    }
}

/// The panel the options stand in, and what else of the game's window a
/// badge beside it could cover.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevealPanel {
    pub rect: RevealRect,
    /// The window's title, its close button and the Confirm button.
    pub keep_clear: Vec<RevealRect>,
}

/// What one option looks like on the screen, without its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionPlace {
    /// The option; its badge's middle is this one's.
    pub rect: RevealRect,
    /// The box around all of its text's lines.
    pub text: RevealRect,
    /// The row's own bounds, when they were measured.
    pub row: Option<RevealRect>,
}

/// Where a set's options and their panel are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevealLayout {
    /// One for each option, in the set's order.
    pub options: Vec<OptionPlace>,
    /// `None`: not measured, so no badge can go beside it.
    pub panel: Option<RevealPanel>,
}

impl RevealLayout {
    /// `new`, whose options read as `reads`, with what it could not measure
    /// and this one had, while the options stand where they stood. A row that
    /// could not be read may have lost some of its text, which is on the
    /// screen all the same: it stands wherever either of the two saw it.
    fn keep<R: RowRead>(&self, mut new: RevealLayout, reads: &[R]) -> RevealLayout {
        let mut both = new.options.iter().zip(&self.options);
        if both.any(|(now, before)| now.rect.moved_from(&before.rect)) {
            return new;
        }
        let before = self.options.iter().zip(reads);
        for (now, (before, read)) in new.options.iter_mut().zip(before) {
            now.row = now.row.or(before.row);
            if read.is_unread() {
                now.text = now.text.union(&before.text);
            }
        }
        new.panel = new.panel.or_else(|| self.panel.clone());
        new
    }

    /// Whether anything stands elsewhere than in `before`, or was measured
    /// that was not then.
    fn moved_from(&self, before: &RevealLayout) -> bool {
        let far = |a: &Option<RevealRect>, b: &Option<RevealRect>| match (a, b) {
            (Some(a), Some(b)) => a.moved_from(b),
            (a, b) => a != b,
        };
        self.options.len() != before.options.len()
            || self.options.iter().zip(&before.options).any(|(a, b)| {
                a.rect.moved_from(&b.rect) || a.text.moved_from(&b.text) || far(&a.row, &b.row)
            })
            || match (&self.panel, &before.panel) {
                (Some(a), Some(b)) => {
                    a.rect.moved_from(&b.rect)
                        || a.keep_clear.len() != b.keep_clear.len()
                        || (a.keep_clear.iter().zip(&b.keep_clear)).any(|(a, b)| a.moved_from(b))
                }
                (a, b) => a != b,
            }
    }
}

// ---------------------------------------------------------------------------
// The backend's look.

/// What one look for the reveal window is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RevealAsk {
    /// The app's own badges, notches included, where they stand now: the
    /// backend ignores these pixels. A line of text that one of them cuts has
    /// its box end at that badge's edge, not at the last whole word before
    /// it: that is how text running under a badge is told from text beside
    /// one.
    pub badges: Vec<RevealRect>,
    /// Read the options' text. Without it only whether the window is there
    /// is asked, and no OCR runs for it.
    pub text: bool,
    /// Read the item tooltips of the same copy when the window is not there.
    /// Without it no tooltip is looked for or read: the answer is then
    /// [`RevealLook::NotThere`].
    pub tooltips: bool,
}

/// What one look saw, in one copy of the game's client.
#[derive(Debug, Clone, PartialEq)]
pub enum RevealLook {
    /// The backend has no reader for the window, so nothing was looked for:
    /// the copy's item tooltips, which go on as at any step; no tooltip when
    /// none were asked for.
    NoReader(TooltipRead),
    /// No reveal window: the item tooltips of the same copy instead, as
    /// [`crate::ScreenBackend::read_tooltips`] gives them (a black copy
    /// among them), and how far the reader got before it gave up, for the
    /// minute line: one of its own fixed words, never text it read. `None`
    /// for a black copy, or when it does not say.
    NoWindow(TooltipRead, Option<&'static str>),
    /// No reveal window, for a look that asked for no tooltips
    /// ([`RevealAsk::tooltips`]): whether there are any is not said. How far
    /// the reader got, as in [`RevealLook::NoWindow`]; a black copy is that one.
    NotThere(Option<&'static str>),
    /// The window is there and nothing of its options: their text was not asked
    /// for, or it was ([`RevealAsk::text`]) and none of them showed any.
    There,
    /// The window is there with an option under the guide overlay: nothing
    /// was read.
    Covered,
    /// The window's options.
    Options(RevealOptions),
}

/// The options of one read and where they stand.
#[derive(Debug, Clone, PartialEq)]
pub struct RevealOptions {
    /// Rectangles in client pixels.
    pub set: OptionSet,
    /// Each option's row, in the set's order, where its bounds were
    /// measured; an option past the list's end has none.
    pub rows: Vec<Option<RevealRect>>,
    /// The panel with what to keep clear around it; `None` when it was not
    /// measured.
    pub panel: Option<RevealPanel>,
    /// The options, counted from 0, whose lines were left out because the
    /// app's own labels' window lay over them where [`RevealAsk::badges`] did
    /// not say so. They read as unread; this tells them, for `diag.log` alone,
    /// from ones the OCR could not read.
    pub under_labels: Vec<usize>,
}

impl RevealOptions {
    /// The places alone, without the text.
    pub(crate) fn layout(&self) -> RevealLayout {
        let options = self.set.options.iter().enumerate();
        RevealLayout {
            options: options
                .map(|(k, o)| {
                    let rect =
                        RevealRect::new(o.rect.left, o.rect.top, o.rect.right, o.rect.bottom);
                    let text = o
                        .lines
                        .iter()
                        .map(|l| {
                            let b = &l.bbox;
                            RevealRect::new(b.left, b.top, b.right, b.bottom)
                        })
                        .reduce(|a, b| a.union(&b))
                        .unwrap_or(rect);
                    OptionPlace {
                        rect,
                        text,
                        row: self.rows.get(k).copied().flatten(),
                    }
                })
                .collect(),
            panel: self.panel.clone(),
        }
    }
}

// How the minute line names a look without the window whose reader gave no
// word of its own.
const BLACK_COPY: &str = "black copy";
const NO_REASON: &str = "no reason";

/// The looks for the window that a reader answered in one minute, counted on
/// the watch thread.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct LookCounts {
    looks: u32,
    /// Those that found the window.
    found: u32,
    /// The others, by how far the reader got.
    missed: BTreeMap<&'static str, u32>,
}

impl LookCounts {
    pub(crate) fn add(&mut self, look: &RevealLook) {
        let missed = match look {
            RevealLook::NoReader(_) => return,
            RevealLook::NoWindow(TooltipRead::Black, _) => Some(BLACK_COPY),
            RevealLook::NoWindow(_, why) | RevealLook::NotThere(why) => {
                Some(why.unwrap_or(NO_REASON))
            }
            RevealLook::There | RevealLook::Covered | RevealLook::Options(_) => None,
        };
        self.looks += 1;
        match missed {
            Some(why) => *self.missed.entry(why).or_default() += 1,
            None => self.found += 1,
        }
    }

    /// Whether there was a look at all.
    pub(crate) fn any(&self) -> bool {
        self.looks > 0
    }

    /// What the minute line ends with: `, 9 reveal looks, 6 found the window
    /// (black copy 1, no reason 2)`, the reasons in the order of their words.
    pub(crate) fn diag_part(&self) -> String {
        let missed: Vec<String> = (self.missed.iter())
            .map(|(why, n)| format!("{why} {n}"))
            .collect();
        let missed = if missed.is_empty() {
            String::new()
        } else {
            format!(" ({})", missed.join(", "))
        };
        format!(
            ", {} reveal looks, {} found the window{missed}",
            self.looks, self.found
        )
    }
}

// ---------------------------------------------------------------------------
// From reads to a confirmed set.

/// What one read makes of an option, as the [`Tracker`] compares reads: on the
/// item that waits for the reveal ([`OptionRead`]), or on any
/// ([`LooseRead`]).
pub(crate) trait RowRead: Clone + PartialEq {
    /// The option could not be read.
    const UNREAD: Self;

    fn is_unread(&self) -> bool {
        *self == Self::UNREAD
    }

    /// Whether the two, neither unread, may be the same offer.
    fn agrees(&self, other: &Self) -> bool;

    /// Whether the two are settled and name different offers.
    fn is_another(&self, other: &Self) -> bool;

    /// Whether it says more of the offer both are than `other` does.
    fn says_more(&self, other: &Self) -> bool;
}

/// Whether `new` of `old` answers are left, fewer and not none.
fn fewer(new: usize, old: usize) -> bool {
    new > 0 && new < old
}

impl RowRead for OptionRead {
    const UNREAD: OptionRead = OptionRead::Unread;

    /// They name an offer in common, or are both no offer of the item's.
    fn agrees(&self, other: &OptionRead) -> bool {
        match (self, other) {
            (OptionRead::NoFit, OptionRead::NoFit) => true,
            _ => self.offers().iter().any(|o| other.offers().contains(o)),
        }
    }

    fn is_another(&self, other: &OptionRead) -> bool {
        matches!((self, other), (OptionRead::Settled(a), OptionRead::Settled(b)) if a != b)
    }

    fn says_more(&self, other: &OptionRead) -> bool {
        fewer(self.offers().len(), other.offers().len())
    }
}

impl RowRead for LooseRead {
    const UNREAD: LooseRead = LooseRead::Unread;

    /// They show the same values, and one modifier of one item may be both.
    fn agrees(&self, other: &LooseRead) -> bool {
        match (self, other) {
            (
                LooseRead::Fits { values: a, fits },
                LooseRead::Fits {
                    values: b,
                    fits: others,
                },
            ) => a == b && fits.iter().any(|f| others.contains(f)),
            _ => false,
        }
    }

    /// Nothing is made of it without a craft: a second set only spends a
    /// reroll, and none is advised.
    fn is_another(&self, other: &LooseRead) -> bool {
        !self.is_unread() && !other.is_unread() && !self.agrees(other)
    }

    fn says_more(&self, other: &LooseRead) -> bool {
        fewer(self.fits().len(), other.fits().len())
    }
}

/// A set that counts: read twice alike, or settled by [`SETTLE_READS`] reads.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Confirmed<R = OptionRead> {
    pub(crate) reads: Vec<R>,
    /// The window shows that every option was found.
    pub(crate) complete: bool,
    /// A different set was confirmed before it while the window stayed open.
    pub(crate) earlier_set: bool,
    pub(crate) layout: RevealLayout,
}

/// What a look changes for the player.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Tracked<R = OptionRead> {
    /// The options are not known, or no longer: they are being read.
    Reading,
    /// The options show no text.
    Blank,
    /// An option lies under the guide overlay.
    Covered,
    /// A set was confirmed.
    Set(Box<Confirmed<R>>),
    /// The confirmed set stands elsewhere.
    Moved(RevealLayout),
    /// The window is not there.
    Gone,
}

/// What [`SETTLE_READS`] reads in a row that gave no set differ in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Unsettled {
    /// How many options there are.
    Count,
    /// These options, counted from 0.
    Options(Vec<usize>),
    /// Only whether every option was found.
    Completeness,
}

impl Unsettled {
    /// What `recent` differ in; `None` when they are alike, and so only too
    /// close together to count.
    fn of<R: RowRead>(recent: &VecDeque<TextRead<R>>) -> Option<Unsettled> {
        let first = recent.front()?;
        let rows = first.reads.len();
        if recent.iter().any(|r| r.reads.len() != rows) {
            return Some(Unsettled::Count);
        }
        let differs = |k: &usize| recent.iter().any(|r| r.reads[*k] != first.reads[*k]);
        let options: Vec<usize> = (0..rows).filter(differs).collect();
        if !options.is_empty() {
            return Some(Unsettled::Options(options));
        }
        let differs = recent.iter().any(|r| r.complete != first.complete);
        differs.then_some(Unsettled::Completeness)
    }

    /// Its `diag.log` line, which names no modifier.
    pub(crate) fn diag_line(&self) -> String {
        let what = match self {
            Unsettled::Count => "option count".to_string(),
            Unsettled::Options(options) => numbered(options),
            Unsettled::Completeness => "may be incomplete".to_string(),
        };
        format!("reveal: not settled ({what})")
    }
}

/// One read of the text.
struct TextRead<R> {
    reads: Vec<R>,
    complete: bool,
    layout: RevealLayout,
}

struct Pending<R> {
    reads: Vec<R>,
    complete: bool,
    /// When it was first read (clock ms).
    at: u64,
}

struct Shown<R> {
    reads: Vec<R>,
    complete: bool,
    layout: RevealLayout,
}

/// What the reads of the reveal window come to, on the watch thread.
pub(crate) struct Tracker<R = OptionRead> {
    /// Something other than "gone" was said last.
    told: bool,
    pending: Option<Pending<R>>,
    /// The last reads in a row that gave no set, oldest first: at most
    /// [`SETTLE_READS`].
    recent: VecDeque<TextRead<R>>,
    /// What those differ in, when the last read made them that many.
    unsettled: Option<Unsettled>,
    /// The confirmed set the badges stand on.
    shown: Option<Shown<R>>,
    /// The last complete set confirmed while the window stayed open.
    known: Option<Vec<R>>,
    earlier_set: bool,
    /// The last read of the text (clock ms).
    last_text: Option<u64>,
}

impl<R> Default for Tracker<R> {
    fn default() -> Tracker<R> {
        Tracker {
            told: false,
            pending: None,
            recent: VecDeque::new(),
            unsettled: None,
            shown: None,
            known: None,
            earlier_set: false,
            last_text: None,
        }
    }
}

impl<R: RowRead> Tracker<R> {
    /// Everything read is forgotten, as after a closed window. With
    /// `still_told` the next look without a window still says that it is
    /// gone.
    pub(crate) fn start_over(&mut self, still_told: bool) {
        *self = Tracker {
            told: still_told,
            ..Tracker::default()
        };
    }

    /// Whether the next look should read the options' text: until a set is
    /// confirmed on every look, then every [`REVEAL_TEXT_EVERY`].
    pub(crate) fn wants_text(&self, now: u64) -> bool {
        self.shown.is_none()
            || self
                .last_text
                .is_none_or(|at| now.saturating_sub(at) >= ms(REVEAL_TEXT_EVERY))
    }

    /// The window is not there.
    pub(crate) fn gone(&mut self) -> Option<Tracked<R>> {
        let told = self.told;
        self.start_over(false);
        told.then_some(Tracked::Gone)
    }

    /// The window is there with an option under the guide overlay.
    pub(crate) fn covered(&mut self) -> Tracked<R> {
        self.nothing_shown();
        Tracked::Covered
    }

    /// The window is there, and its options, whose text was asked for, show
    /// none.
    pub(crate) fn blank(&mut self) -> Tracked<R> {
        self.nothing_shown();
        Tracked::Blank
    }

    /// The window is there and its options cannot be read. It stayed open, so
    /// what was confirmed before is remembered.
    fn nothing_shown(&mut self) {
        self.told = true;
        self.pending = None;
        self.recent.clear();
        self.shown = None;
    }

    /// The text was read at `now` with the badges at `badges`.
    pub(crate) fn text(
        &mut self,
        now: u64,
        reads: Vec<R>,
        complete: bool,
        layout: RevealLayout,
        badges: &[RevealRect],
    ) -> Option<Tracked<R>> {
        self.told = true;
        self.last_text = Some(now);
        if let Some(shown) = self.shown.take() {
            if same_offer(&shown.reads, &reads) {
                return self.same(now, shown, reads, complete, layout, badges);
            }
            // The badges stand on another offer's rows: they go now.
            self.pending = None;
        }
        let read = TextRead {
            reads,
            complete,
            layout,
        };
        let set = if self.confirms(now, &read.reads, complete) {
            Some(read)
        } else {
            self.settles(read)
        };
        Some(match set {
            Some(set) => self.confirmed(set.reads, set.complete, set.layout),
            None => Tracked::Reading,
        })
    }

    /// What the last [`SETTLE_READS`] reads differed in, when the read just
    /// given to [`Tracker::text`] was one of so many in a row without a set.
    pub(crate) fn take_unsettled(&mut self) -> Option<Unsettled> {
        self.unsettled.take()
    }

    /// The offer the badges stand on, read again.
    fn same(
        &mut self,
        now: u64,
        shown: Shown<R>,
        reads: Vec<R>,
        complete: bool,
        layout: RevealLayout,
        badges: &[RevealRect],
    ) -> Option<Tracked<R>> {
        // Text runs under a badge, whose pixels this read ignored: read
        // again without the badges, and placed again.
        let mut texts = layout.options.iter().zip(&shown.layout.options);
        if texts.any(|(o, was)| badges.iter().any(|b| runs_under(b, &o.text, &was.text))) {
            self.pending = None;
            return Some(Tracked::Reading);
        }
        let merged = merged(&shown.reads, &reads);
        // Shown complete by two reads, it stays so while the offer does.
        let complete = shown.complete || complete;
        let layout = shown.layout.keep(layout, &reads);
        if merged != shown.reads || complete != shown.complete {
            if self.confirms(now, &merged, complete) {
                return Some(self.confirmed(merged, complete, layout));
            }
        } else {
            self.pending = None;
        }
        let moved = layout.moved_from(&shown.layout);
        let layout = if moved { layout } else { shown.layout };
        self.shown = Some(Shown {
            reads: shown.reads,
            complete: shown.complete,
            layout: layout.clone(),
        });
        moved.then_some(Tracked::Moved(layout))
    }

    /// Whether this read is the second one alike, long enough after the
    /// first.
    fn confirms(&mut self, now: u64, reads: &[R], complete: bool) -> bool {
        match &self.pending {
            Some(p) if p.reads == reads && p.complete == complete => {
                let twice = now.saturating_sub(p.at) >= ms(CONFIRM_AFTER);
                if twice {
                    self.pending = None;
                }
                twice
            }
            _ => {
                self.pending = Some(Pending {
                    reads: reads.to_vec(),
                    complete,
                    at: now,
                });
                false
            }
        }
    }

    /// Keeps a read that did not confirm a set. The last [`SETTLE_READS`] of
    /// them in a row are one all the same when they have as many rows each
    /// and no row is known as two different things among them: a row that any
    /// of them could not read is unread in it, and it is complete only if
    /// they all were. The oldest goes as a new one comes, so an offer that
    /// changed in between holds this up no longer than its last read does.
    fn settles(&mut self, read: TextRead<R>) -> Option<TextRead<R>> {
        if self.recent.len() == SETTLE_READS {
            self.recent.pop_front();
        }
        self.recent.push_back(read);
        if self.recent.len() < SETTLE_READS {
            return None;
        }
        self.unsettled = Unsettled::of(&self.recent);
        if matches!(self.unsettled, None | Some(Unsettled::Count)) {
            return None;
        }
        let row = |k: usize| {
            let reads = self.recent.iter().map(|r| &r.reads[k]);
            let (unread, known): (Vec<_>, Vec<_>) = reads.partition(|r| r.is_unread());
            if known.windows(2).any(|two| two[0] != two[1]) {
                return None;
            }
            Some(match known.first() {
                Some(read) if unread.is_empty() => (*read).clone(),
                _ => R::UNREAD,
            })
        };
        let rows = self.recent[0].reads.len();
        let reads: Option<Vec<R>> = (0..rows).map(row).collect();
        let layout = self.recent[0].layout.clone();
        Some(TextRead {
            reads: reads?,
            complete: self.recent.iter().all(|r| r.complete),
            layout: (self.recent.iter().skip(1))
                .fold(layout, |before, r| before.keep(r.layout.clone(), &r.reads)),
        })
    }

    fn confirmed(&mut self, reads: Vec<R>, complete: bool, layout: RevealLayout) -> Tracked<R> {
        self.pending = None;
        self.recent.clear();
        // Only sets that miss no option can be compared row by row.
        if complete {
            self.known = Some(match self.known.take() {
                Some(known) if rows_agree(&known, &reads) => merged(&known, &reads),
                Some(known) => {
                    self.earlier_set |= another_offer(&known, &reads);
                    reads.clone()
                }
                None => reads.clone(),
            });
        }
        self.shown = Some(Shown {
            reads: reads.clone(),
            complete,
            layout: layout.clone(),
        });
        Tracked::Set(Box::new(Confirmed {
            reads,
            complete,
            earlier_set: self.earlier_set,
            layout,
        }))
    }
}

fn ms(d: Duration) -> u64 {
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}

/// Whether an option's text at `text` runs under the badge at `badge`, whose
/// pixels its read ignored. What is read of a line that does ends at the
/// badge's edge ([`RevealAsk::badges`]), so a text that only touches a badge
/// or ends within [`MOVED_PX`] of one counts too. Not when it stood there
/// before, at `was`: a badge beside the panel is nearer than that to an
/// option whose text fills the panel, and one in a row never is.
fn runs_under(badge: &RevealRect, text: &RevealRect, was: &RevealRect) -> bool {
    badge.grown(-MOVED_PX).intersects(text)
        || (badge.grown(MOVED_PX + 1).intersects(text) && text.moved_from(was))
}

/// Whether two reads of one row may be the same offer: one of them could not
/// read it, or they name an offer in common.
fn agree<R: RowRead>(a: &R, b: &R) -> bool {
    a.is_unread() || b.is_unread() || a.agrees(b)
}

/// As many rows, and no two of them at odds.
fn rows_agree<R: RowRead>(old: &[R], new: &[R]) -> bool {
    old.len() == new.len() && old.iter().zip(new).all(|(a, b)| agree(a, b))
}

/// Whether `new` may be the offer `old` was: its rows agree, and at least one
/// of the rows known before was read again, so an offer that cannot be read
/// at all does not keep the labels of the one before it.
fn same_offer<R: RowRead>(old: &[R], new: &[R]) -> bool {
    let known = |r: &R| !r.is_unread();
    rows_agree(old, new)
        && (!old.iter().any(known) || old.iter().zip(new).any(|(a, b)| known(a) && known(b)))
}

/// Whether some row, settled in both, names another modifier or value.
fn another_offer<R: RowRead>(old: &[R], new: &[R]) -> bool {
    old.len() == new.len() && old.iter().zip(new).any(|(a, b)| a.is_another(b))
}

/// What two reads of one offer know together: per row, the one that says
/// more.
fn merged<R: RowRead>(old: &[R], new: &[R]) -> Vec<R> {
    let better = |(a, b): (&R, &R)| {
        if a.is_unread() || b.says_more(a) {
            b.clone()
        } else {
            a.clone()
        }
    };
    old.iter().zip(new).map(better).collect()
}

// ---------------------------------------------------------------------------
// The words (`ui-design.md` § "Reveal badges", "Rust-produced copy").

/// The watch line while the options are not yet known.
pub const REVEAL_READING_LINE: &str = "Reading the options: keep the window open.";
/// The watch line with an option under the guide overlay.
pub const REVEAL_COVERED_LINE: &str = "The overlay covers the options: move it in Settings.";
/// The watch line when the engine would not rank the options.
pub const REVEAL_NOT_RANKED_LINE: &str =
    "Compare them yourself: the app could not rank these options, so no best is marked.";
/// What the watch line ends with when no place holds every badge.
pub const REVEAL_NO_ROOM: &str = " No room for the labels.";
/// How the watch line begins when none is a target and the reroll may be
/// unspent.
pub const REVEAL_REROLL: &str = "Reroll if Abyssal Echoes is active, else ";

/// A badge on an option that could not be read.
const UNREAD_BADGE: &str = "Can't read this one";
/// A badge on an option that is not the grabbed item's.
const NO_FIT_BADGE: &str = "Doesn't fit your item";

/// One badge's words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BadgeWords {
    kind: RevealBadgeKind,
    tag: Option<&'static str>,
    tier: String,
    fact: Option<String>,
    /// It is a target, whichever of its tiers it is.
    target: bool,
    /// Its words need the wide box.
    wide: bool,
}

impl BadgeWords {
    fn lines(&self) -> u32 {
        1 + u32::from(self.tag.is_some()) + u32::from(self.fact.is_some())
    }
}

/// Everything said of a ranked set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RevealWords {
    /// One for each option.
    pub(crate) badges: Vec<BadgeWords>,
    /// The watch line's sentence.
    pub(crate) line: String,
    /// It asks the player to look for themselves: no best is marked.
    pub(crate) warning: bool,
    /// Its `diag.log` line, which names no modifier.
    pub(crate) diag: String,
}

/// What is said of a set confirmed while no craft is guided.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TiersOnly {
    /// What was read and whether it misses no option, to tell another set.
    pub(crate) read: (Vec<LooseRead>, bool),
    /// Its `diag.log` lines: the options, then what came of them.
    pub(crate) lines: [String; 2],
    /// `None` when no option has a tier to show.
    pub(crate) labels: Option<TierLabels>,
}

/// The labels of such a set: each option's tier alone, and where they stand.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TierLabels {
    /// One for each option.
    pub(crate) badges: Vec<BadgeWords>,
    pub(crate) layout: RevealLayout,
    pub(crate) complete: bool,
}

/// The tiers of a set read while no craft is guided, by the options' own text
/// and nothing else ([`tiers_without_item`]), in words. An option that may be
/// several tiers names them all. No label is a pick, a target or a warning
/// about an item, and there are none when no option was read or no one item
/// could offer those that were. `under_labels` is [`options_diag`]'s.
pub(crate) fn tiers_only(set: Confirmed<LooseRead>, under_labels: &[usize]) -> TiersOnly {
    let tiers = tiers_without_item(&set.reads);
    let (came, answers) = match &tiers {
        SetTiers::Tiers(answers) => ("tiers only (no craft)", Some(answers)),
        SetTiers::NoneRead => ("no tiers (no option read)", None),
        SetTiers::NoCommonItem => ("no tiers (no one item fits)", None),
    };
    let each = set.reads.iter().enumerate().map(|(k, read)| {
        if read.is_unread() {
            return unread_diag(k, under_labels);
        }
        // Where no one item fits them all, what each is by itself.
        let of_the_set = answers.map(|a| a[k].clone());
        let answers = of_the_set.unwrap_or_else(|| tiers_alone(read));
        let words = answers.iter().map(|a| format!("T{}/{}", a.tier, a.of));
        words.collect::<Vec<_>>().join(" or ")
    });
    let lines = [
        list_diag(each.collect(), set.complete),
        format!("reveal: {came}"),
    ];
    let badges = answers.map(|answers| answers.iter().map(|a| tier_badge(a)).collect());
    TiersOnly {
        lines,
        labels: badges.map(|badges| TierLabels {
            badges,
            layout: set.layout,
            complete: set.complete,
        }),
        read: (set.reads, set.complete),
    }
}

/// The tiers of one option with no regard to the others.
fn tiers_alone(read: &LooseRead) -> Vec<TierOf> {
    match tiers_without_item(std::slice::from_ref(read)) {
        SetTiers::Tiers(mut answers) => answers.pop().unwrap_or_default(),
        SetTiers::NoneRead | SetTiers::NoCommonItem => Vec::new(),
    }
}

/// The badge of an option that may be `answers`, best first; none of them: it
/// could not be read.
fn tier_badge(answers: &[TierOf]) -> BadgeWords {
    if answers.is_empty() {
        return alone_on_a_badge(RevealBadgeKind::Unread, UNREAD_BADGE);
    }
    let (tier, wide) = answer_words(answers);
    BadgeWords {
        kind: RevealBadgeKind::Plain,
        tag: None,
        tier,
        fact: None,
        target: false,
        wide,
    }
}

const ONE_OF_ONE: TierOf = TierOf { tier: 1, of: 1 };

/// `T2 of 8`; `T2 or T3 of 9` for several tiers with one count; `T2 or T3`, or
/// `T3`, for several counts, since none belongs to them all. The one tier of a
/// modifier that has no other is spelled out last, `T3 of 5 or T1 of 1`: a bare
/// `T1` would read as a lucky roll. With it whether they need the wide box, by
/// the rule of a guided craft's span ([`Say::badge`]).
fn answer_words(answers: &[TierOf]) -> (String, bool) {
    let others: Vec<&TierOf> = answers.iter().filter(|a| **a != ONE_OF_ONE).collect();
    let mut numbers: Vec<u32> = others.iter().map(|a| a.tier).collect();
    numbers.sort_unstable();
    numbers.dedup();
    let mut words = Vec::new();
    let mut wide = false;
    if let Some(first) = others.first() {
        let one_count = others.iter().all(|a| a.of == first.of);
        wide = others.len() > 1 && (numbers.iter().any(|n| *n > 9) || (one_count && first.of > 9));
        words.push(if one_count {
            format!("{} of {}", tiers(&numbers), first.of)
        } else {
            tiers(&numbers)
        });
    }
    if others.len() < answers.len() {
        wide |= !others.is_empty();
        words.push("T1 of 1".to_string());
    }
    (words.join(" or "), wide)
}

/// A badge that says one thing of its option in place of a tier.
fn alone_on_a_badge(kind: RevealBadgeKind, words: &str) -> BadgeWords {
    BadgeWords {
        kind,
        tag: None,
        tier: words.to_string(),
        fact: None,
        target: false,
        wide: true,
    }
}

/// The words of `pick`, the engine's answer to the options `reads`. `name`
/// writes a modifier as the target lists do, `amount` a cost in Exalted Orbs
/// as *Show average cost* does (`None` with no prices), `percent` a chance.
pub(crate) fn reveal_words(
    reads: &[OptionRead],
    pick: &RevealPick,
    name: impl Fn(&Offer) -> String,
    amount: impl Fn(f64) -> Option<String>,
    percent: impl Fn(f64) -> String,
) -> RevealWords {
    let say = Say {
        reads,
        pick,
        name: &name,
        amount: &amount,
        percent: &percent,
    };
    let (line, warning) = say.line();
    RevealWords {
        badges: (0..reads.len()).map(|k| say.badge(k)).collect(),
        line,
        warning,
        diag: say.diag(),
    }
}

struct Say<'a> {
    reads: &'a [OptionRead],
    pick: &'a RevealPick,
    name: &'a dyn Fn(&Offer) -> String,
    amount: &'a dyn Fn(f64) -> Option<String>,
    percent: &'a dyn Fn(f64) -> String,
}

impl Say<'_> {
    fn worth(&self, k: usize) -> &[OfferWorth] {
        match self.pick.options.get(k) {
            Some(OptionWorth::Offers { offers }) => offers,
            _ => &[],
        }
    }

    /// The floor option `k` is a target's at, when it is a target at one of
    /// its tiers at least.
    fn target_floor(&self, k: usize) -> Option<u32> {
        self.worth(k).iter().find_map(|o| match o.standing {
            OfferStanding::Target { floor } => Some(floor),
            _ => None,
        })
    }

    /// Option `k` is a target whichever of its tiers it is.
    fn all_target(&self, k: usize) -> bool {
        let worth = self.worth(k);
        !worth.is_empty()
            && worth
                .iter()
                .all(|o| matches!(o.standing, OfferStanding::Target { .. }))
    }

    fn badge(&self, k: usize) -> BadgeWords {
        let offers = self.reads[k].offers();
        match self.pick.options.get(k) {
            Some(OptionWorth::Offers { .. }) if !offers.is_empty() => {}
            Some(OptionWorth::NoFit) => {
                return alone_on_a_badge(RevealBadgeKind::NoFit, NO_FIT_BADGE)
            }
            _ => return alone_on_a_badge(RevealBadgeKind::Unread, UNREAD_BADGE),
        }
        let (kind, tag) = match &self.pick.answer {
            RevealAnswer::Best { option, .. } if *option == k => (
                RevealBadgeKind::Best,
                Some(if self.pick.reroll {
                    "Best if no reroll"
                } else {
                    "Best"
                }),
            ),
            RevealAnswer::Tie { options, .. } if options.contains(&k) => (
                RevealBadgeKind::Tied,
                Some(if self.pick.reroll {
                    "Equal if no reroll"
                } else {
                    "Equal best"
                }),
            ),
            _ => (RevealBadgeKind::Plain, None),
        };
        let target = self.all_target(k);
        let fact = if target {
            Some("target".to_string())
        } else {
            self.floor_fact(k)
        };
        // Two figures more than the narrow box was measured for: a number
        // over 9 in a span, or two modifiers with the same words.
        let long_span = offers.len() > 1
            && (offers.iter().any(|o| o.tier > 9 || o.of > 9) || by_mod(offers).len() > 1);
        BadgeWords {
            kind,
            tag,
            tier: tier_words(offers),
            wide: (self.pick.reroll && tag.is_some()) || (fact.is_some() && !target) || long_span,
            fact,
            target,
        }
    }

    /// `below your T2 floor`, or `target if T2 or better` for a span on both
    /// sides of the floor.
    fn floor_fact(&self, k: usize) -> Option<String> {
        let mut below = None;
        for o in self.worth(k) {
            match o.standing {
                OfferStanding::BelowFloor { floor } => below = Some(floor),
                OfferStanding::Target { .. } => {}
                OfferStanding::Other => return None,
            }
        }
        let floor = below?;
        Some(if self.target_floor(k).is_some() {
            format!("target if T{floor} or better")
        } else {
            format!("below your T{floor} floor")
        })
    }

    fn line(&self) -> (String, bool) {
        let (line, warning) = match &self.pick.answer {
            RevealAnswer::Best { option, by } => (self.best_line(*option, *by), false),
            RevealAnswer::Tie { options, by } => (self.tie_line(options, *by), false),
            RevealAnswer::NoPick(why) => {
                (self.no_pick_line(why), !matches!(why, NoPick::NoDifference))
            }
        };
        if !self.pick.reroll {
            return (line, warning);
        }
        let mut rest = line.chars();
        let first = rest.next().map(|c| c.to_ascii_lowercase());
        (
            format!(
                "{REVEAL_REROLL}{}{}",
                String::from_iter(first),
                rest.as_str()
            ),
            warning,
        )
    }

    fn best_line(&self, k: usize, by: RevealRank) -> String {
        let offers = self.reads[k].offers();
        let name = offers.first().map(self.name).unwrap_or_default();
        let floor = self.target_floor(k);
        let what = match floor {
            None => "not a target".to_string(),
            Some(floor) if !self.all_target(k) => format!("a target if T{floor} or better"),
            Some(_) => "a target".to_string(),
        };
        let compared = |how: &str, number: Option<String>| {
            let number = number.map(|n| format!(" ({n})")).unwrap_or_default();
            if floor.is_some() {
                format!("the target {how}{number}")
            } else {
                format!("not a target but the {how}{number}")
            }
        };
        let why = match by {
            RevealRank::Target => what,
            RevealRank::Cost => {
                let amount = self
                    .range(k, |o| o.cost, |x| (self.amount)(x))
                    .map(|a| format!("{a} per finished item"));
                compared(
                    if floor.is_some() {
                        "with the cheapest finish"
                    } else {
                        "cheapest finish"
                    },
                    amount,
                )
            }
            // A number nothing else was held against is no comparison, and
            // the words claim none.
            RevealRank::Chance => {
                let p = self.range(k, |o| o.chance, |p| Some((self.percent)(p)));
                let unknown = self.unknown_beside(&[k]);
                match p {
                    Some(p) if unknown.is_empty() => compared("likeliest to finish", Some(p)),
                    Some(p) => format!("{what}: {p} to finish; {}", chance_unknown(&unknown)),
                    None => format!(
                        "{what}; its chance is unknown, and this route can't finish from the others"
                    ),
                }
            }
            RevealRank::NextStep | RevealRank::Removal { .. } => {
                format!("{what} but {}{}", self.key(k, by), self.doubt(&[k]))
            }
        };
        format!(
            "Take option {}: {name} ({}), {why}.",
            k + 1,
            tier_words(offers)
        )
    }

    /// What put option `k` first where none is a target and the numbers leave
    /// it equal to others: the two keys of the slots spec's "Reveal pick".
    /// Nothing for the other reasons.
    fn key(&self, k: usize, by: RevealRank) -> String {
        match by {
            RevealRank::NextStep => {
                let p = self.range(
                    k,
                    |o| o.next.as_ref().and_then(|n| n.chance),
                    |p| Some((self.percent)(p)),
                );
                let p = p.map(|p| format!(" ({p})")).unwrap_or_default();
                format!("the next step hits more often{p}")
            }
            RevealRank::Removal { lowest_level: true } => {
                "the easiest to remove later: the lowest level".to_string()
            }
            RevealRank::Removal {
                lowest_level: false,
            } => "the easiest to remove later".to_string(),
            RevealRank::Target | RevealRank::Chance | RevealRank::Cost => String::new(),
        }
    }

    /// What a key's words do not say of the chance to finish: that the route
    /// cannot from `chosen`, or that another option's is unknown where theirs
    /// is known. Nothing when theirs is unknown too.
    fn doubt(&self, chosen: &[usize]) -> String {
        let chances = self.chances(chosen);
        let unknown = self.unknown_beside(chosen);
        if chances.iter().all(|c| c.is_some_and(|c| c <= TOLERANCE)) {
            let which = if chosen.len() == 1 { "it" } else { "them" };
            format!("; this route can't finish from {which}")
        } else if !chances.contains(&None) && !unknown.is_empty() {
            format!("; {}", chance_unknown(&unknown))
        } else {
            String::new()
        }
    }

    fn tie_line(&self, tied: &[usize], by: RevealRank) -> String {
        let lead = format!("Take option {}", numbers(tied, "or"));
        let what = match (tied.iter().any(|&k| self.target_floor(k).is_some()), tied) {
            (false, _) => "none a target",
            (true, [_, _]) => "both targets",
            (true, _) => "all targets",
        };
        if let RevealRank::NextStep | RevealRank::Removal { .. } = by {
            let key = self.key(tied[0], by);
            return format!("{lead}: {what} but {key}{}.", self.doubt(tied));
        }
        let chances: Vec<Option<f64>> = self.chances(tied);
        if chances.contains(&None) {
            // Nothing was known to call them equal by.
            let others = self.group(tied).len() > tied.len();
            return if others {
                format!(
                    "{lead}: {what}; their chance is unknown, and this route can't finish from the others."
                )
            } else {
                format!("{lead}: {what}; this route's chance is unknown.")
            };
        }
        let by_cost = tied
            .iter()
            .all(|&k| self.worth(k).iter().all(|o| o.cost.is_some()));
        let unknown = self.unknown_beside(tied);
        let more = if chances.iter().all(|c| c.is_some_and(|c| c <= TOLERANCE)) {
            ", and this route can't finish from them".to_string()
        } else if !by_cost && !unknown.is_empty() {
            format!("; {}", chance_unknown(&unknown))
        } else {
            String::new()
        };
        format!("{lead}: equally good, {what}{more}.")
    }

    fn no_pick_line(&self, why: &NoPick) -> String {
        match why {
            NoPick::NoFit { options } => format!(
                "Check the item: {} {} not fit the one you grabbed, so no best is marked.",
                option_numbers(options),
                if options.len() == 1 { "does" } else { "do" }
            ),
            NoPick::Unread { options } => format!(
                "Read {} yourself: the app can't, so no best is marked.",
                option_numbers(options)
            ),
            NoPick::Incomplete => {
                "Compare them yourself: the app may not see every option, so no best is marked."
                    .to_string()
            }
            NoPick::TierNotSettled { options } => {
                let could: Vec<String> = options
                    .iter()
                    .map(|&k| {
                        let tiers = could_be(self.reads.get(k).map_or(&[][..], |r| r.offers()));
                        format!("option {} could be {tiers}", k + 1)
                    })
                    .collect();
                format!(
                    "Compare them yourself: {}, so no best is marked.",
                    word_list(&could, "and")
                )
            }
            NoPick::NoDifference => {
                "Take any option: none is a target, and nothing the app compares sets them apart."
                    .to_string()
            }
        }
    }

    /// `reveal: …`, numbers and kinds only.
    fn diag(&self) -> String {
        // The key that decided among options that are no target.
        let key = |by: &RevealRank| match by {
            RevealRank::NextStep => " (better next step)",
            RevealRank::Removal { .. } => " (easier to remove)",
            RevealRank::Target | RevealRank::Chance | RevealRank::Cost => "",
        };
        match &self.pick.answer {
            RevealAnswer::Best { option, by } if self.pick.reroll => {
                format!(
                    "reveal: no target, {} unless rerolled{}",
                    numbered(&[*option]),
                    key(by)
                )
            }
            RevealAnswer::Tie { options, by } if self.pick.reroll => {
                format!(
                    "reveal: no target, {} unless rerolled{}",
                    numbered(options),
                    key(by)
                )
            }
            RevealAnswer::Best { option, by } => format!(
                "reveal: pick {}{}",
                numbered(&[*option]),
                match by {
                    RevealRank::Target => " (target)",
                    RevealRank::Chance => " (more likely)",
                    RevealRank::Cost => " (cheaper)",
                    RevealRank::NextStep | RevealRank::Removal { .. } => key(by),
                }
            ),
            RevealAnswer::Tie { options, by } => {
                format!("reveal: tie {}{}", numbered(options), key(by))
            }
            RevealAnswer::NoPick(why) => format!(
                "reveal: no pick ({})",
                match why {
                    NoPick::Unread { .. } => "option unread",
                    NoPick::NoFit { .. } => "not the grabbed item",
                    NoPick::Incomplete => "may be incomplete",
                    NoPick::TierNotSettled { .. } => "tier not settled",
                    NoPick::NoDifference => "no difference",
                }
            ),
        }
    }

    /// The options `chosen` were compared with, themselves included: the
    /// targets when they are targets, else all.
    fn group(&self, chosen: &[usize]) -> Vec<usize> {
        let targets = chosen.iter().any(|&k| self.target_floor(k).is_some());
        (0..self.reads.len())
            .filter(|&k| !targets || self.target_floor(k).is_some())
            .collect()
    }

    fn chances(&self, options: &[usize]) -> Vec<Option<f64>> {
        options
            .iter()
            .flat_map(|&k| self.worth(k).iter().map(|o| o.chance))
            .collect()
    }

    /// The options beside `chosen` whose chance to finish is unknown.
    fn unknown_beside(&self, chosen: &[usize]) -> Vec<usize> {
        self.group(chosen)
            .into_iter()
            .filter(|k| !chosen.contains(k) && self.chances(&[*k]).contains(&None))
            .collect()
    }

    /// One number of option `k` in words, or from the lowest to the highest
    /// of its tiers'; `None` when one is unknown.
    fn range(
        &self,
        k: usize,
        number: impl Fn(&OfferWorth) -> Option<f64>,
        words: impl Fn(f64) -> Option<String>,
    ) -> Option<String> {
        let all: Vec<f64> = self
            .worth(k)
            .iter()
            .map(number)
            .collect::<Option<Vec<f64>>>()?;
        let low = words(all.iter().copied().min_by(f64::total_cmp)?)?;
        let high = words(all.iter().copied().max_by(f64::total_cmp)?)?;
        Some(if low == high {
            low
        } else {
            format!("{low} to {high}")
        })
    }
}

/// `option 3's chance is unknown`, `options 1 and 3 have an unknown chance`.
fn chance_unknown(options: &[usize]) -> String {
    match options {
        [one] => format!("option {}'s chance is unknown", one + 1),
        _ => format!("options {} have an unknown chance", numbers(options, "and")),
    }
}

/// `1`, `1 or 2`, `1, 2 or 3`: options as the player counts them.
fn numbers(options: &[usize], last: &str) -> String {
    let all: Vec<String> = options.iter().map(|k| (k + 1).to_string()).collect();
    word_list(&all, last)
}

/// `option 2`, `options 1, 3`, as `diag.log` writes them.
fn numbered(options: &[usize]) -> String {
    let all: Vec<String> = options.iter().map(|k| (k + 1).to_string()).collect();
    let word = if options.len() == 1 {
        "option"
    } else {
        "options"
    };
    format!("{word} {}", all.join(", "))
}

/// `option 2`, `options 1 and 3`.
fn option_numbers(options: &[usize]) -> String {
    let word = if options.len() == 1 {
        "option"
    } else {
        "options"
    };
    format!("{word} {}", numbers(options, "and"))
}

/// The offers one text may be, by modifier: how many tiers it has, and the
/// ones that fit, best first.
fn by_mod(offers: &[Offer]) -> Vec<(u32, Vec<u32>)> {
    let mut ids: Vec<&str> = Vec::new();
    let mut out: Vec<(u32, Vec<u32>)> = Vec::new();
    for o in offers {
        match ids.iter().position(|id| *id == o.mod_id) {
            Some(k) => out[k].1.push(o.tier),
            None => {
                ids.push(&o.mod_id);
                out.push((o.of, vec![o.tier]));
            }
        }
    }
    for (_, tiers) in &mut out {
        tiers.sort_unstable();
    }
    out
}

/// `T2`, `T2 or T3`, `T2 to T4`.
fn tiers(tiers: &[u32]) -> String {
    match tiers {
        [] => String::new(),
        [one] => format!("T{one}"),
        [a, b] => format!("T{a} or T{b}"),
        [a, .., b] => format!("T{a} to T{b}"),
    }
}

/// `T2 of 8`, `T2 or T3 of 9`; `T3 of 9 or T1 of 1` for two modifiers with
/// the same words.
fn tier_words(offers: &[Offer]) -> String {
    let each: Vec<String> = by_mod(offers)
        .iter()
        .map(|(of, t)| format!("{} of {of}", tiers(t)))
        .collect();
    each.join(" or ")
}

/// What a span may be, without its count: `T2 or T3`.
fn could_be(offers: &[Offer]) -> String {
    match by_mod(offers).as_slice() {
        [(_, one)] => tiers(one),
        _ => tier_words(offers),
    }
}

/// The `diag.log` line of a look that left `options` unread because the app's
/// own labels lay over them.
pub(crate) fn under_labels_diag(options: &[usize]) -> String {
    format!("reveal: {} {UNDER_LABELS}", numbered(options))
}

const UNDER_LABELS: &str = "under the labels";

/// The `diag.log` line of a confirmed set: `reveal: options T2/8, T2-3/9,
/// unread, no fit (may be incomplete)`. An unread option of `under_labels` is
/// `under the labels` instead.
pub(crate) fn options_diag(set: &Confirmed, under_labels: &[usize]) -> String {
    let each: Vec<String> = set
        .reads
        .iter()
        .enumerate()
        .map(|(k, r)| match r {
            OptionRead::Unread => unread_diag(k, under_labels),
            OptionRead::NoFit => "no fit".to_string(),
            read => {
                let of_one = |(of, t): &(u32, Vec<u32>)| match t.as_slice() {
                    [one] => format!("T{one}/{of}"),
                    [a, .., b] => format!("T{a}-{b}/{of}"),
                    [] => String::new(),
                };
                let mods: Vec<String> = by_mod(read.offers()).iter().map(of_one).collect();
                mods.join(" or ")
            }
        })
        .collect();
    list_diag(each, set.complete)
}

/// An unread option in that line.
fn unread_diag(option: usize, under_labels: &[usize]) -> String {
    let words = if under_labels.contains(&option) {
        UNDER_LABELS
    } else {
        "unread"
    };
    words.to_string()
}

fn list_diag(each: Vec<String>, complete: bool) -> String {
    let end = if complete { "" } else { " (may be incomplete)" };
    let list = if each.is_empty() {
        "none".to_string()
    } else {
        each.join(", ")
    };
    format!("reveal: options {list}{end}")
}

// ---------------------------------------------------------------------------
// Where the badges go.

/// A badge's height at scale 1: this much, and [`BADGE_LINE`] a line.
const BADGE_PAD: i32 = 10;
const BADGE_LINE: i32 = 18;
/// The one width of a set's badges at scale 1, and the one with long words.
const BADGE_WIDTH: i32 = 92;
const BADGE_WIDE: i32 = 136;
/// From a badge in a row to any option's text, and from one beside the panel
/// to the panel, at scale 1.
const TEXT_GAP: i32 = 8;
/// From a badge to its row's edges, and from one badge to the next.
const EDGE_GAP: i32 = 4;
/// The notch of a badge beside the panel, inside the [`TEXT_GAP`].
const NOTCH: i32 = 6;

/// What [`place_badges`] places.
#[derive(Debug, Clone, Copy)]
pub struct BadgeAsk<'a> {
    /// The client's size.
    pub client: (u32, u32),
    pub layout: &'a RevealLayout,
    /// The set misses no option for certain: only such a set is labelled in
    /// its rows.
    pub complete: bool,
    /// The guide overlay's window; `None` while no craft is guided.
    pub overlay: Option<RevealRect>,
    /// How many lines each option's badge has (1 to 3), in the layout's
    /// order.
    pub lines: &'a [u32],
    /// A badge of the set has words for the wide box.
    pub wide: bool,
    /// The display's scale: 100, 125, 150.
    pub scale_percent: u32,
}

/// The badges' places: one kind for the whole set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadgePlaces {
    pub place: RevealPlace,
    /// Each badge's box without its notch, in the options' order.
    pub boxes: Vec<RevealRect>,
    /// The notch's depth, on the edge facing the panel; 0 in a row.
    pub notch: i32,
}

impl BadgePlaces {
    /// Each badge with its notch: every pixel it may draw on.
    pub fn covers(&self) -> Vec<RevealRect> {
        let notched = |b: &RevealRect| match self.place {
            RevealPlace::PanelRight => RevealRect {
                left: b.left - self.notch,
                ..*b
            },
            RevealPlace::PanelLeft => RevealRect {
                right: b.right + self.notch,
                ..*b
            },
            RevealPlace::RowRight | RevealPlace::RowLeft => *b,
        };
        self.boxes.iter().map(notched).collect()
    }

    /// The window: the box around the badges, and no larger.
    pub fn window(&self) -> Option<RevealRect> {
        self.covers().into_iter().reduce(|a, b| a.union(&b))
    }
}

/// Where the badges of a set go (`ui-design.md` § "Reveal badges", "Where
/// the badges sit"), or `None` when no kind of place holds every one of them:
/// beside the panel, on its right, else on its left; else in the options'
/// rows at their right end, else at their left end. So the place does not
/// hang on how long the options' texts are while there is room beside the
/// panel. Each badge's middle is its option's middle and they all start on
/// one line. No badge covers an option's text, the guide overlay, the
/// window's title, close button or Confirm button, or leaves the client.
pub fn place_badges(ask: &BadgeAsk) -> Option<BadgePlaces> {
    let options = &ask.layout.options;
    if options.is_empty() || options.len() != ask.lines.len() {
        return None;
    }
    let px = |at_one: i32| {
        i32::try_from((i64::from(at_one) * i64::from(ask.scale_percent) + 50) / 100)
            .unwrap_or(i32::MAX)
    };
    let width = px(if ask.wide { BADGE_WIDE } else { BADGE_WIDTH });
    let column = |left: i32| -> Vec<RevealRect> {
        options
            .iter()
            .zip(ask.lines)
            .map(|(o, lines)| {
                let height = px(BADGE_PAD + BADGE_LINE * i32::try_from(*lines).unwrap_or(3));
                let middle = (i64::from(o.rect.top) + i64::from(o.rect.bottom)).div_euclid(2);
                let top = i32::try_from(middle).unwrap_or(i32::MAX) - height / 2;
                RevealRect::new(left, top, left.saturating_add(width), top + height)
            })
            .collect()
    };

    if let Some(panel) = &ask.layout.panel {
        for (place, left) in [
            (RevealPlace::PanelRight, panel.rect.right + px(TEXT_GAP)),
            (
                RevealPlace::PanelLeft,
                panel.rect.left - px(TEXT_GAP) - width,
            ),
        ] {
            let places = BadgePlaces {
                place,
                boxes: column(left),
                notch: px(NOTCH),
            };
            if is_clear(&places, ask, 0, px(EDGE_GAP)) {
                return Some(places);
            }
        }
    }

    let rows: Option<Vec<RevealRect>> = options.iter().map(|o| o.row).collect();
    if let (true, Some(rows)) = (ask.complete, rows) {
        let gap = px(EDGE_GAP);
        let right = rows.iter().map(|r| r.right).min()? - gap;
        let left = rows.iter().map(|r| r.left).max()? + gap;
        for (place, left) in [
            (RevealPlace::RowRight, right - width),
            (RevealPlace::RowLeft, left),
        ] {
            let places = BadgePlaces {
                place,
                boxes: column(left),
                notch: 0,
            };
            let in_rows = places
                .boxes
                .iter()
                .zip(&rows)
                .all(|(b, row)| row.grown(-gap).contains(b));
            if in_rows && is_clear(&places, ask, px(TEXT_GAP), gap) {
                return Some(places);
            }
        }
    }
    None
}

/// Whether every badge is in the client, `text_gap` or more from every
/// option's text, off the overlay and what the panel says to keep clear, and
/// `between` or more from every other badge.
fn is_clear(places: &BadgePlaces, ask: &BadgeAsk, text_gap: i32, between: i32) -> bool {
    let client = RevealRect::new(
        0,
        0,
        i32::try_from(ask.client.0).unwrap_or(i32::MAX),
        i32::try_from(ask.client.1).unwrap_or(i32::MAX),
    );
    let keep_clear = ask
        .layout
        .panel
        .as_ref()
        .map_or(&[][..], |p| p.keep_clear.as_slice());
    let covers = places.covers();
    covers.iter().enumerate().all(|(k, b)| {
        client.contains(b)
            && ask
                .layout
                .options
                .iter()
                .all(|o| !b.grown(text_gap).intersects(&o.text))
            && ask.overlay.is_none_or(|o| !b.intersects(&o))
            && !keep_clear.iter().any(|c| b.intersects(c))
            && !covers[..k].iter().any(|a| b.grown(between).intersects(a))
    })
}

/// The badges as placed: what the page draws, and the pixels they take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlacedBadges {
    pub(crate) view: RevealView,
    /// The window, in the client.
    pub(crate) window: RevealRect,
    /// Each badge with its notch, in the client: what the next look ignores.
    pub(crate) covers: Vec<RevealRect>,
}

/// Places the badges with `words` on the options at `layout`; `None`: no
/// room.
pub(crate) fn placed_badges(
    words: &[BadgeWords],
    layout: &RevealLayout,
    complete: bool,
    client: (u32, u32),
    overlay: Option<RevealRect>,
    scale_percent: u32,
) -> Option<PlacedBadges> {
    let lines: Vec<u32> = words.iter().map(BadgeWords::lines).collect();
    let places = place_badges(&BadgeAsk {
        client,
        layout,
        complete,
        overlay,
        lines: &lines,
        wide: words.iter().any(|b| b.wide),
        scale_percent,
    })?;
    let window = places.window()?;
    let size = |x: i32| u32::try_from(x).unwrap_or(0);
    let badges = words
        .iter()
        .zip(&places.boxes)
        .map(|(w, b)| RevealBadgeView {
            kind: w.kind,
            tag: w.tag.map(str::to_string),
            tier: w.tier.clone(),
            fact: w.fact.clone(),
            target: w.target,
            left: size(b.left - window.left),
            top: size(b.top - window.top),
            width: size(b.width()),
            height: size(b.height()),
        })
        .collect();
    Some(PlacedBadges {
        view: RevealView {
            place: places.place,
            scale_percent,
            width: size(window.width()),
            height: size(window.height()),
            notch: size(places.notch),
            badges,
        },
        window,
        covers: places.covers(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ch_engine::NextUse;

    fn offer(id: &str, tier: u32, of: u32, value: f64) -> Offer {
        Offer {
            mod_id: id.to_string(),
            tier,
            of,
            values: vec![value],
        }
    }

    fn one(id: &str, tier: u32, value: f64) -> OptionRead {
        OptionRead::Settled(offer(id, tier, 9, value))
    }

    fn layout(n: usize) -> RevealLayout {
        let options = (0..n as i32).map(|k| {
            let rect = RevealRect::new(100, 100 * k, 500, 100 * k + 80);
            OptionPlace {
                rect,
                text: RevealRect::new(250, 100 * k + 30, 350, 100 * k + 50),
                row: Some(rect),
            }
        });
        RevealLayout {
            options: options.collect(),
            panel: None,
        }
    }

    /// Reads `reads` at `now`, complete, at the same places, no badge shown.
    fn read(t: &mut Tracker, now: u64, reads: &[OptionRead]) -> Option<Tracked> {
        t.text(now, reads.to_vec(), true, layout(reads.len()), &[])
    }

    /// Reads it twice, [`CONFIRM_AFTER`] apart, and returns the set.
    fn confirm(t: &mut Tracker, now: u64, reads: &[OptionRead]) -> Confirmed {
        assert_eq!(read(t, now, reads), Some(Tracked::Reading));
        match read(t, now + 400, reads) {
            Some(Tracked::Set(set)) => *set,
            other => panic!("not confirmed: {other:?}"),
        }
    }

    #[test]
    fn a_set_counts_when_read_twice_alike_and_apart() {
        let mut t = Tracker::default();
        let set = [one("a", 2, 30.0), one("b", 1, 5.0)];
        assert_eq!(read(&mut t, 0, &set), Some(Tracked::Reading));
        assert_eq!(read(&mut t, 399, &set), Some(Tracked::Reading), "too soon");
        // A read that differs starts the count again.
        let other = [one("a", 2, 30.0), one("b", 1, 6.0)];
        assert_eq!(read(&mut t, 400, &other), Some(Tracked::Reading));
        assert_eq!(read(&mut t, 500, &set), Some(Tracked::Reading));
        let Some(Tracked::Set(got)) = read(&mut t, 900, &set) else {
            panic!("not confirmed");
        };
        assert_eq!((got.reads.as_slice(), got.earlier_set), (&set[..], false));
        // From here the text is wanted once a second.
        assert!(!t.wants_text(1899));
        assert!(t.wants_text(1900));
    }

    #[test]
    fn a_row_that_turned_unread_is_the_same_offer() {
        let mut t = Tracker::default();
        let set = [one("a", 2, 30.0), one("b", 1, 5.0)];
        confirm(&mut t, 0, &set);
        let dimmed = [one("a", 2, 30.0), OptionRead::Unread];
        assert_eq!(read(&mut t, 2000, &dimmed), None);
        assert_eq!(read(&mut t, 3000, &dimmed), None, "however often");
        assert_eq!(read(&mut t, 4000, &set), None);
        // None of the rows read again vouches for nothing: another offer may
        // stand there.
        let none = [OptionRead::Unread, OptionRead::Unread];
        assert_eq!(read(&mut t, 5000, &none), Some(Tracked::Reading));
        // Read twice, it is a set of its own, of options that cannot be read;
        // the offer known before is remembered through it.
        let Some(Tracked::Set(got)) = read(&mut t, 5400, &none) else {
            panic!("not confirmed");
        };
        assert_eq!((got.reads.as_slice(), got.earlier_set), (&none[..], false));
        let other = [one("c", 4, 12.0), one("b", 1, 5.0)];
        let after = |set: &[OptionRead]| {
            let mut t = Tracker {
                known: t.known.clone(),
                ..Tracker::default()
            };
            confirm(&mut t, 6000, set).earlier_set
        };
        assert!(!after(&set), "the same offer back is no second set");
        assert!(after(&other));
    }

    #[test]
    fn a_row_read_later_joins_the_set_once_read_twice() {
        let mut t = Tracker::default();
        let kept = one("c", 4, 12.0);
        let first = [one("a", 2, 30.0), OptionRead::Unread, kept.clone()];
        confirm(&mut t, 0, &first);
        // The third row vouches for the offer while the first turned unread.
        let more = [OptionRead::Unread, one("b", 1, 5.0), kept.clone()];
        assert_eq!(read(&mut t, 2000, &more), None);
        let Some(Tracked::Set(got)) = read(&mut t, 3000, &more) else {
            panic!("not confirmed");
        };
        assert_eq!(got.reads, [one("a", 2, 30.0), one("b", 1, 5.0), kept]);
        assert!(!got.earlier_set);
        // A span narrowed by a clearer read is the same offer too.
        let span = OptionRead::Span(vec![offer("a", 2, 9, 30.0), offer("a", 3, 9, 30.0)]);
        assert!(same_offer(&[span.clone()], &[one("a", 2, 30.0)]));
        assert_eq!(
            merged(&[span.clone()], &[one("a", 2, 30.0)]),
            [one("a", 2, 30.0)]
        );
        assert_eq!(merged(&[one("a", 2, 30.0)], &[span]), [one("a", 2, 30.0)]);
    }

    #[test]
    fn a_second_set_is_another_complete_one_while_the_window_stayed_open() {
        let a = [one("a", 2, 30.0), one("b", 1, 5.0)];
        let b = [one("c", 4, 12.0), one("b", 1, 5.0)];
        let mut t = Tracker::default();
        assert!(!confirm(&mut t, 0, &a).earlier_set);
        assert!(confirm(&mut t, 2000, &b).earlier_set, "a row differs");
        // An option under the overlay is not a closed window, nor are options
        // without text.
        assert_eq!(t.covered(), Tracked::Covered);
        assert!(confirm(&mut t, 4000, &b).earlier_set);
        assert!(!t.wants_text(4500));
        assert_eq!(t.blank(), Tracked::Blank);
        assert!(t.wants_text(4500), "on every look");
        assert!(confirm(&mut t, 5000, &b).earlier_set);
        // Closed and opened again: what it offers now may be a new reveal's.
        assert_eq!(t.gone(), Some(Tracked::Gone));
        assert_eq!(t.gone(), None, "said once");
        assert!(!confirm(&mut t, 6000, &a).earlier_set);
        // A window seen without text only is one that can be gone.
        let mut t: Tracker = Tracker::default();
        t.blank();
        assert_eq!(t.gone(), Some(Tracked::Gone));

        // Another value of the same modifier is another offer.
        let mut t = Tracker::default();
        confirm(&mut t, 0, &a);
        assert!(confirm(&mut t, 2000, &[one("a", 2, 31.0), one("b", 1, 5.0)]).earlier_set);

        // A set that may miss an option may have its rows shifted: it shows
        // no second set.
        let mut t = Tracker::default();
        let part = |t: &mut Tracker, now, reads: &[OptionRead]| {
            t.text(now, reads.to_vec(), false, layout(reads.len()), &[])
        };
        part(&mut t, 0, &a);
        part(&mut t, 400, &a);
        part(&mut t, 2000, &b);
        let Some(Tracked::Set(got)) = part(&mut t, 2400, &b) else {
            panic!("not confirmed");
        };
        assert!(!got.earlier_set && !got.complete);
    }

    #[test]
    fn a_moved_window_is_placed_again_and_text_under_a_badge_is_read_again() {
        let mut t = Tracker::default();
        let set = [one("a", 2, 30.0), one("b", 1, 5.0)];
        confirm(&mut t, 0, &set);
        let mut moved = layout(2);
        moved.options[0].text.right += 3;
        assert_eq!(t.text(2000, set.to_vec(), true, moved.clone(), &[]), None);
        moved.options[0].text.right += 1;
        assert_eq!(
            t.text(3000, set.to_vec(), true, moved.clone(), &[]),
            Some(Tracked::Moved(moved.clone()))
        );
        // Bounds a read could not measure stay as they were.
        let mut unmeasured = moved.clone();
        unmeasured.options[0].row = None;
        assert_eq!(t.text(4000, set.to_vec(), true, unmeasured, &[]), None);

        let badge = RevealRect::new(345, 25, 437, 53);
        assert_eq!(
            t.text(5000, set.to_vec(), true, moved.clone(), &[badge]),
            Some(Tracked::Reading)
        );
        assert!(t.wants_text(5001));
        assert!(!confirm(&mut t, 5500, &set).earlier_set);
    }

    /// [`SETTLE_READS`] reads half a second apart, of `sets` in turn, each with
    /// whether it was complete, and what each changed.
    fn six(t: &mut Tracker, sets: &[(&[OptionRead], bool)]) -> Vec<Option<Tracked>> {
        let sets = sets.iter().cycle().take(SETTLE_READS).enumerate();
        sets.map(|(n, (reads, complete))| {
            let at = 500 * n as u64;
            t.text(at, reads.to_vec(), *complete, layout(reads.len()), &[])
        })
        .collect()
    }

    #[test]
    fn six_reads_settle_what_two_cannot() {
        let (a, b) = (one("a", 2, 30.0), one("b", 1, 5.0));
        let known: &[OptionRead] = &[a.clone(), b.clone()];
        let dim: &[OptionRead] = &[a.clone(), OptionRead::Unread];
        let dark: &[OptionRead] = &[OptionRead::Unread, b.clone()];
        let part: &[OptionRead] = &[a.clone()];
        let no_fit: &[OptionRead] = &[a.clone(), OptionRead::NoFit];
        let nothing = [OptionRead::Unread, OptionRead::Unread];
        // What the reads were, the log's line, and the set they come to.
        type Case<'a> = (
            &'a [(&'a [OptionRead], bool)],
            &'a str,
            Option<(&'a [OptionRead], bool)>,
        );
        let cases: &[Case] = &[
            (
                &[(known, true), (dim, true)],
                "reveal: not settled (option 2)",
                Some((dim, true)),
            ),
            (
                &[(dark, true), (dim, true)],
                "reveal: not settled (options 1, 2)",
                Some((&nothing, true)),
            ),
            (
                &[(known, true), (dim, false)],
                "reveal: not settled (option 2)",
                Some((dim, false)),
            ),
            // The rows are read alike, and whether they are all is not.
            (
                &[(known, true), (known, false)],
                "reveal: not settled (may be incomplete)",
                Some((known, false)),
            ),
            (
                &[(known, true), (no_fit, true)],
                "reveal: not settled (option 2)",
                None,
            ),
            (
                &[(known, true), (part, true)],
                "reveal: not settled (option count)",
                None,
            ),
        ];
        for (sets, line, settled) in cases {
            let mut t = Tracker::default();
            let mut said = six(&mut t, sets);
            let last = said.pop().unwrap();
            assert!(said.iter().all(|s| *s == Some(Tracked::Reading)), "{line}");
            assert_eq!(t.take_unsettled().unwrap().diag_line(), *line);
            match (last, settled) {
                (Some(Tracked::Set(got)), Some((reads, complete))) => {
                    assert_eq!((got.reads.as_slice(), got.complete), (*reads, *complete));
                    assert!(!got.earlier_set);
                }
                (Some(Tracked::Reading), None) => {}
                (last, _) => panic!("{line}: {last:?}"),
            }
        }

        // Alike, and only too close together: nothing to say.
        let mut t = Tracker::default();
        for _ in 0..SETTLE_READS + 2 {
            assert_eq!(read(&mut t, 0, known), Some(Tracked::Reading));
            assert_eq!(t.take_unsettled(), None);
        }
    }

    #[test]
    fn the_six_reads_slide_past_a_reroll() {
        let (kept, old, new) = (one("k", 1, 5.0), one("a", 2, 30.0), one("c", 4, 12.0));
        let mut t = Tracker::default();
        // One read of the offer before the reroll, then the new one with a
        // row that flickers.
        let mut reads = vec![vec![old, kept.clone()]];
        for _ in 0..3 {
            reads.push(vec![new.clone(), OptionRead::Unread]);
            reads.push(vec![new.clone(), kept.clone()]);
        }
        let last = reads.pop().unwrap();
        for (n, set) in reads.iter().enumerate() {
            assert_eq!(read(&mut t, 500 * n as u64, set), Some(Tracked::Reading));
        }
        // The old offer is one of the six until the next read.
        assert_eq!(t.take_unsettled(), Some(Unsettled::Options(vec![0, 1])));
        let Some(Tracked::Set(got)) = read(&mut t, 3000, &last) else {
            panic!("not settled");
        };
        assert_eq!(got.reads, [new, OptionRead::Unread]);

        // An option under the overlay, options without text or a closed window
        // ends the row.
        for end in [
            |t: &mut Tracker| drop(t.covered()),
            |t: &mut Tracker| drop(t.blank()),
            |t: &mut Tracker| drop(t.gone()),
        ] {
            let mut t = Tracker::default();
            for (n, set) in reads[1..].iter().enumerate() {
                read(&mut t, 500 * n as u64, set);
            }
            end(&mut t);
            assert_eq!(read(&mut t, 2500, &last), Some(Tracked::Reading));
            assert_eq!(t.take_unsettled(), None);
        }
    }

    /// A row read worse for a while still has all its text on the screen: the
    /// badges stay clear of all of it.
    #[test]
    fn a_row_that_turned_unread_keeps_the_place_of_its_text() {
        let known = [one("a", 2, 30.0), one("b", 1, 5.0)];
        let dim = [one("a", 2, 30.0), OptionRead::Unread];
        let mut narrow = layout(2);
        narrow.options[1].text = RevealRect::new(280, 130, 300, 150);
        let mut t = Tracker::default();
        confirm(&mut t, 0, &known);
        let less = t.text(2000, dim.to_vec(), true, narrow.clone(), &[]);
        assert_eq!(less, None);
        // The control: the same narrower text, known to be all of it.
        let all = t.text(3000, known.to_vec(), true, narrow.clone(), &[]);
        assert_eq!(all, Some(Tracked::Moved(narrow.clone())));

        // So does one settled as unread, whichever read comes last.
        let mut t = Tracker::default();
        for n in 0..SETTLE_READS as u64 {
            let (reads, at) = match n % 2 {
                0 => (&known, layout(2)),
                _ => (&dim, narrow.clone()),
            };
            match t.text(500 * n, reads.to_vec(), true, at, &[]) {
                Some(Tracked::Set(got)) => assert_eq!((n, got.layout), (5, layout(2))),
                other => assert_eq!((n < 5, other), (true, Some(Tracked::Reading))),
            }
        }

        // In a window that moved, what stood elsewhere says nothing.
        let mut moved = narrow.clone();
        for o in &mut moved.options {
            for r in [&mut o.rect, &mut o.text] {
                (r.left, r.right) = (r.left + 900, r.right + 900);
            }
            o.row = None;
        }
        assert_eq!(layout(2).keep(moved.clone(), &dim), moved);
    }

    #[test]
    fn a_badge_beside_untouched_text_is_not_over_it() {
        let set = [one("a", 2, 30.0), one("b", 1, 5.0)];
        // The set's text ends at 350, and the badge begins `gap` from it.
        let after = |gap: i32, moved_by: i32| {
            let mut t = Tracker::default();
            confirm(&mut t, 0, &set);
            let badge = RevealRect::new(350 + gap, 25, 442 + gap, 53);
            let mut now = layout(2);
            now.options[0].text.right += moved_by;
            t.text(2000, set.to_vec(), true, now, &[badge])
        };
        // 8 px away as in a row, or nearer beside the panel: a text that stands
        // where it stood is not under it, a wobbling edge included.
        for gap in [8, 2, 1, 0] {
            for wobble in -MOVED_PX..=MOVED_PX {
                assert_eq!(after(gap, wobble), None, "{gap} {wobble}");
            }
        }
        // One that grew to within 3 px of the badge, up to it or into it is.
        for grown in [5, 8, 9, 20] {
            assert_eq!(after(8, grown), Some(Tracked::Reading), "{grown}");
        }
        assert!(matches!(after(8, 4), Some(Tracked::Moved(_))), "4 px off");
        // On its other side the same.
        let left = RevealRect::new(150, 25, 242, 53);
        let was = RevealRect::new(250, 30, 350, 50);
        let grown = |by: i32| RevealRect::new(250 - by, 30, 350, 50);
        assert!(!runs_under(&left, &grown(0), &was) && !runs_under(&left, &grown(4), &was));
        assert!(runs_under(&left, &grown(5), &was) && runs_under(&left, &grown(8), &was));
        // The badge of another row is level with none of it.
        let below = RevealRect::new(358, 125, 450, 153);
        assert!(!runs_under(
            &below,
            &RevealRect::new(200, 30, 400, 50),
            &was
        ));
    }

    #[test]
    fn tiers_in_words() {
        let t = |tiers: &[u32]| {
            let all: Vec<Offer> = tiers.iter().map(|t| offer("a", *t, 9, 1.0)).collect();
            (tier_words(&all), could_be(&all))
        };
        assert_eq!(t(&[2]).0, "T2 of 9");
        assert_eq!(t(&[2, 3]), ("T2 or T3 of 9".into(), "T2 or T3".into()));
        assert_eq!(t(&[2, 3, 4]), ("T2 to T4 of 9".into(), "T2 to T4".into()));
        let two = [offer("a", 3, 9, 1.0), offer("b", 1, 1, 1.0)];
        assert_eq!(tier_words(&two), "T3 of 9 or T1 of 1");
        assert_eq!(could_be(&two), "T3 of 9 or T1 of 1");
        let set = Confirmed {
            reads: vec![
                one("a", 2, 1.0),
                OptionRead::Span(vec![offer("a", 2, 9, 1.0), offer("a", 3, 9, 1.0)]),
                OptionRead::Span(two.to_vec()),
                OptionRead::Unread,
                OptionRead::NoFit,
            ],
            complete: false,
            earlier_set: false,
            layout: layout(5),
        };
        assert_eq!(
            options_diag(&set, &[]),
            "reveal: options T2/9, T2-3/9, T3/9 or T1/1, unread, no fit (may be incomplete)"
        );
        // Only an unread option is ever said to lie under the labels.
        assert_eq!(
            options_diag(&set, &[0, 3]),
            "reveal: options T2/9, T2-3/9, T3/9 or T1/1, under the labels, no fit (may be incomplete)"
        );
        assert_eq!(under_labels_diag(&[3]), "reveal: option 4 under the labels");
    }

    // -- the words of an answer ---------------------------------------------

    const TARGET: OfferStanding = OfferStanding::Target { floor: 2 };
    const BELOW: OfferStanding = OfferStanding::BelowFloor { floor: 2 };
    const OTHER: OfferStanding = OfferStanding::Other;

    /// One option's offers, each its standing, chance and cost.
    type Worth<'a> = &'a [(OfferStanding, Option<f64>, Option<f64>)];

    /// The words of an answer over options `mod 1`, `mod 2`, …, each with
    /// one tier from T2 on for each of its offers.
    fn words(options: &[Worth], answer: RevealAnswer, reroll: bool) -> RevealWords {
        let reads: Vec<OptionRead> = options
            .iter()
            .enumerate()
            .map(|(k, worth)| {
                let id = format!("mod {}", k + 1);
                let offers: Vec<Offer> = (0..worth.len() as u32)
                    .map(|t| offer(&id, 2 + t, 9, 1.0))
                    .collect();
                match offers.as_slice() {
                    [one] => OptionRead::Settled(one.clone()),
                    _ => OptionRead::Span(offers),
                }
            })
            .collect();
        let worth = |w: &Worth| OptionWorth::Offers {
            offers: w
                .iter()
                .map(|&(standing, chance, cost)| OfferWorth {
                    standing,
                    chance,
                    cost,
                    next: Some(NextUse {
                        step: "slam".to_string(),
                        uses: "perfect-exalted-orb".to_string(),
                        omens: Vec::new(),
                        chance: Some(0.35),
                    }),
                    whittle: None,
                })
                .collect(),
        };
        let pick = RevealPick {
            options: options.iter().map(worth).collect(),
            answer,
            reroll,
        };
        reveal_words(
            &reads,
            &pick,
            |o| o.mod_id.clone(),
            |x| Some(format!("{x} Exalted")),
            |p| format!("~{:.0}%", p * 100.0),
        )
    }

    fn best(option: usize, by: RevealRank) -> RevealAnswer {
        RevealAnswer::Best { option, by }
    }

    fn tie(options: &[usize], by: RevealRank) -> RevealAnswer {
        RevealAnswer::Tie {
            options: options.to_vec(),
            by,
        }
    }

    #[test]
    fn a_pick_says_what_put_it_first() {
        let target: Worth = &[(TARGET, Some(0.62), Some(4.0))];
        let worse: Worth = &[(TARGET, Some(0.4), Some(9.0))];
        let other: Worth = &[(OTHER, Some(0.62), Some(4.0))];
        let line = |options: &[Worth], by| words(options, best(0, by), false).line;
        assert_eq!(
            line(&[target, other], RevealRank::Target),
            "Take option 1: mod 1 (T2 of 9), a target."
        );
        assert_eq!(
            line(&[target, worse], RevealRank::Cost),
            "Take option 1: mod 1 (T2 of 9), the target with the cheapest finish (4 Exalted per finished item)."
        );
        assert_eq!(
            line(&[target, worse], RevealRank::Chance),
            "Take option 1: mod 1 (T2 of 9), the target likeliest to finish (~62%)."
        );
        assert_eq!(
            line(&[other, other], RevealRank::Cost),
            "Take option 1: mod 1 (T2 of 9), not a target but the cheapest finish (4 Exalted per finished item)."
        );
        let rerolled = words(&[other, other], best(0, RevealRank::Chance), true);
        assert_eq!(
            rerolled.line,
            "Reroll if Abyssal Echoes is active, else take option 1: mod 1 (T2 of 9), not a target but the likeliest to finish (~62%)."
        );
        assert!(!rerolled.warning);
        assert_eq!(rerolled.diag, "reveal: no target, option 1 unless rerolled");
        assert_eq!(rerolled.badges[0].tag, Some("Best if no reroll"));
        assert!(rerolled.badges[0].wide && !rerolled.badges[1].wide);
    }

    /// A pick that no known number was held against claims no comparison.
    #[test]
    fn an_unknown_chance_is_never_a_comparison() {
        let known: Worth = &[(OTHER, Some(0.62), None)];
        let unknown: Worth = &[(OTHER, None, None)];
        let dead: Worth = &[(OTHER, Some(0.0), None)];
        let by_chance = |options: &[Worth]| words(options, best(0, RevealRank::Chance), false).line;
        assert_eq!(
            by_chance(&[known, unknown, dead]),
            "Take option 1: mod 1 (T2 of 9), not a target: ~62% to finish; option 2's chance is unknown."
        );
        assert_eq!(
            by_chance(&[known, unknown, unknown]),
            "Take option 1: mod 1 (T2 of 9), not a target: ~62% to finish; options 2 and 3 have an unknown chance."
        );
        assert_eq!(
            by_chance(&[unknown, dead]),
            "Take option 1: mod 1 (T2 of 9), not a target; its chance is unknown, and this route can't finish from the others."
        );
        // Beside a target that is no matter: only targets were compared.
        let target: Worth = &[(TARGET, Some(0.5), None)];
        let less: Worth = &[(TARGET, Some(0.4), None)];
        assert_eq!(
            by_chance(&[target, less, unknown]),
            "Take option 1: mod 1 (T2 of 9), the target likeliest to finish (~50%)."
        );

        let tied = |options: &[Worth], which: &[usize]| {
            words(options, tie(which, RevealRank::Chance), false).line
        };
        let wanted: Worth = &[(TARGET, None, None)];
        assert_eq!(
            tied(&[wanted, wanted], &[0, 1]),
            "Take option 1 or 2: both targets; this route's chance is unknown."
        );
        assert_eq!(
            tied(&[unknown, unknown, dead], &[0, 1]),
            "Take option 1 or 2: none a target; their chance is unknown, and this route can't finish from the others."
        );
        assert_eq!(
            tied(&[known, known, unknown], &[0, 1]),
            "Take option 1 or 2: equally good, none a target; option 3's chance is unknown."
        );
        assert_eq!(
            tied(&[dead, dead, dead], &[0, 1, 2]),
            "Take option 1, 2 or 3: equally good, none a target, and this route can't finish from them."
        );
    }

    #[test]
    fn a_tie_names_every_equal_option() {
        let target: Worth = &[(TARGET, Some(0.62), Some(4.0))];
        let other: Worth = &[(OTHER, Some(0.62), Some(4.0))];
        let two = words(
            &[target, other, target],
            tie(&[0, 2], RevealRank::Chance),
            false,
        );
        assert_eq!(two.line, "Take option 1 or 3: equally good, both targets.");
        assert_eq!(two.diag, "reveal: tie options 1, 3");
        let tags: Vec<_> = two.badges.iter().map(|b| b.tag).collect();
        assert_eq!(tags, [Some("Equal best"), None, Some("Equal best")]);
        let all = words(&[target; 3], tie(&[0, 1, 2], RevealRank::Chance), false);
        assert_eq!(
            all.line,
            "Take option 1, 2 or 3: equally good, all targets."
        );
        let none = words(&[other; 2], tie(&[0, 1], RevealRank::Chance), true);
        assert_eq!(
            none.line,
            "Reroll if Abyssal Echoes is active, else take option 1 or 2: equally good, none a target."
        );
        assert_eq!(none.diag, "reveal: no target, options 1, 2 unless rerolled");
        assert_eq!(none.badges[0].tag, Some("Equal if no reroll"));
    }

    #[test]
    fn a_span_says_which_of_its_tiers_count() {
        let across: Worth = &[(TARGET, Some(0.9), None), (BELOW, Some(0.5), None)];
        let below: Worth = &[(BELOW, Some(0.5), None)];
        let said = words(&[across, below], best(0, RevealRank::Target), false);
        assert_eq!(
            said.line,
            "Take option 1: mod 1 (T2 or T3 of 9), a target if T2 or better."
        );
        let facts: Vec<_> = said.badges.iter().map(|b| b.fact.as_deref()).collect();
        assert_eq!(
            facts,
            [Some("target if T2 or better"), Some("below your T2 floor")]
        );
        assert!(said.badges.iter().all(|b| b.wide && !b.target));
        let undecided = RevealAnswer::NoPick(NoPick::TierNotSettled { options: vec![0] });
        let said = words(&[across, below], undecided, false);
        assert_eq!(
            said.line,
            "Compare them yourself: option 1 could be T2 or T3, so no best is marked."
        );
        assert!(said.warning);
        // Both tiers the pick, at different numbers.
        let both: Worth = &[(OTHER, Some(0.6), None), (OTHER, Some(0.5), None)];
        let less: Worth = &[(OTHER, Some(0.4), None)];
        assert_eq!(
            words(&[both, less], best(0, RevealRank::Chance), false).line,
            "Take option 1: mod 1 (T2 or T3 of 9), not a target but the likeliest to finish (~50% to ~60%)."
        );
    }

    #[test]
    fn no_pick_says_why_and_what_to_do() {
        let other: Worth = &[(OTHER, Some(0.62), None)];
        let said = |why| words(&[other; 3], RevealAnswer::NoPick(why), false);
        let unread = |options: &[usize]| {
            said(NoPick::Unread {
                options: options.to_vec(),
            })
        };
        assert_eq!(
            unread(&[1]).line,
            "Read option 2 yourself: the app can't, so no best is marked."
        );
        assert_eq!(
            unread(&[0, 2]).line,
            "Read options 1 and 3 yourself: the app can't, so no best is marked."
        );
        let no_fit = |options: &[usize]| {
            said(NoPick::NoFit {
                options: options.to_vec(),
            })
        };
        assert_eq!(
            no_fit(&[1]).line,
            "Check the item: option 2 does not fit the one you grabbed, so no best is marked."
        );
        assert_eq!(
            no_fit(&[0, 1]).line,
            "Check the item: options 1 and 2 do not fit the one you grabbed, so no best is marked."
        );
        let part = said(NoPick::Incomplete);
        assert_eq!(
            part.line,
            "Compare them yourself: the app may not see every option, so no best is marked."
        );
        assert!(part.warning && part.badges.iter().all(|b| b.tag.is_none()));
    }

    const EASIEST: RevealRank = RevealRank::Removal { lowest_level: true };
    const EASIEST_LEFT: RevealRank = RevealRank::Removal {
        lowest_level: false,
    };

    /// With no target the line names the key that decided, the reroll lead and
    /// the tags as for every other pick, and the log names it too.
    #[test]
    fn a_pick_without_a_target_says_why() {
        let other: Worth = &[(OTHER, None, None)];
        let said = |by, reroll| words(&[other; 3], best(2, by), reroll);
        let step = said(RevealRank::NextStep, false);
        assert_eq!(
            step.line,
            "Take option 3: mod 3 (T2 of 9), not a target but the next step hits more often (~35%)."
        );
        assert_eq!(step.diag, "reveal: pick option 3 (better next step)");
        let level = said(EASIEST, false);
        assert_eq!(
            level.line,
            "Take option 3: mod 3 (T2 of 9), not a target but the easiest to remove later: the lowest level."
        );
        assert_eq!(level.diag, "reveal: pick option 3 (easier to remove)");
        assert!(!step.warning && !level.warning);
        let tags: Vec<_> = level.badges.iter().map(|b| b.tag).collect();
        assert_eq!(tags, [None, None, Some("Best")]);

        let first = said(EASIEST, true);
        assert_eq!(
            first.line,
            "Reroll if Abyssal Echoes is active, else take option 3: mod 3 (T2 of 9), not a target but the easiest to remove later: the lowest level."
        );
        assert_eq!(
            first.diag,
            "reveal: no target, option 3 unless rerolled (easier to remove)"
        );
        assert_eq!(first.badges[2].tag, Some("Best if no reroll"));
        let first = said(RevealRank::NextStep, true);
        assert_eq!(
            first.diag,
            "reveal: no target, option 3 unless rerolled (better next step)"
        );

        // Two that the key leaves equal, a third behind them.
        let two = words(&[other; 3], tie(&[0, 2], RevealRank::NextStep), false);
        assert_eq!(
            two.line,
            "Take option 1 or 3: none a target but the next step hits more often (~35%)."
        );
        assert_eq!(two.diag, "reveal: tie options 1, 3 (better next step)");
        assert_eq!(two.badges[0].tag, Some("Equal best"));
        let two = words(&[other; 3], tie(&[0, 2], EASIEST), true);
        assert_eq!(
            two.line,
            "Reroll if Abyssal Echoes is active, else take option 1 or 3: none a target but the easiest to remove later: the lowest level."
        );
        assert_eq!(
            two.diag,
            "reveal: no target, options 1, 3 unless rerolled (easier to remove)"
        );
    }

    /// A label without a craft: every tier the option may be, as few words as
    /// say them, and the wide box for the ones the narrow has no room for.
    #[test]
    fn a_label_without_a_craft_names_every_tier() {
        for (answers, words, wide) in [
            (&[(2, 8)][..], "T2 of 8", false),
            (&[(1, 1)], "T1 of 1", false),
            (&[(10, 13)], "T10 of 13", false),
            // One count belongs to all of them.
            (&[(2, 9), (3, 9)], "T2 or T3 of 9", false),
            (&[(2, 9), (3, 9), (4, 9)], "T2 to T4 of 9", false),
            (&[(2, 11), (3, 11)], "T2 or T3 of 11", true),
            // Several do not.
            (&[(2, 8), (3, 9)], "T2 or T3", false),
            (&[(2, 10), (3, 10), (3, 11)], "T2 or T3", false),
            (&[(2, 7), (3, 8), (5, 10)], "T2 to T5", false),
            (&[(9, 11), (10, 12)], "T9 or T10", true),
            (&[(3, 5), (3, 9)], "T3", false),
            // The one tier of its modifier, wherever it stands in the order.
            (&[(1, 1), (3, 5)], "T3 of 5 or T1 of 1", true),
            (&[(1, 1), (1, 8), (2, 9)], "T1 or T2 or T1 of 1", true),
        ] {
            let answers: Vec<TierOf> =
                (answers.iter().map(|&(tier, of)| TierOf { tier, of })).collect();
            let badge = tier_badge(&answers);
            assert_eq!((badge.tier.as_str(), badge.wide), (words, wide));
            assert_eq!(badge.kind, RevealBadgeKind::Plain);
            assert_eq!(
                (&badge.tag, &badge.fact, badge.target),
                (&None, &None, false)
            );
        }
        let unread = tier_badge(&[]);
        assert_eq!(unread.kind, RevealBadgeKind::Unread);
        assert_eq!((unread.tier.as_str(), unread.wide), (UNREAD_BADGE, true));
    }

    /// The reads without a craft follow the craft's rules, each row by its own
    /// text: the same roll of the same modifier is the same offer, and another
    /// roll another.
    #[test]
    fn loose_reads_are_followed_as_a_crafts_are() {
        use ch_watch::{read_without_item, OptionBox};
        let loose = |line: &str| read_without_item(&OptionBox::from_text(&[line]));
        let (armour, higher) = (loose("+240 to Armour"), loose("+290 to Armour"));
        let unread = loose("l2lo qv");
        assert!(unread.is_unread() && !armour.is_unread());
        assert!(armour.agrees(&loose("+240 to Armour")) && !armour.agrees(&higher));
        assert!(!armour.agrees(&unread) && !unread.agrees(&unread));
        assert!(armour.is_another(&higher) && !armour.is_another(&unread));

        let mut t: Tracker<LooseRead> = Tracker::default();
        let mut read = |now: u64, reads: &[&LooseRead]| {
            let reads: Vec<LooseRead> = reads.iter().map(|r| (*r).clone()).collect();
            let places = layout(reads.len());
            t.text(now, reads, true, places, &[])
        };
        let set = |tracked: Option<Tracked<LooseRead>>| match tracked {
            Some(Tracked::Set(set)) => set.reads,
            other => panic!("{other:?}"),
        };
        assert_eq!(read(0, &[&armour, &unread]), Some(Tracked::Reading));
        let soon = read(200, &[&armour, &unread]);
        assert_eq!(soon, Some(Tracked::Reading), "too soon");
        assert_eq!(
            set(read(400, &[&armour, &unread])),
            [armour.clone(), unread.clone()]
        );
        // Another roll in the first row: the set goes, and the new one counts
        // when it was read twice.
        assert_eq!(read(4000, &[&higher, &unread]), Some(Tracked::Reading));
        assert_eq!(set(read(4400, &[&higher, &unread])), [higher, unread]);
    }

    /// The key's words claim nothing of the chance to finish where there is
    /// something to say of it.
    #[test]
    fn a_key_says_what_is_known_of_the_finish() {
        let known: Worth = &[(OTHER, Some(0.62), None)];
        let unknown: Worth = &[(OTHER, None, None)];
        let dead: Worth = &[(OTHER, Some(0.0), None)];
        let line = |options: &[Worth], answer| words(options, answer, false).line;
        assert_eq!(
            line(&[known, known, unknown], best(0, RevealRank::NextStep)),
            "Take option 1: mod 1 (T2 of 9), not a target but the next step hits more often (~35%); option 3's chance is unknown."
        );
        assert_eq!(
            line(&[dead, dead], best(0, EASIEST)),
            "Take option 1: mod 1 (T2 of 9), not a target but the easiest to remove later: the lowest level; this route can't finish from it."
        );
        assert_eq!(
            line(&[dead, dead, dead], tie(&[0, 1], EASIEST)),
            "Take option 1 or 2: none a target but the easiest to remove later: the lowest level; this route can't finish from them."
        );
    }

    #[test]
    fn the_lowest_level_is_claimed_only_when_it_is() {
        let other: Worth = &[(OTHER, None, None)];
        let left = words(&[other; 3], best(1, EASIEST_LEFT), false);
        assert_eq!(
            left.line,
            "Take option 2: mod 2 (T2 of 9), not a target but the easiest to remove later."
        );
        assert_eq!(left.diag, "reveal: pick option 2 (easier to remove)");
        let lowest = words(&[other; 3], best(1, EASIEST), false);
        assert!(lowest.line.ends_with(" later: the lowest level."));
        let tied = words(&[other; 3], tie(&[1, 2], EASIEST_LEFT), false);
        assert_eq!(
            tied.line,
            "Take option 2 or 3: none a target but the easiest to remove later."
        );
    }

    #[test]
    fn no_difference_says_nothing_sets_them_apart() {
        let other: Worth = &[(OTHER, None, None)];
        let none = || RevealAnswer::NoPick(NoPick::NoDifference);
        let any = words(&[other; 3], none(), false);
        assert_eq!(
            any.line,
            "Take any option: none is a target, and nothing the app compares sets them apart."
        );
        assert!(!any.warning);
        assert_eq!(any.diag, "reveal: no pick (no difference)");
        assert!(any.badges.iter().all(|b| b.tag.is_none()));
        let first = words(&[other; 3], none(), true);
        assert_eq!(
            first.line,
            "Reroll if Abyssal Echoes is active, else take any option: none is a target, and nothing the app compares sets them apart."
        );
    }
}
