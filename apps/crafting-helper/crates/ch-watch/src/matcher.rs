//! The matcher: a tooltip read and the item the current step was shown on
//! in, one [`ReadKind`] out, and for a change the read item.
//!
//! Every line under the name lines must be accounted for, or the read is
//! unreadable: the matcher prefers unreadable to a guess. A line is
//! accounted for when it is
//!
//! - the class line (below);
//! - one of the item's own non-explicit lines: a property, the requirements,
//!   the item level, quality or sockets by the name before the colon (their
//!   values may change, and quality and sockets may be new since the grab);
//!   the requirement line also by what follows its colon, `Level` and
//!   attributes with their values, whatever OCR made of the word before it; an
//!   implicit, rune, enchant or corruption line by its template, a piece of a
//!   description line (the tooltip wraps a long one) or a flag. They are
//!   matched first, each template line once, and every implicit line must be
//!   found;
//! - alone or with the next lines, the template of an explicit modifier that
//!   may be on the item ([`candidates`]): one the base can roll at the item's
//!   level, ordinary or desecrated, or one only an essence or an alloy adds,
//!   where the item holds it or the step can land it. Its numbers are read as
//!   values and its tier as [`tier_of`] says (an unchanged modifier keeps its
//!   tier; else the one tier of any item level whose ranges hold the values);
//! - an advanced-form header (`Prefix` or `Suffix Modifier`, a name, `Tier:
//!   n`), which gives the next modifier's side and tier;
//! - one of the fixed interface strings ([`INTERFACE_STRINGS`]), after its
//!   key caps.
//!
//! The class line is the class as the tooltip names it, alone (`Amulet`) or
//! with the item level (`Amulet: Item Level 12`, with Alt held). A line that
//! only starts with the class is a modifier's as well (`Bow Attacks have ...`):
//! just the line directly under the name lines may be the class line with more
//! after it, and not with a modifier's words, whatever numbers OCR read of it.
//!
//! The class line may be read short: OCR read `HELM` of the owner's `Helmet`
//! (2026-12-27). So the line directly under the name lines, without a number,
//! is that line too when it is a beginning of the class's name of at least
//! [`MIN_CLASS_LETTERS`] letters. The other way, reading the body apart from
//! the header, reads that line whole, but it changes what OCR is given of
//! every tooltip; this one leaves every other shot's read as it is.
//!
//! The box of a tooltip over a dark scene runs on below it, so its last lines
//! may be the scene's: the inventory's gold count, an item's icon read as a
//! word (2026-12-27). They are told from the tooltip's own by where they stand
//! and what they say ([`own_lines_end`]). A line is *explained* when it could
//! be the tooltip's, whatever the step did: a line of a modifier the base can
//! roll, a header, one of the item's own lines, or the note under an
//! unrevealed modifier. The interface strings are not: they are accounted for
//! wherever they stand. None of the lines from one that stands clear of the
//! line above it to the last being explained, they are left out
//!
//! - when the gap is wider than any a tooltip has inside ([`CUT_MARGIN`]). A
//!   line of the tooltip OCR garbled, that far below several it lost, goes
//!   with them: after a step that can remove modifiers the item may then read
//!   as one that lost them;
//! - with a narrower one, over [`CLEAR_GAP`], only when what is left holds
//!   every modifier the item held, with its tier and values. The unreadable
//!   line of a new modifier below a line OCR lost would go with them: the read
//!   then says "unchanged" too long, never another item, and after a step that
//!   removes a modifier it is refused as before.
//!
//! One explained line keeps the lines above it, so a line OCR lost in the
//! middle of a tooltip never hides the ones after it.
//!
//! The lines may read more than one way: a modifier worded alike on both sides
//! (Rarity on a helmet), a hybrid and the plain modifiers of its lines. Then
//!
//! - the reading in which less happened to the item wins ([`least_changed`]):
//!   one goes when everything that is new or gone in another is so in it too,
//!   and more. So the item as the craft holds it is what a tooltip that can
//!   show it shows, at every step. The price: a step that takes a modifier and
//!   lands its twin at the same value reads as the item unchanged. The same
//!   modifiers given to the lines in another order are one reading;
//! - of several left, those that cannot be the item after the step go
//!   ([`can_be`]): more changes than the step can make ([`StepChange::most`]),
//!   more on a side than the item can hold, a new modifier beside another of
//!   its family, or one the step cannot add. That assumes the player took the
//!   step shown. It lifts none of the refusals below, and a reading alone is
//!   not held to it;
//! - one left is the read, and with none or several it is unreadable.
//!
//! Some modifiers only an essence, an alloy or a liquid emotion adds. Their
//! words count at every step, so that a line of one is not read as the ordinary
//! modifier it resembles; a new one is read only at a step that can land it
//! ([`StepChange::essence`]).
//!
//! An item with an unrevealed modifier, or a tooltip showing the line under
//! one ([`UNREVEALED_NOTE`]), is unreadable too, at every step but the two
//! that reveal or leave one ([`StepChange::unrevealed`]): the tooltip draws
//! an unrevealed modifier as glyphs OCR does not read, so the note says that
//! there is one, never which side it is on. At those two steps every modifier
//! the item holds must be read as it is held, with its id, tier and values,
//! and what is left is the step's work:
//!
//! - at a reveal, on an item with one unrevealed modifier of a known side:
//!   the note and nothing else new is the item unchanged; no note and one
//!   modifier more, on that side, is the item revealed;
//! - at a desecration, on an item with no desecrated modifier: the note and
//!   nothing else new is the item with an unrevealed modifier, on the only
//!   side with room or on the one the step's omen names ([`bone_side`]);
//!   without the note only the item unchanged is read.
//!
//! Anything else there is refused, a modifier missing among it: a bone that
//! replaced one looks like a line OCR lost. That the player used the omen
//! shown is assumed, as [`StepChange::most`] assumes the step; a wrong side
//! shows at the reveal, whose options do not fit it, but for a modifier the
//! base has in the same words on both sides.
//!
//! What the tooltip draws of a fractured modifier is not established, so an
//! item that has one is unreadable. Nor is how it draws a Forgemark or a
//! Bloodmark not yet forged: an item that holds one,
//! or a mark in a wording the item reader does not know
//! ([`Item::has_bench_mark`]), is unreadable, and after a
//! step that leaves or forges one ([`StepChange::marks_or_forges`]) a read
//! that is not the item unchanged is unreadable, never a change, since OCR
//! may read the marked modifier as simply gone.
//!
//! An item two of whose explicit modifiers share a line (a hybrid beside the
//! plain modifier with that line) reads unchanged or not at all: if the
//! tooltip shows the two as one line of their sum (not measured), that line
//! can fit a tier of the plain modifier and the hybrid's other line one of its
//! own, a different item. For the same reason a read that is not the item, two of whose modifiers carry two
//! lines of one hybrid the base can roll (the plain Physical Damage and the
//! plain Accuracy prefix, on a weapon that can roll their hybrid), is
//! unreadable: it may be a step landing the hybrid beside the plain one. It is
//! read when the step can remove nothing and every modifier the item held is
//! there as it was, one of the two among them: the hybrid under that one's
//! line would have changed its value ([`splits_a_hybrid`]).
//!
//! A refusal comes with what a log line can say of it beside the reason
//! ([`RefusalDetail`], [`classify_step_detailed`]), and a read with whether the
//! scene's text was left out of it ([`judge_step`]).
//!
//! What the shots measured (2026-10-29) and the tests pin: the plain
//! tooltip shows each modifier's line with its value and without its header
//! or range, the item class above the requirements, no item level; held
//! Alt adds the ranges, the item level beside the class, and the side and
//! tier at the box's edges (the reader drops those). A value's range may run
//! high to low (`12(15-10)%`, a reducing modifier): it is dropped like any
//! other, and a tier holds a value between its bounds in either order.

use std::collections::BTreeMap;
use std::fmt;

use ch_engine::ch_data::{self, AffixLimits, ClassData, DataMod, Kind, Section, Tier};
use ch_engine::ch_item::{Item, ItemClass, ModKind, ModLine, Modifier, Rarity, Value};
use qt_screen::PixelLine;

use crate::reader::CUT_MARGIN;
use crate::text::{prepare, prepare_template, similarity, Prepared};
use crate::{TooltipBox, TooltipRead};

/// Two masked texts are the same line when [`similarity`] is at least this.
/// Pinned by the tests: `to fire resistance` against `to cold resistance`
/// scores 0.78, one wrong letter in a short line about 0.94.
pub const LINE_THRESHOLD: f64 = 0.85;

/// A template is a candidate for a line only when its score lies within this
/// of the best template's of the same line count: templates that differ in
/// one word (`Physical` and `Cold`) both pass [`LINE_THRESHOLD`].
pub const BEST_MARGIN: f64 = 0.05;

/// Fixed strings of the game's interface that a tooltip's box may show and
/// that say nothing of the item, read off the owner's screenshots
/// (2026-10-29): the key hints the game draws over or beside a hovered
/// item's tooltip, each after its key caps ([`KEY_CAPS`]). A line is one of
/// them when, its key caps dropped and its spaces taken out (OCR spaces the
/// small letters: `P R t C E CHEC K`), it is alike one of these.
pub const INTERFACE_STRINGS: &[&str] = &["Inspect", "Compare", "Quick Move", "Price Check", "Use"];

/// The key caps drawn before a key hint.
pub const KEY_CAPS: &[&str] = &["Alt", "Shift", "Ctrl"];

/// The line the tooltip shows below an unrevealed desecrated modifier, whose
/// own line is a row of glyphs OCR does not read (measured on a prefix,
/// 2026-10-29; a suffix's tooltip was not seen).
pub const UNREVEALED_NOTE: &str =
    "Take this item to the Well of Souls to reveal the Desecrated Modifier";

/// A line counted as part of the item's description must be at least this
/// long (masked): the tooltip wraps a long description over several lines,
/// each a piece of it, and a short piece is alike too many texts.
const MIN_DESCRIPTION_PIECE: usize = 8;

/// The fewest letters of the item class's name that stand for it when OCR
/// drops the rest.
const MIN_CLASS_LETTERS: usize = 4;

/// Readings of one tooltip past which the matcher stops looking: the lines
/// are too ambiguous to be worth reading.
const MAX_READINGS: usize = 16;

/// A line further than this (pixels at 1440) below the one above it may be
/// the first of the scene's. Measured on the owner's shots (2026-12-27): two
/// lines of one tooltip are at most 24 apart, and the nearest text of a scene,
/// the helmet's icon read as a word, 52 to 56 below the last. The tooltip has
/// wider gaps where OCR reads nothing of a line: the row of glyphs of an
/// unrevealed modifier (66 over the note under it; 52 with Alt held, which
/// draws it among the prefixes). So what the lines say decides as well
/// ([`own_lines_end`]).
const CLEAR_GAP: f64 = 40.0;

/// The nearest modifier to a line nobody knows is named only when it is this
/// alike: less is any two texts' likeness.
const NEAREST: f64 = 0.5;

/// The readings of one tooltip a [`RefusalDetail`] names at most.
const READINGS_NAMED: usize = 3;

/// What one read says of the item the step was shown on.
#[derive(Clone, Debug, PartialEq)]
pub enum ReadKind {
    /// No tooltip, or a black copy.
    NoTooltip,
    /// A tooltip lies under the overlay's window.
    Covered,
    /// No tooltip's name lines carry the item's base type.
    AnotherItem,
    /// The item's tooltip, but the lines cannot be trusted.
    Unreadable(Unreadable),
    /// The item's explicit modifiers (ids and tiers) and rarity are the
    /// item's.
    Unchanged,
    /// The item as read: the step's item with the read rarity and explicit
    /// modifiers.
    Changed(Box<Item>),
}

impl ReadKind {
    /// The state as the `watch: tooltip <state>` line writes it.
    pub fn state(&self) -> &'static str {
        match self {
            ReadKind::NoTooltip => "none",
            ReadKind::Covered => "covered by the overlay",
            ReadKind::AnotherItem => "another item",
            ReadKind::Unreadable(_) => "unreadable",
            ReadKind::Unchanged => "unchanged",
            ReadKind::Changed(_) => "changed",
        }
    }
}

/// Why the item's tooltip could not be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unreadable {
    /// A line is not accounted for.
    UnaccountedLine,
    /// One of the item's implicit lines was not read; at a reveal or a
    /// desecration, one of the modifiers it holds, or the
    /// [`UNREVEALED_NOTE`] a desecration leaves.
    MissingLine,
    /// A modifier's values fit more than one tier.
    AmbiguousTier,
    /// The lines read more than one way.
    Ambiguous,
    /// The name lines' colour is not read, or does not agree with the
    /// number of name lines or of modifiers.
    Rarity,
    /// The item has no base type, or one the data does not hold.
    NoBaseType,
    /// The item has no item level.
    NoItemLevel,
    /// The tooltip touches the copy's edge and may be cut.
    Cut,
    /// More than one tooltip carries the item's base type.
    SeveralTooltips,
    /// An unrevealed or fractured modifier, a Forgemark or Bloodmark on the
    /// item or left or forged by the step, or a mark on the item in a wording
    /// the item reader does not know: what the tooltip shows of one is not
    /// established.
    ///
    /// On an item a reveal or a desecration can be read of
    /// ([`StepChange::unrevealed`]) it says instead: at the reveal, that the
    /// tooltip shows neither the note nor a new modifier; at the
    /// desecration, that no other hover can tell what the bone did, because
    /// the new modifier's side cannot be told or one the item held is gone.
    NotEstablished,
    /// One of the item's explicit modifiers is not in the data, so whether
    /// the read is the item unchanged or changed cannot be told.
    UnknownModifier,
}

impl Unreadable {
    /// The reason in words, for a log line.
    pub fn as_str(self) -> &'static str {
        match self {
            Unreadable::UnaccountedLine => "a line is not accounted for",
            Unreadable::MissingLine => "a line is missing",
            Unreadable::AmbiguousTier => "a tier is ambiguous",
            Unreadable::Ambiguous => "the lines read more than one way",
            Unreadable::Rarity => "the rarity cannot be told",
            Unreadable::NoBaseType => "the item has no known base type",
            Unreadable::NoItemLevel => "the item has no item level",
            Unreadable::Cut => "the tooltip is cut by the window's edge",
            Unreadable::SeveralTooltips => "two tooltips carry the base type",
            Unreadable::NotEstablished => {
                "an unrevealed or fractured modifier, a Forgemark, a Bloodmark, or a mark in an unknown wording"
            }
            Unreadable::UnknownModifier => "a modifier of the item is not in the data",
        }
    }
}

/// What a log line can say of a refused read beside its [`Unreadable`]:
/// counts, places and ids of the app's data. It never holds a word or a number
/// OCR read, which are private.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusalDetail {
    /// A line that is no line of the item, or of a modifier the step cannot
    /// have left there.
    Line {
        /// Its place among the lines below the name lines, from 1.
        line: usize,
        /// How many of those there are.
        of: usize,
        /// The gap above it, in pixels at 1440.
        gap: u32,
        /// How many words and how many numbers it has.
        words: usize,
        numbers: usize,
        /// The id of the modifier the base can roll with the most alike line,
        /// and how alike it is, of 100; `None` when none is near. Of several
        /// as near, one the item holds.
        nearest: Option<(String, u32)>,
        /// The tooltip shows the item level beside the class: the form it has
        /// with Alt held, whose values OCR loses the most of.
        alt: bool,
    },
    /// The readings, each its modifiers' ids with their tiers, a tier left
    /// out when several fit.
    Readings {
        /// The first few.
        named: Vec<Vec<(String, Option<u32>)>>,
        /// How many there are.
        of: usize,
    },
    /// The hybrid that may hide under the lines of two other modifiers, and
    /// those two: their data ids.
    Hybrid {
        hybrid: String,
        carriers: [String; 2],
    },
    /// The data ids of two modifiers the item holds that share a line.
    SharedLine([String; 2]),
    /// The data id of a modifier the item holds that was not read, or not
    /// with its tier and values.
    Held(String),
}

impl fmt::Display for RefusalDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RefusalDetail::Line {
                line,
                of,
                gap,
                words,
                numbers,
                nearest,
                alt,
            } => {
                write!(
                    f,
                    "line {line} of {of}, {gap} px below the one above, \
                     words {words}, numbers {numbers}"
                )?;
                if let Some((id, score)) = nearest {
                    write!(f, ", nearest {id} at {score} of 100")?;
                }
                match alt {
                    true => f.write_str(", Alt form"),
                    false => Ok(()),
                }
            }
            RefusalDetail::Readings { named, of } => {
                write!(f, "{of} readings: ")?;
                for (n, reading) in named.iter().enumerate() {
                    if n > 0 {
                        f.write_str(" | ")?;
                    }
                    for (m, (id, tier)) in reading.iter().enumerate() {
                        if m > 0 {
                            f.write_str(" + ")?;
                        }
                        match tier {
                            Some(tier) => write!(f, "{id} T{tier}")?,
                            None => write!(f, "{id} T?")?,
                        }
                    }
                }
                Ok(())
            }
            RefusalDetail::Hybrid {
                hybrid,
                carriers: [a, b],
            } => write!(f, "{hybrid} may hide under {a} and {b}"),
            RefusalDetail::SharedLine([a, b]) => write!(f, "{a} and {b} share a line"),
            RefusalDetail::Held(id) => write!(f, "held {id}"),
        }
    }
}

/// A read that is refused, and why.
#[derive(Debug)]
struct Refusal {
    why: Unreadable,
    detail: Option<RefusalDetail>,
}

impl From<Unreadable> for Refusal {
    fn from(why: Unreadable) -> Self {
        Refusal { why, detail: None }
    }
}

impl Refusal {
    fn new(why: Unreadable, detail: RefusalDetail) -> Self {
        Refusal {
            why,
            detail: Some(detail),
        }
    }

    /// A line of a modifier the item holds is missing, or reads otherwise.
    fn held(why: Unreadable, (id, _, _): &Known) -> Self {
        Refusal::new(why, RefusalDetail::Held(id.clone()))
    }

    /// The lines read as each of these.
    fn ambiguous<'r>(readings: impl IntoIterator<Item = &'r Reading>) -> Self {
        let all: Vec<Vec<(String, Option<u32>)>> = readings
            .into_iter()
            .map(|reading| {
                let tier = |(r, open): &(ReadMod, bool)| (!open).then_some(r.tier.tier);
                let ids = reading.iter().map(|m| (m.0.data.id.clone(), tier(m)));
                ids.collect()
            })
            .collect();
        Refusal::new(
            Unreadable::Ambiguous,
            RefusalDetail::Readings {
                of: all.len(),
                named: all.into_iter().take(READINGS_NAMED).collect(),
            },
        )
    }
}

/// An item's rarity, its explicit modifiers as (data id, tier), sorted, and
/// the side of the one it has yet to reveal: what decides whether two items
/// are the same for the guide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemKey {
    pub rarity: Rarity,
    pub mods: Vec<(String, u32)>,
    /// The unrevealed modifier's side; it has no id and is not in `mods`.
    pub unrevealed: Option<Kind>,
}

/// The item's key, from `ch_data::join`; `None` when an explicit modifier
/// does not join (one of a base the data does not hold, say), when the item
/// has several unrevealed ones, or one whose side its text does not give.
pub fn item_key(item: &Item) -> Option<ItemKey> {
    let joined = ch_data::join(item);
    let unrevealed = match unrevealed_one(item) {
        Some(one) if joined.variant.is_ok() => Some(one),
        _ if item.has_unrevealed() => return None,
        _ => None,
    };
    let mut mods = joined
        .mods
        .iter()
        .filter(|m| !m.unrevealed)
        .map(|m| m.matched().map(|found| (found.mod_id.clone(), found.tier)))
        .collect::<Option<Vec<_>>>()?;
    mods.sort();
    Some(ItemKey {
        rarity: item.rarity.clone(),
        mods,
        unrevealed: unrevealed.map(|(_, side)| side),
    })
}

/// The one modifier the item has yet to reveal: its place in
/// [`Item::modifiers`] and its side. `None` when there is none or several,
/// or when the text does not say on which side.
pub(crate) fn unrevealed_one(item: &Item) -> Option<(usize, Kind)> {
    let mut unrevealed = item
        .modifiers
        .iter()
        .enumerate()
        .filter(|(_, m)| m.unrevealed);
    let (at, waiting) = unrevealed.next()?;
    if unrevealed.next().is_some() {
        return None;
    }
    Some((at, Kind::from_item(waiting.kind)?))
}

/// What the current craft step can do to the item it was shown on, as far as
/// the caller knows. The default says nothing of the step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepChange {
    /// The most explicit modifiers the step can add and remove; `None` when
    /// that is not known. It only tells apart several readings of one
    /// tooltip ([`classify_step`]).
    pub most: Option<MostChange>,
    /// The step leaves a Forgemark or a Bloodmark on the item, or forges
    /// one.
    pub marks_or_forges: bool,
    /// What the step does with an unrevealed modifier.
    pub unrevealed: UnrevealedChange,
    /// The step's currency is an essence, an alloy or a liquid emotion. When
    /// the step can remove a modifier too it may land one nothing else adds
    /// ([`Section::Essence`]), and what it lands is crafted. False: no such
    /// currency, as far as the caller knows.
    pub essence: bool,
}

/// What a step does with an unrevealed desecrated modifier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnrevealedChange {
    /// Nothing, as far as the caller knows: an item that has one, and a
    /// tooltip that shows one, are not read.
    #[default]
    Nothing,
    /// It reveals the one the item has.
    Reveals,
    /// It leaves one on the item, on the side a Necromancy omen of the step
    /// names, if one does.
    Leaves(Option<Kind>),
}

/// The most explicit modifiers a step can add to an item and remove from it.
/// A modifier given another tier or other values counts as one of each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MostChange {
    pub adds: usize,
    pub removes: usize,
}

/// Classify a tooltip read against the item the current step was shown on,
/// with nothing known of the step.
pub fn classify(read: &TooltipRead, item: &Item) -> ReadKind {
    classify_step(read, item, StepChange::default())
}

/// [`classify`], told what the current step can do.
///
/// Among several readings that each account for every line, those with more of
/// a change than another are dropped, then those the step cannot leave: with
/// more added or removed than [`StepChange::most`], or with a new modifier it
/// cannot add ([`StepChange::essence`]). One left alone is the read. That takes
/// the step shown for the one the player took. It lifts no other refusal, and a
/// tooltip with one reading is not held to it.
///
/// After a step that leaves or forges a Forgemark or Bloodmark
/// ([`StepChange::marks_or_forges`]) the item reads as unchanged or as
/// [`Unreadable::NotEstablished`], never as a change: the tooltip may draw
/// the mark in a way OCR reads as the modifier simply gone.
///
/// At a step that reveals an unrevealed modifier or leaves one
/// ([`StepChange::unrevealed`]) the item reads as unchanged, as exactly that
/// step's change, or as unreadable (the module's comment gives the rule).
pub fn classify_step(read: &TooltipRead, item: &Item, step: StepChange) -> ReadKind {
    classify_step_detailed(read, item, step).0
}

/// [`classify_step`], with what a log line can say of a refusal beside its
/// reason. `None` when the read is not refused, or the reason says it all.
pub fn classify_step_detailed(
    read: &TooltipRead,
    item: &Item,
    step: StepChange,
) -> (ReadKind, Option<RefusalDetail>) {
    let judged = judge_step(read, item, step);
    (judged.kind, judged.detail)
}

/// A read, judged: [`classify_step_detailed`], and what a count can say of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Judged {
    pub kind: ReadKind,
    /// What a log line can say of a refusal beside its reason.
    pub detail: Option<RefusalDetail>,
    /// Text below the item's tooltip was taken for the scene's and left out.
    pub left_out: bool,
}

/// [`classify_step_detailed`], and whether text below the tooltip was left out.
pub fn judge_step(read: &TooltipRead, item: &Item, step: StepChange) -> Judged {
    let (read, left_out) = match read {
        TooltipRead::NoTooltip | TooltipRead::Black => (Ok(ReadKind::NoTooltip), false),
        TooltipRead::Covered => (Ok(ReadKind::Covered), false),
        TooltipRead::Boxes(boxes) => match the_items_box(boxes, item) {
            Ok(None) => (Ok(ReadKind::AnotherItem), false),
            Ok(Some((tip, data, variant))) => classify_tooltip(tip, item, step, data, variant),
            Err(why) => (Err(why.into()), false),
        },
    };
    let (kind, detail) = match read {
        Ok(ReadKind::Changed(_)) | Err(_) if step.marks_or_forges => {
            (ReadKind::Unreadable(Unreadable::NotEstablished), None)
        }
        Ok(kind) => (kind, None),
        Err(refused) => (ReadKind::Unreadable(refused.why), refused.detail),
    };
    Judged {
        kind,
        detail,
        left_out,
    }
}

/// The one tooltip that carries the item's base type, whole, with the item's
/// class data and variant; `None` when none carries it.
fn the_items_box<'b>(
    boxes: &'b [TooltipBox],
    item: &Item,
) -> Result<Option<(&'b TooltipBox, &'static ClassData, &'static str)>, Unreadable> {
    let base = item.base_type.as_deref().ok_or(Unreadable::NoBaseType)?;
    let base = prepare(base).masked;
    let carrying: Vec<&TooltipBox> = boxes.iter().filter(|b| carries(b, &base)).collect();
    let tip = match carrying.as_slice() {
        [] => return Ok(None),
        [one] => *one,
        _ => return Err(Unreadable::SeveralTooltips),
    };
    if tip.touches_edge {
        return Err(Unreadable::Cut);
    }
    let (data, variant) = ch_data::variant_of(item).map_err(|_| Unreadable::NoBaseType)?;
    Ok(Some((tip, data, variant)))
}

/// The item's one tooltip, without the text of the scene below it
/// ([`own_lines_end`]), and whether any was left out.
fn classify_tooltip(
    tip: &TooltipBox,
    item: &Item,
    step: StepChange,
    data: &'static ClassData,
    variant: &str,
) -> (Result<ReadKind, Refusal>, bool) {
    let read = |end: usize, all_held: bool| {
        let lines = &tip.lines[..end];
        classify_lines(tip, lines, item, step, data, variant, all_held)
    };
    let OwnEnd { surely, perhaps } = own_lines_end(tip, item, data, variant);
    let far = surely < tip.lines.len();
    match read(surely, false) {
        Err(refused) if refused.why == Unreadable::UnaccountedLine && perhaps < surely => {
            match read(perhaps, true) {
                Ok(kind) => (Ok(kind), true),
                Err(_) => (Err(refused), far),
            }
        }
        read => (read, far),
    }
}

/// `lines`, the first of the tooltip's. With `all_held` they are read only
/// when they hold every modifier the item held, with its tier and values.
fn classify_lines(
    tip: &TooltipBox,
    raw: &[PixelLine],
    item: &Item,
    step: StepChange,
    data: &'static ClassData,
    variant: &str,
    all_held: bool,
) -> Result<ReadKind, Refusal> {
    let item_level = item
        .item_level
        .as_ref()
        .ok_or(Unreadable::NoItemLevel)?
        .value;
    let rarity = read_rarity(tip)?;

    let lines: Vec<Prepared> = raw.iter().map(|l| prepare(&l.text)).collect();
    let headers: Vec<Option<Header>> = lines.iter().map(header_of).collect();
    let words: Vec<Counted> = lines.iter().map(Counted::of).collect();
    let note = Counted::new(prepare(UNREVEALED_NOTE).masked);
    let notes: Vec<bool> = words
        .iter()
        .map(|l| l.alike(&note, LINE_THRESHOLD).is_some())
        .collect();
    let noted = notes.contains(&true);
    let class = prepare(&class_name(&item.class)).masked;
    let is_class = |at: usize| {
        let opens = || {
            is_short_class_line(&lines[at], &class) || {
                starts_with_key(&lines[at].masked, &class)
                    && !is_of_a_mod(&words[at], data, variant)
            }
        };
        is_class_line(&lines[at], &class) || (at == 0 && opens())
    };
    // The requirement line is told from its raw text, by its colon; the note
    // under an unrevealed modifier says nothing of the others.
    let is_required = |at: usize| item.requirements.is_some() && is_requirement_line(&raw[at].text);
    let accounted: Vec<bool> = (0..lines.len())
        .map(|at| notes[at] || is_class(at) || is_required(at))
        .collect();
    // What a fractured modifier, a Forgemark, a Bloodmark or an unknown mark
    // looks like is not established. An unrevealed modifier shows as glyphs
    // OCR does not read, so an item that has one, or a tooltip that shows
    // one, is read only against what the step does with it.
    let expected = expected(item, step.unrevealed, noted);
    if headers.iter().flatten().any(|h| h.not_established)
        || item.has_fractured()
        || item.has_bench_mark()
        || expected.is_none()
    {
        return Err(Unreadable::NotEstablished.into());
    }
    // With no key of its own the item is neither unchanged nor changed: a
    // read of it is never an outcome.
    let own = item_key(item).ok_or(Unreadable::UnknownModifier)?;
    let known = known_mods(item);
    let unknown = |at: usize| {
        let mut detail = unknown_line(tip, at, data, variant, &known);
        if let RefusalDetail::Line { alt, .. } = &mut detail {
            *alt = lines.iter().any(|l| is_alt_class_line(l, &class));
        }
        Refusal::new(Unreadable::UnaccountedLine, detail)
    };
    let candidates = candidates(data, variant, item_level, &known, step);
    let readings = read_mods(
        &lines,
        &words,
        &headers,
        &accounted,
        item,
        &candidates,
        &known,
    )
    .map_err(|unread| match unread {
        Unread::Line(at) => unknown(at),
        Unread::Implicit => Unreadable::MissingLine.into(),
        Unread::TooMany(readings) => Refusal::ambiguous(&readings),
    })?;
    let reads = match expected {
        Some(Expected::Waiting) => {
            all_as_held(&readings, &known, rarity == item.rarity, unknown)?;
            return Ok(ReadKind::Unchanged);
        }
        Some(Expected::Desecrated(omen)) => {
            // The bone replaced a modifier, or OCR lost its line: the same
            // tooltip either way.
            all_as_held(&readings, &known, rarity == item.rarity, unknown).map_err(|refused| {
                match refused.why {
                    Unreadable::MissingLine => Refusal {
                        why: Unreadable::NotEstablished,
                        ..refused
                    },
                    _ => refused,
                }
            })?;
            let side = bone_side(item, omen).ok_or(Unreadable::NotEstablished)?;
            return Ok(ReadKind::Changed(Box::new(with_unrevealed(item, side))));
        }
        Some(Expected::Revealed(at, side)) => {
            let same_rarity = rarity == item.rarity;
            let (reading, new) = one_more(&readings, &known, side, same_rarity, unknown)?;
            if let Some(shared) = shared_line(item) {
                return Err(Refusal::new(Unreadable::Ambiguous, shared));
            }
            // A reveal removes nothing, and `one_more` found every held
            // modifier as it was.
            let reads = reads_of(reading);
            if let Some(hidden) = splits_a_hybrid(&reads, &known, true, &candidates) {
                return Err(Refusal::new(Unreadable::Ambiguous, hidden));
            }
            let item = with_revealed(item, at, new.data, new.tier, &new.values);
            return Ok(ReadKind::Changed(Box::new(item)));
        }
        _ => {
            // How many a jewel holds of a side is not established.
            let limits = match item.class {
                ItemClass::Jewels => None,
                _ => ch_data::item_affix_limits(item, &rarity),
            };
            reads_of(one_reading(&readings, &known, limits, step)?)
        }
    };

    let prefixes = reads.iter().filter(|r| r.data.kind == Kind::Prefix).count();
    let suffixes = reads.len() - prefixes;
    let fits = match rarity {
        Rarity::Normal => reads.is_empty(),
        Rarity::Magic => prefixes <= 1 && suffixes <= 1,
        _ => true,
    };
    if !fits {
        return Err(Unreadable::Rarity.into());
    }

    // A held modifier that is not there, or not with its tier and values.
    let lost = known
        .iter()
        .find(|held| !reads.iter().any(|r| is_held(r, held)));
    if let Some(lost) = lost.filter(|_| all_held) {
        return Err(Refusal::held(Unreadable::MissingLine, lost));
    }
    let mut read_key: Vec<(String, u32)> = reads
        .iter()
        .map(|r| (r.data.id.clone(), r.tier.tier))
        .collect();
    read_key.sort();
    let key = ItemKey {
        rarity: rarity.clone(),
        mods: read_key,
        unrevealed: None,
    };
    if own == key {
        return Ok(ReadKind::Unchanged);
    }
    // A bone leaves the note: without it the read is no bone's work, or OCR
    // lost the note.
    if matches!(step.unrevealed, UnrevealedChange::Leaves(_)) {
        return Err(match lost {
            Some(lost) => Refusal::held(Unreadable::MissingLine, lost),
            None => Unreadable::MissingLine.into(),
        });
    }
    // Two of the item's modifiers with the same line (a hybrid beside the
    // plain modifier it shares a line with): a tooltip that shows them as
    // one line of their sum reads as other modifiers, so a read that is not
    // the item is not trusted.
    if let Some(shared) = shared_line(item) {
        return Err(Refusal::new(Unreadable::Ambiguous, shared));
    }
    // The same from the read's side, for a step that lands a hybrid beside
    // the plain modifier (the item before it has no shared line): a read
    // whose modifiers carry two lines of one hybrid the base can roll, each
    // as a modifier of its own, may be that hybrid summed into the plain
    // line, and is not trusted either. A summed line shows only through a
    // carrier the item before the step does not hold with the same values
    // (a hybrid adds a value to each of its lines; the crossbow's least is
    // 15% and +16), so a pair the item already held, at the same tiers and
    // with the same values, is read as it is. So is one with a held carrier
    // when the step can remove nothing and every held modifier is there.
    let removed_nothing = lost.is_none() && step.most.is_some_and(|most| most.removes == 0);
    if let Some(hidden) = splits_a_hybrid(&reads, &known, removed_nothing, &candidates) {
        return Err(Refusal::new(Unreadable::Ambiguous, hidden));
    }
    // What an essence's step landed: no modifier of the item before it, even in
    // the place of one with the same words.
    let landed = |read: &ReadMod| {
        step.essence
            && !known.iter().any(|held| is_held(read, held))
            && an_essence_gives(data, variant, read)
    };
    let read = read_item(item, rarity, &reads, landed);
    Ok(ReadKind::Changed(Box::new(read)))
}

/// Whether an essence, an alloy or a liquid emotion of the class gives this
/// modifier, at its tier, on the variant.
fn an_essence_gives(data: &ClassData, variant: &str, read: &ReadMod) -> bool {
    let mut entries = data.essences.iter().chain(&data.liquid);
    entries.any(|e| {
        let gives = e.matches.get(variant).and_then(Option::as_ref);
        gives.is_some_and(|g| g.mod_id == read.data.id && g.tier == read.tier.tier)
    })
}

/// How many of a tooltip's lines are its own, before the scene's begin.
struct OwnEnd {
    /// The ones after these are the scene's.
    surely: usize,
    /// The ones after these may be, when what is left holds every modifier
    /// the item held. Never more than `surely`.
    perhaps: usize,
}

/// Where the scene's text begins among the lines of a tooltip: after the last
/// line that could be the tooltip's own ([`ItemWords::explain`]), at the first
/// that stands clear of the line above it, surely so by more than
/// [`CUT_MARGIN`], perhaps by more than [`CLEAR_GAP`]. Never at the first
/// line: with nothing of its own read the tooltip is not read.
fn own_lines_end(tip: &TooltipBox, item: &Item, data: &'static ClassData, variant: &str) -> OwnEnd {
    let end = tip.lines.len();
    if !(1..end).any(|n| tip.gap_above(n) > CLEAR_GAP) {
        return OwnEnd {
            surely: end,
            perhaps: end,
        };
    }
    let words = ItemWords::of(item, data, variant);
    let explained = tip.lines.iter().rposition(|l| words.explain(&l.text));
    let after = explained.map_or(1, |last| last + 1);
    let clear = |gap: f64, end: usize| {
        let mut lines = after..end;
        lines.find(|&n| tip.gap_above(n) > gap).unwrap_or(end)
    };
    let surely = clear(CUT_MARGIN, end);
    OwnEnd {
        surely,
        perhaps: clear(CLEAR_GAP, surely),
    }
}

/// What the lines of the item's tooltip can say, whatever a step did to it.
struct ItemWords {
    class: String,
    own: Own,
    /// Masked: the unrevealed note, the item's name lines, its explicit
    /// modifiers' lines, and every line of a modifier its base can roll, at
    /// any item level and from any source.
    lines: Vec<Counted>,
}

impl ItemWords {
    fn of(item: &Item, data: &'static ClassData, variant: &str) -> ItemWords {
        let mut lines = vec![prepare(UNREVEALED_NOTE).masked];
        let names = item.name.iter().chain(&item.base_type);
        lines.extend(names.map(|name| prepare(name).masked));
        let held = item.modifiers.iter().filter(|m| !m.unrevealed);
        lines.extend(held.flat_map(|m| m.lines.iter().map(|l| prepare_template(&l.template).0)));
        lines.extend(mod_lines(data, variant).map(|(_, line)| prepare_template(line).0));
        ItemWords {
            class: prepare(&class_name(&item.class)).masked,
            own: own_lines(item),
            lines: lines.into_iter().map(Counted::new).collect(),
        }
    }

    /// Whether a line could be the tooltip's own. How many numbers it has is
    /// not looked at, nor its tier: one read badly is the tooltip's all the
    /// same.
    fn explain(&self, raw: &str) -> bool {
        let line = prepare(raw);
        let alike = |want: &String| similarity(&line.masked, want) >= LINE_THRESHOLD;
        let own = &self.own;
        let counted = Counted::of(&line);
        header_of(&line).is_some()
            || is_requirement_line(raw)
            || starts_with_key(&line.masked, &self.class)
            || own.keys.iter().any(|k| starts_with_key(&line.masked, k))
            || own.templates.iter().any(|(template, _)| alike(template))
            || in_description(&line.masked, &own.description)
            || self
                .lines
                .iter()
                .any(|l| counted.alike(l, LINE_THRESHOLD).is_some())
    }
}

/// Every line of every modifier the variant can have, at any item level and
/// from any source, with its modifier's id.
fn mod_lines<'v>(
    data: &'static ClassData,
    variant: &'v str,
) -> impl Iterator<Item = (&'static String, &'static String)> + 'v {
    data.mods
        .iter()
        .filter(move |m| !m.tiers_on(variant).is_empty())
        .flat_map(|m| m.lines.iter().map(move |line| (&m.id, line)))
}

/// What can be said of the tooltip's line `at`, which is not accounted for. Of
/// the modifiers equally near one the item holds is named: the line is likely
/// that one's own, read badly.
fn unknown_line(
    tip: &TooltipBox,
    at: usize,
    data: &'static ClassData,
    variant: &str,
    known: &[Known],
) -> RefusalDetail {
    let line = prepare(&tip.lines[at].text);
    let words = Counted::of(&line);
    // The nearest so far: how alike of 100, whether held, how alike, its id.
    let mut nearest: Option<(u32, bool, f64, &String)> = None;
    for (id, l) in mod_lines(data, variant) {
        // One that rounds to less than the nearest so far need not be compared.
        let least = nearest.map_or(0.0, |(_, _, best, _)| best - 0.01);
        let template = Counted::new(prepare_template(l).0);
        let Some(score) = words.alike(&template, least.max(NEAREST)) else {
            continue;
        };
        let hundredths = (score * 100.0).round() as u32;
        let held = known.iter().any(|(held, _, _)| held == id);
        let nearer = nearest.is_none_or(|(best, best_held, best_score, _)| {
            let by_held = (hundredths, held).cmp(&(best, best_held));
            by_held.then(score.total_cmp(&best_score)).is_ge()
        });
        if nearer {
            nearest = Some((hundredths, held, score, id));
        }
    }
    let nearest = nearest.map(|(hundredths, _, _, id)| (id.clone(), hundredths));
    RefusalDetail::Line {
        line: at + 1,
        of: tip.lines.len(),
        gap: tip.gap_above(at).round() as u32,
        words: line.masked.split(' ').filter(|w| !w.is_empty()).count(),
        numbers: line.values.len(),
        nearest,
        alt: false,
    }
}

/// What the tooltip can be of, by what the step does with an unrevealed
/// modifier and by whether the tooltip shows the [`UNREVEALED_NOTE`].
#[derive(Clone, Copy)]
enum Expected {
    /// The item without an unrevealed modifier: any the lines read as.
    Plain,
    /// The item as it is, its unrevealed modifier waiting.
    Waiting,
    /// The item with its unrevealed modifier, at this place and on this
    /// side, revealed.
    Revealed(usize, Kind),
    /// The item with an unrevealed modifier more; with the side the step's
    /// omen names.
    Desecrated(Option<Kind>),
}

/// `None` when the item, or the tooltip, shows an unrevealed modifier the
/// step does not account for.
fn expected(item: &Item, step: UnrevealedChange, noted: bool) -> Option<Expected> {
    match step {
        UnrevealedChange::Reveals if item.has_unrevealed() => {
            let (at, side) = unrevealed_one(item)?;
            Some(if noted {
                Expected::Waiting
            } else {
                Expected::Revealed(at, side)
            })
        }
        UnrevealedChange::Leaves(omen) if noted && !item.has_desecrated() => {
            Some(Expected::Desecrated(omen))
        }
        _ => (!noted && !item.has_unrevealed()).then_some(Expected::Plain),
    }
}

/// Some reading has every modifier the item holds, as it holds it, and no
/// other, on an item of the read rarity. `unknown` refuses the modifier read
/// at a line.
fn all_as_held(
    readings: &[Reading],
    known: &[Known],
    same_rarity: bool,
    unknown: impl Fn(usize) -> Refusal,
) -> Result<(), Refusal> {
    if !same_rarity {
        return Err(Unreadable::Rarity.into());
    }
    let mut compared: Vec<_> = readings.iter().map(|r| differences(r, known)).collect();
    // The nearest to the item first.
    compared.sort_by_key(|(new, gone)| new.len() + gone.len());
    if compared
        .iter()
        .any(|(new, gone)| new.is_empty() && gone.is_empty())
    {
        return Ok(());
    }
    if let Some((_, gone)) = compared.iter().find(|(new, _)| new.is_empty()) {
        return Err(Refusal::held(Unreadable::MissingLine, gone[0]));
    }
    // Every reading has a modifier the item does not hold so: another value
    // of one it does, or one more.
    let (new, gone) = &compared[0];
    let new = &new[0].0;
    Err(match gone.iter().find(|(id, _, _)| *id == new.data.id) {
        Some(held) => Refusal::held(Unreadable::UnaccountedLine, held),
        None => unknown(new.at),
    })
}

/// The one reading with every modifier the item holds, as it holds it, and
/// exactly one more, on `side`, on an item of the read rarity; and that one.
/// `unknown` refuses the modifier read at a line.
fn one_more<'r>(
    readings: &'r [Reading],
    known: &[Known],
    side: Kind,
    same_rarity: bool,
    unknown: impl Fn(usize) -> Refusal,
) -> Result<(&'r Reading, &'r ReadMod), Refusal> {
    if !same_rarity {
        return Err(Unreadable::Rarity.into());
    }
    // For each reading in which no held modifier is missing, the new ones.
    let kept: Vec<(&Reading, Vec<&(ReadMod, bool)>)> = readings
        .iter()
        .filter_map(|r| match differences(r, known) {
            (new, gone) if gone.is_empty() => Some((r, new)),
            _ => None,
        })
        .collect();
    let fitting: Vec<(&Reading, &(ReadMod, bool))> = kept
        .iter()
        .filter_map(|(reading, new)| match new[..] {
            [one] if one.0.data.kind == side => Some((*reading, one)),
            _ => None,
        })
        .collect();
    match fitting[..] {
        [(_, (_, true))] => Err(Unreadable::AmbiguousTier.into()),
        [(reading, (new, false))] => Ok((reading, new)),
        [] => Err(match kept.iter().min_by_key(|(_, new)| new.len()) {
            None => {
                let gone = readings.iter().map(|r| differences(r, known).1);
                match gone.min_by_key(Vec::len) {
                    Some(gone) => Refusal::held(Unreadable::MissingLine, gone[0]),
                    None => Unreadable::MissingLine.into(),
                }
            }
            Some((_, new)) => match new.last() {
                None => Unreadable::NotEstablished.into(),
                Some((new, _)) => unknown(new.at),
            },
        }),
        _ => Err(Refusal::ambiguous(fitting.iter().map(|(r, _)| *r))),
    }
}

/// The reading's modifiers.
fn reads_of(reading: &Reading) -> Vec<ReadMod> {
    reading.iter().map(|(r, _)| r.clone()).collect()
}

/// The side of the unrevealed modifier a bone left on `item`, which it took
/// nothing from: the one the step's omen names, or without an omen the only
/// side with room. `None` when that does not tell it: both sides have room
/// and no omen names one, or the one named, or either, has none, so that the
/// bone must have replaced a modifier.
fn bone_side(item: &Item, omen: Option<Kind>) -> Option<Kind> {
    let limits = ch_data::item_affix_limits(item, &item.rarity)?;
    let held = |side: Kind| {
        item.modifiers
            .iter()
            .filter(|m| Kind::from_item(m.kind) == Some(side))
            .count()
    };
    let room = |side: Kind| {
        let most = match side {
            Kind::Prefix => limits.prefixes,
            Kind::Suffix => limits.suffixes,
        };
        held(side) < most
    };
    match omen {
        Some(side) => room(side).then_some(side),
        None => match (room(Kind::Prefix), room(Kind::Suffix)) {
            (true, false) => Some(Kind::Prefix),
            (false, true) => Some(Kind::Suffix),
            _ => None,
        },
    }
}

/// Whether a modifier of several lines may be on the item ([`candidates`], at
/// a tier the item's level reaches) two of whose line templates are carried by
/// two different read modifiers, both other than it: the plain `#% increased
/// Physical Damage` and the plain Accuracy prefix, where the Physical Damage
/// and Accuracy hybrid exists.
/// Only when at least one of the two is a modifier (id, tier and values) that
/// `known`, the item before the step, does not hold: a pair it already held
/// with the same values cannot hide a hybrid summed into either line, while
/// the same ids and tiers with other values can (a sum that stays in the
/// plain modifier's tier), and a reroll of a held pair is refused with it.
///
/// A pair one of whose carriers is held with the same values is read as it
/// is too when no tier of the hybrid holds that carrier's values on its line
/// and none of the hybrid's ranges on that line reaches zero: an unchanged
/// line cannot hide the hybrid's non-zero value summed into it, nor be the
/// hybrid's own line alone. So a desecration revealed as plain `+# to maximum
/// Life` beside a held 105% `increased Armour` (the body-armour hybrid's
/// Armour tops at 42%) reads, while a held 40% beside it does not.
///
/// With `removed_nothing` it reads too: the step can remove no modifier, and
/// every one `known` holds is among `reads` with its tier and values. The
/// held carrier is then still there, so its line is not the hybrid's own, and
/// a sum would have changed it: only a hybrid that may add zero to that line
/// can hide. The owner's helmet (2026-12-27): 42% increased Armour and Evasion
/// held in one hybrid, plain Mana revealed, and a hybrid of those two lines.
/// This takes the tooltip to show a shared line as one sum, which is not
/// established. If it shows two lines, both are read and the hybrid with them,
/// unless OCR loses the hybrid's line beside the held one: its other line then
/// reads as the plain modifier.
///
/// The answer names the hybrid and the two carriers.
fn splits_a_hybrid(
    reads: &[ReadMod],
    known: &[Known],
    removed_nothing: bool,
    candidates: &[Candidate],
) -> Option<RefusalDetail> {
    let held = |n: usize| known.iter().any(|k| is_held(&reads[n], k));
    let carriers = |hybrid: &DataMod, line: &String| -> Vec<usize> {
        reads
            .iter()
            .enumerate()
            .filter(|(_, r)| r.data.id != hybrid.id && r.data.lines.contains(line))
            .map(|(n, _)| n)
            .collect()
    };
    candidates
        .iter()
        .filter(|c| c.stands && !c.reached.is_empty() && c.data.lines.len() > 1)
        .find_map(|c| {
            let hybrid = c.data;
            // A held carrier of the hybrid's line `k` whose unchanged values
            // neither a sum with the hybrid nor the hybrid alone can make.
            let ruled_out = |n: usize, k: usize| {
                let r = &reads[n];
                let Some(at) = r.data.lines.iter().position(|l| *l == hybrid.lines[k]) else {
                    return false;
                };
                let read = line_values(&r.data.lines, &r.values, at);
                held(n)
                    && !read.is_empty()
                    && c.reached.iter().all(|t| {
                        let ranges = line_values(&hybrid.lines, &t.values, k);
                        let zero = vec![0.0; ranges.len()];
                        ranges.len() == read.len()
                            && (removed_nothing || !ranges_hold(ranges, read))
                            && !ranges_hold(ranges, &zero)
                    })
            };
            let by_line: Vec<Vec<usize>> = hybrid
                .lines
                .iter()
                .map(|line| carriers(hybrid, line))
                .collect();
            let hides = |i: usize, x: usize, j: usize, y: usize| {
                x != y && !(held(x) && held(y)) && !ruled_out(x, i) && !ruled_out(y, j)
            };
            let (x, y) = by_line.iter().enumerate().find_map(|(i, a)| {
                by_line.iter().enumerate().skip(i + 1).find_map(|(j, b)| {
                    a.iter().find_map(|&x| {
                        let y = b.iter().find(|&&y| hides(i, x, j, y))?;
                        Some((x, *y))
                    })
                })
            })?;
            Some(RefusalDetail::Hybrid {
                hybrid: hybrid.id.clone(),
                carriers: [x, y].map(|n| reads[n].data.id.clone()),
            })
        })
}

/// The part of a modifier's values (one per `#`, across its lines in order)
/// that line `k` of `lines` carries; empty when the counts disagree.
fn line_values<'a, T>(lines: &[String], values: &'a [T], k: usize) -> &'a [T] {
    let count = |l: &String| l.matches('#').count();
    let start: usize = lines[..k].iter().map(count).sum();
    let end = start + count(&lines[k]);
    values.get(start..end).unwrap_or(&[])
}

/// Every value lies within its range (either bound order).
pub(crate) fn ranges_hold(ranges: &[[f64; 2]], values: &[f64]) -> bool {
    const EPSILON: f64 = 1e-6;
    ranges.len() == values.len()
        && ranges.iter().zip(values).all(|([a, b], v)| {
            let (lo, hi) = if a <= b { (*a, *b) } else { (*b, *a) };
            *v >= lo - EPSILON && *v <= hi + EPSILON
        })
}

/// The first two of the item's prefixes and suffixes that carry the same line
/// template, by their data ids.
fn shared_line(item: &Item) -> Option<RefusalDetail> {
    let joined = ch_data::join(item).mods;
    let explicit: Vec<(&String, &Modifier)> = joined
        .iter()
        .filter_map(|m| Some((&m.matched()?.mod_id, &item.modifiers[m.index])))
        .collect();
    explicit.iter().enumerate().find_map(|(i, (id, a))| {
        let shares = |b: &Modifier| {
            let mut lines = a.lines.iter();
            lines.any(|la| b.lines.iter().any(|lb| la.template == lb.template))
        };
        let (other, _) = explicit[i + 1..].iter().find(|(_, b)| shares(b))?;
        Some(RefusalDetail::SharedLine([
            id.to_string(),
            other.to_string(),
        ]))
    })
}

/// Whether a box's name lines carry the base type: a normal item's line is
/// it, a magic item's one line contains it, a rare's second line is it.
fn carries(tip: &TooltipBox, base: &str) -> bool {
    tip.name_lines.iter().any(|l| {
        let line = prepare(&l.text).masked;
        qt_screen::fuzzy_score(base, &line) >= LINE_THRESHOLD
    })
}

/// The rarity the name lines' colour says, when the number of name lines
/// agrees with it.
fn read_rarity(tip: &TooltipBox) -> Result<Rarity, Unreadable> {
    let lines = tip.name_lines.len();
    match &tip.rarity {
        Some(r @ (Rarity::Normal | Rarity::Magic)) if lines == 1 => Ok(r.clone()),
        Some(Rarity::Rare) if lines == 2 => Ok(Rarity::Rare),
        _ => Err(Unreadable::Rarity),
    }
}

/// An advanced-form header read off one line.
#[derive(Clone, Debug, PartialEq)]
struct Header {
    /// The side, for a prefix or suffix header; `None` for an implicit,
    /// rune, enchant or corruption one.
    side: Option<Kind>,
    /// The quoted affix name, masked.
    name: Option<String>,
    tier: Option<u32>,
    desecrated: bool,
    not_established: bool,
}

/// The words a header may start with before `Modifier`.
const HEADER_WORDS: &[&str] = &[
    "prefix",
    "suffix",
    "implicit",
    "rune",
    "enchant",
    "desecrated",
    "fractured",
    "unrevealed",
    "crafted",
    "corruption",
];

fn word_is(word: &str, want: &str) -> bool {
    similarity(word, want) >= LINE_THRESHOLD
}

fn header_of(line: &Prepared) -> Option<Header> {
    let words: Vec<&str> = line.masked.split(' ').collect();
    if words.len() >= 2 && word_is(words[0], "corruption") && word_is(words[1], "enhancement") {
        return Some(Header {
            side: None,
            name: None,
            tier: None,
            desecrated: false,
            not_established: false,
        });
    }
    let at = words
        .iter()
        .take(4)
        .position(|w| word_is(w, "modifier"))
        .filter(|&at| at >= 1)?;
    let lead = &words[..at];
    let is = |want: &str| lead.iter().any(|w| word_is(w, want));
    if !lead
        .iter()
        .all(|w| HEADER_WORDS.iter().any(|h| word_is(w, h)))
    {
        return None;
    }
    let side = if is("prefix") {
        Some(Kind::Prefix)
    } else if is("suffix") {
        Some(Kind::Suffix)
    } else {
        None
    };
    let after = &words[at + 1..];
    let tier_at = after.iter().position(|w| word_is(w, "tier"));
    let name = after[..tier_at.unwrap_or(after.len())].join(" ");
    let tier = tier_at
        .is_some()
        .then(|| line.values.first().copied())
        .flatten()
        .filter(|v| *v >= 1.0 && v.fract() == 0.0)
        .map(|v| v as u32);
    Some(Header {
        side,
        name: (side.is_some() && !name.is_empty()).then_some(name),
        tier,
        desecrated: is("desecrated"),
        not_established: is("unrevealed") || is("fractured"),
    })
}

/// A non-explicit line of the item: a keyed line (`Requires`, `Item
/// Level`, a property), a whole template line, or a piece of the description.
/// The class line is told apart ([`is_class_line`]).
struct Own {
    keys: Vec<String>,
    /// Masked templates, with whether each must be found (implicit lines).
    templates: Vec<(String, bool)>,
    /// The description's lines, masked: the tooltip wraps them.
    description: Vec<String>,
}

/// The item class as the tooltip names it under the name lines, one item of
/// it (`Amulet`, `Quarterstaff`, `Two Hand Mace` in the shots; the others by
/// the same rule; what the tooltip writes for the seven classes new in patch
/// 1.0 is not established). The Alt-held form writes `Amulet: Item Level 12`.
fn class_name(class: &ItemClass) -> String {
    let one = match class {
        ItemClass::BodyArmours => "Body Armour",
        ItemClass::Helmets => "Helmet",
        ItemClass::Quivers => "Quiver",
        ItemClass::TowerShields => "Tower Shield",
        ItemClass::CrestShields => "Crest Shield",
        ItemClass::Targes => "Targe",
        ItemClass::Bucklers => "Buckler",
        ItemClass::Foci => "Focus",
        ItemClass::Wands => "Wand",
        ItemClass::OneHandMaces => "One Hand Mace",
        ItemClass::OneHandSwords => "One Hand Sword",
        ItemClass::Daggers => "Dagger",
        ItemClass::Sceptres => "Sceptre",
        ItemClass::Spears => "Spear",
        ItemClass::Bows => "Bow",
        ItemClass::Staves => "Staff",
        ItemClass::TwoHandMaces => "Two Hand Mace",
        ItemClass::TwoHandSwords => "Two Hand Sword",
        ItemClass::Quarterstaves => "Quarterstaff",
        ItemClass::Crossbows => "Crossbow",
        ItemClass::Talismans => "Talisman",
        ItemClass::Traps => "Trap",
        ItemClass::Jewels => "Jewel",
        ItemClass::Belts => "Belt",
        ItemClass::Amulets => "Amulet",
        ItemClass::Rings => "Ring",
        ItemClass::Gloves | ItemClass::Boots => class.as_str(),
        ItemClass::Other(text) => text.strip_suffix('s').unwrap_or(text),
    };
    one.to_string()
}

/// Whether the line is one of the [`INTERFACE_STRINGS`], after its
/// [`KEY_CAPS`].
fn is_interface(line: &str) -> bool {
    let words: Vec<&str> = line
        .split(' ')
        .skip_while(|w| KEY_CAPS.iter().any(|k| word_is(w, &k.to_lowercase())))
        .collect();
    let compact = words.concat();
    !compact.is_empty()
        && INTERFACE_STRINGS.iter().any(|s| {
            let want = prepare(s).masked.replace(' ', "");
            similarity(&compact, &want) >= INTERFACE_THRESHOLD
        })
}

/// Two interface strings with their spaces taken out are alike at this.
/// Pinned by the tests: `prtcecheck` against `pricecheck` scores 0.9.
const INTERFACE_THRESHOLD: f64 = 0.8;

fn own_lines(item: &Item) -> Own {
    let mut keys = Vec::new();
    let mut key = |k: &str| keys.push(prepare(k).masked);
    if item.requirements.is_some() {
        for k in ["Requires", "Requirements", "Level", "Str", "Dex", "Int"] {
            key(k);
        }
    }
    if item.item_level.is_some() {
        key("Item Level");
    }
    // Whether or not the item had them when it was grabbed: a player may add
    // quality or a socket during the craft, neither changes an explicit
    // modifier, and no modifier's line starts with either word.
    key("Quality");
    key("Sockets");
    for p in &item.properties {
        key(&p.name);
    }
    let mut templates = Vec::new();
    for m in &item.modifiers {
        let required = m.kind == ModKind::Implicit;
        if matches!(m.kind, ModKind::Prefix | ModKind::Suffix) {
            continue;
        }
        for l in &m.lines {
            templates.push((prepare_template(&l.template).0, required));
        }
    }
    let description = item
        .description
        .iter()
        .map(|l| prepare(&l.text).masked)
        .collect();
    for (flag, on) in [
        ("Corrupted", item.corrupted),
        ("Mirrored", item.mirrored),
        ("Unidentified", item.unidentified),
    ] {
        if on {
            templates.push((prepare(flag).masked, false));
        }
    }
    Own {
        keys,
        templates,
        description,
    }
}

/// Whether the line is a piece of one of the description's lines.
fn in_description(line: &str, description: &[String]) -> bool {
    line.chars().count() >= MIN_DESCRIPTION_PIECE
        && description
            .iter()
            .any(|d| qt_screen::fuzzy_score(line, d) >= LINE_THRESHOLD)
}

/// Whether the line, as OCR read it, is the requirement line by what follows
/// its colon: `Level` and its value, then only attributes and their values
/// (`Requires: Level 55, 40 Str`). The word before the colon is not looked
/// at: over a busy scene OCR may split and mangle it (shot 13, 2026-10-29,
/// read `Requires` as two broken words) while the rest reads intact.
fn is_requirement_line(text: &str) -> bool {
    let Some((_, after)) = text.rsplit_once(':') else {
        return false;
    };
    let after = prepare(after);
    let words: Vec<&str> = after.masked.split(' ').filter(|w| !w.is_empty()).collect();
    let Some((first, attributes)) = words.split_first() else {
        return false;
    };
    word_is(first, "level")
        && attributes
            .iter()
            .all(|w| ["str", "dex", "int"].iter().any(|a| word_is(w, a)))
        && after.values.len() == words.len()
}

/// Whether the line is the class line: the class's name alone, or with the item
/// level after it ([`is_alt_class_line`]). Not every line that starts with the
/// name: `Bow Attacks have ...` is a bow's modifier.
fn is_class_line(line: &Prepared, class: &str) -> bool {
    (line.values.is_empty() && similarity(&line.masked, class) >= LINE_THRESHOLD)
        || is_alt_class_line(line, class)
}

/// Whether the line is the class line of a tooltip with Alt held, which names
/// the item level beside the class (`Amulet: Item Level 12`). The plain form
/// names it nowhere.
fn is_alt_class_line(line: &Prepared, class: &str) -> bool {
    similarity(&line.masked, &format!("{class} item level")) >= LINE_THRESHOLD
}

/// Whether the line has the words of a modifier of the variant, whatever
/// numbers OCR read of it.
fn is_of_a_mod(line: &Counted, data: &'static ClassData, variant: &str) -> bool {
    mod_lines(data, variant).any(|(_, words)| {
        let words = Counted::new(prepare_template(words).0);
        line.alike(&words, LINE_THRESHOLD).is_some()
    })
}

/// Whether the line, the first under the name lines, is the class line
/// `class` with its end lost: a beginning of it of [`MIN_CLASS_LETTERS`]
/// letters or more, and no number.
fn is_short_class_line(line: &Prepared, class: &str) -> bool {
    line.values.is_empty()
        && line.masked.chars().filter(|c| c.is_alphabetic()).count() >= MIN_CLASS_LETTERS
        && class.starts_with(&line.masked)
}

/// Whether the line's first words are `key`.
fn starts_with_key(line: &str, key: &str) -> bool {
    let n = key.split(' ').count();
    let head: Vec<&str> = line.split(' ').take(n).collect();
    head.len() == n && similarity(&head.join(" "), key) >= LINE_THRESHOLD
}

/// One explicit modifier as read.
#[derive(Clone, Debug)]
struct ReadMod {
    /// The line it starts at.
    at: usize,
    data: &'static DataMod,
    tier: &'static Tier,
    values: Vec<f64>,
    desecrated: bool,
}

/// A modifier that may start at a line: its data, its line count, its
/// values, and every tier it has on the variant.
struct Span {
    data: &'static DataMod,
    len: usize,
    values: Vec<f64>,
    tiers: Vec<&'static Tier>,
    /// [`Candidate::stands`].
    stands: bool,
}

/// One of the item's explicit modifiers as the data joins it: its id, its
/// tier and its values.
type Known = (String, u32, Vec<f64>);

/// The read modifier is the held one: its id, its tier and its values.
fn is_held(read: &ReadMod, (id, tier, values): &Known) -> bool {
    *id == read.data.id && *tier == read.tier.tier && same_values(values, &read.values)
}

/// The item's explicit modifiers the data joins, as [`Known`].
fn known_mods(item: &Item) -> Vec<Known> {
    ch_data::join(item)
        .mods
        .iter()
        .filter_map(|m| {
            let found = m.matched()?;
            let values = item.modifiers[m.index]
                .lines
                .iter()
                .flat_map(|l| l.values.iter().map(|v| v.value))
                .collect();
            Some((found.mod_id.clone(), found.tier, values))
        })
        .collect()
}

/// The tier a span reads as under `header`: by the header's affix name, else
/// its tier number; else, when the item has a modifier of the same id with
/// the same values, that modifier's tier (the modifier is unchanged), even
/// when the values lie outside that tier's range: an item that rolled before
/// 1.0 moved the tiers keeps its rolls (shots 08 and 13); else
/// the one tier whose ranges hold the values. Every tier on the variant
/// counts, whatever its item level: an item can carry a tier above the one
/// its item level allows (shot 03, 2026-10-29: `Gleaming`, item level 46 in
/// the data, on an item of level 43), and the plain form cannot tell
/// overlapping tiers apart. `Err` when several fit, `Ok(None)` when none
/// does.
fn tier_of(
    span: &Span,
    header: Option<&Header>,
    known: &[Known],
) -> Result<Option<&'static Tier>, ()> {
    let fitting: Vec<&'static Tier> = span
        .tiers
        .iter()
        .copied()
        .filter(|t| holds(t, &span.values))
        .collect();
    if let Some(h) = header {
        if let Some(name) = &h.name {
            let named: Vec<&'static Tier> = fitting
                .iter()
                .copied()
                .filter(|t| similarity(&prepare(&t.name).masked, name) >= LINE_THRESHOLD)
                .collect();
            if let [one] = named.as_slice() {
                return Ok(Some(one));
            }
        }
        if let Some(n) = h.tier {
            return Ok(fitting.iter().copied().find(|t| t.tier == n));
        }
    }
    let same = known
        .iter()
        .find(|(id, _, values)| *id == span.data.id && same_values(values, &span.values));
    if let Some((_, n, _)) = same {
        if let Some(t) = span.tiers.iter().copied().find(|t| t.tier == *n) {
            return Ok(Some(t));
        }
    }
    match fitting.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        _ => Err(()),
    }
}

/// The same values, in the same order.
fn same_values(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1e-6)
}

/// Every value lies within its tier's range (either bound order).
fn holds(t: &Tier, values: &[f64]) -> bool {
    const EPSILON: f64 = 1e-6;
    t.values.len() == values.len()
        && t.values.iter().zip(values).all(|([a, b], v)| {
            let (lo, hi) = if a <= b { (*a, *b) } else { (*b, *a) };
            *v >= lo - EPSILON && *v <= hi + EPSILON
        })
}

/// One reading of the lines: each modifier, and whether its tier was
/// ambiguous.
type Reading = Vec<(ReadMod, bool)>;

/// A modifier whose words a line of the tooltip may have.
struct Candidate {
    data: &'static DataMod,
    /// Every tier it has on the variant.
    tiers: Vec<&'static Tier>,
    /// Those the item's level reaches; all of one only an essence adds.
    reached: Vec<&'static Tier>,
    /// It may be on the item. The words of one that may not still count: a line
    /// nearest to it is not read as another that it resembles.
    stands: bool,
}

/// Whether the step can land a modifier only an essence, an alloy or a liquid
/// emotion adds ([`Section::Essence`]): each of those takes one off for it.
fn lands_essence_only(step: StepChange) -> bool {
    step.essence && step.most.is_some_and(|m| m.adds > 0 && m.removes > 0)
}

/// The modifiers a line may be of: every one the item level reaches, ordinary
/// or desecrated, the ones only an essence or an alloy adds, and whatever the
/// item holds. One only an essence adds may be on the item when the item holds
/// it, with whatever values, or when the step can land it.
fn candidates(
    data: &'static ClassData,
    variant: &str,
    item_level: u32,
    known: &[Known],
    step: StepChange,
) -> Vec<Candidate> {
    let lands = lands_essence_only(step);
    let of = |m: &'static DataMod| {
        let tiers: Vec<&Tier> = m.tiers_on(variant).iter().collect();
        let only = m.section == Section::Essence;
        let reached = tiers.iter().copied();
        let reached = reached.filter(|t| only || t.ilvl <= item_level).collect();
        let held = known.iter().any(|(id, _, _)| *id == m.id);
        Candidate {
            data: m,
            tiers,
            reached,
            stands: !only || held || lands,
        }
    };
    let all = data.mods.iter().map(|m| (of(m), m));
    let may = |c: &Candidate, id: &String| {
        !c.reached.is_empty() || (!c.tiers.is_empty() && known.iter().any(|k| k.0 == *id))
    };
    all.filter(|(c, m)| may(c, &m.id)).map(|(c, _)| c).collect()
}

/// A masked text and how often it has each letter, so that most of the class's
/// lines are ruled out for a line of the tooltip without comparing them.
struct Counted {
    text: String,
    /// `a` to `z`, then every other character.
    letters: [u16; 27],
    len: u16,
}

impl Counted {
    fn of(line: &Prepared) -> Counted {
        Counted::new(line.masked.clone())
    }

    fn new(text: String) -> Counted {
        let (mut letters, mut len) = ([0; 27], 0);
        for c in text.chars() {
            let at = match c {
                'a'..='z' => c as usize - 'a' as usize,
                _ => 26,
            };
            letters[at] += 1;
            len += 1;
        }
        Counted { text, letters, len }
    }

    /// The [`similarity`] of the two when it is `least` or more. It is twice the
    /// characters two texts match on, of the characters of both, so it is never
    /// more than the letters they share allow against the longer one.
    fn alike(&self, other: &Counted, least: f64) -> Option<f64> {
        let pairs = self.letters.iter().zip(&other.letters);
        let shared: u16 = pairs.map(|(a, b)| a.min(b)).sum();
        let longer = f64::from(self.len.max(other.len));
        if f64::from(shared) * (2.0 - least) < least * longer - 1e-6 {
            return None;
        }
        Some(similarity(&self.text, &other.text)).filter(|score| *score >= least)
    }
}

/// One way of reading every line, as it is built.
#[derive(Clone)]
struct Walk {
    mods: Reading,
    used: Vec<bool>,
}

struct Search<'a> {
    lines: &'a [Prepared],
    headers: &'a [Option<Header>],
    /// For each line, whether it is accounted for before the walk: the class
    /// line, the item's requirement line ([`is_requirement_line`]) and the
    /// [`UNREVEALED_NOTE`].
    accounted: &'a [bool],
    own: Own,
    /// For each line, the modifiers that may start there.
    spans: Vec<Vec<Span>>,
    /// The item's explicit modifiers, for [`tier_of`].
    known: &'a [Known],
    readings: Vec<Reading>,
    /// The furthest line nothing accounted for.
    stuck: usize,
    missing: bool,
    overflow: bool,
}

/// Why no reading was found.
enum Unread {
    /// Nothing accounts for this line.
    Line(usize),
    /// An implicit line of the item was not read.
    Implicit,
    /// There are more than [`MAX_READINGS`]: these, and maybe more.
    TooMany(Vec<Reading>),
}

/// The readings that account for all the lines, never none, without those in
/// which more happened to the item than in another ([`least_changed`]): one that
/// has it as the craft holds it is the only one.
fn read_mods(
    lines: &[Prepared],
    words: &[Counted],
    headers: &[Option<Header>],
    accounted: &[bool],
    item: &Item,
    candidates: &[Candidate],
    known: &[Known],
) -> Result<Vec<Reading>, Unread> {
    // Each candidate with its lines' masked templates and value counts.
    let templates: Vec<(&Candidate, Vec<(Counted, usize)>)> = candidates
        .iter()
        .map(|c| {
            let masked = c.data.lines.iter().map(|l| {
                let (text, n) = prepare_template(l);
                (Counted::new(text), n)
            });
            (c, masked.collect())
        })
        .collect();
    let spans = (0..lines.len())
        .map(|i| {
            // The lines a template would take from here, when each has as many
            // values as the template's.
            let taken = |masked: &[(Counted, usize)]| {
                let rest = lines.get(i..i + masked.len())?;
                let same = |(line, (_, n)): (&Prepared, &(Counted, usize))| line.values.len() == *n;
                rest.iter().zip(masked).all(same).then_some(rest)
            };
            // Beside a template read exactly the ones less alike than
            // `BEST_MARGIN` go below: they need no comparing.
            let exact: Vec<usize> = templates
                .iter()
                .filter(|(_, masked)| {
                    let mut pairs = words[i..].iter().zip(masked);
                    taken(masked).is_some() && pairs.all(|(line, (t, _))| line.text == t.text)
                })
                .map(|(_, masked)| masked.len())
                .collect();
            let scored: Vec<(f64, Span)> = templates
                .iter()
                .filter_map(|(candidate, masked)| {
                    let rest = taken(masked)?;
                    let least = match exact.contains(&masked.len()) {
                        true => 1.0 - BEST_MARGIN,
                        false => LINE_THRESHOLD,
                    };
                    let mut score = 1.0_f64;
                    for (line, (template, _)) in words[i..].iter().zip(masked) {
                        score = score.min(line.alike(template, least)?);
                    }
                    let span = Span {
                        data: candidate.data,
                        len: masked.len(),
                        values: rest.iter().flat_map(|l| l.values.clone()).collect(),
                        tiers: candidate.tiers.clone(),
                        stands: candidate.stands,
                    };
                    Some((score, span))
                })
                .collect();
            // Of the templates of one length, only those as alike as the
            // best: `Adds # to # Physical Damage` read exactly is not also
            // `Adds # to # Cold Damage`, which shares all but one word.
            let best = |len: usize| {
                scored
                    .iter()
                    .filter(|(_, s)| s.len == len)
                    .map(|(score, _)| *score)
                    .fold(0.0, f64::max)
            };
            let bests: Vec<(usize, f64)> =
                scored.iter().map(|(_, s)| (s.len, best(s.len))).collect();
            scored
                .into_iter()
                .zip(bests)
                .filter(|((score, _), (_, best))| *score >= best - BEST_MARGIN)
                .map(|((_, span), _)| span)
                .filter(|span| span.stands)
                .collect()
        })
        .collect();
    let own = own_lines(item);
    let used = vec![false; own.templates.len()];
    let mut search = Search {
        lines,
        headers,
        accounted,
        own,
        spans,
        known,
        readings: Vec::new(),
        stuck: 0,
        missing: false,
        overflow: false,
    };
    search.walk(
        0,
        None,
        Walk {
            mods: Vec::new(),
            used,
        },
    );

    let as_held = |reading: &Reading| {
        let (new, gone) = differences(reading, known);
        new.is_empty() && gone.is_empty()
    };
    if search.overflow && !search.readings.iter().any(as_held) {
        return Err(Unread::TooMany(search.readings));
    }
    if search.readings.is_empty() {
        return Err(if search.missing {
            Unread::Implicit
        } else {
            Unread::Line(search.stuck)
        });
    }
    // The same modifiers given to other lines are one reading.
    let mut distinct: BTreeMap<Vec<ReadKey>, Reading> = BTreeMap::new();
    for reading in search.readings {
        let mut key: Vec<ReadKey> = reading.iter().map(read_key).collect();
        key.sort();
        distinct.entry(key).or_insert(reading);
    }
    Ok(least_changed(distinct.into_values().collect(), known))
}

/// What two read modifiers are the same by: the id, the tier (none while
/// several fit) and the values' bits.
type ReadKey = (String, Option<u32>, Vec<u64>);

fn read_key((read, open): &(ReadMod, bool)) -> ReadKey {
    let values = read.values.iter().map(|v| v.to_bits()).collect();
    let tier = (!open).then_some(read.tier.tier);
    (read.data.id.clone(), tier, values)
}

/// The readings without those in which everything happened to the item that
/// happened in another one, and more: a modifier read as its twin of the other
/// side, or a held hybrid as the two plain modifiers of its lines, when the held
/// one explains the same lines. That would take a step that removes the one and
/// lands the other on its very value, which reads as the item unchanged.
fn least_changed(readings: Vec<Reading>, known: &[Known]) -> Vec<Reading> {
    let changes: Vec<(Vec<ReadKey>, Vec<*const Known>)> = readings
        .iter()
        .map(|reading| {
            let (new, gone) = differences(reading, known);
            let gone = gone.into_iter().map(std::ptr::from_ref);
            (new.into_iter().map(read_key).collect(), gone.collect())
        })
        .collect();
    let count = |n: usize| changes[n].0.len() + changes[n].1.len();
    let among = |a: usize, b: usize| {
        let mut left = changes[b].0.clone();
        let take = |new: &ReadKey| match left.iter().position(|l| l == new) {
            Some(at) => {
                left.remove(at);
                true
            }
            None => false,
        };
        changes[a].0.iter().all(take) && changes[a].1.iter().all(|g| changes[b].1.contains(g))
    };
    let less = |n: usize| (0..changes.len()).any(|o| count(o) < count(n) && among(o, n));
    let keep: Vec<bool> = (0..changes.len()).map(|n| !less(n)).collect();
    let mut keep = keep.into_iter();
    let mut readings = readings;
    readings.retain(|_| keep.next().unwrap_or(true));
    readings
}

/// The one reading of several: the only one that can be of the item after the
/// step ([`can_be`]). A reading alone is not held to it.
fn one_reading<'r>(
    readings: &'r [Reading],
    known: &[Known],
    limits: Option<AffixLimits>,
    step: StepChange,
) -> Result<&'r Reading, Refusal> {
    let mut fitting: Vec<&Reading> = readings.iter().collect();
    if readings.len() > 1 {
        fitting.retain(|reading| can_be(reading, known, limits, step));
    }
    match fitting[..] {
        [one] if one.iter().any(|(_, ambiguous)| *ambiguous) => {
            Err(Unreadable::AmbiguousTier.into())
        }
        [one] => Ok(one),
        [] => Err(Refusal::ambiguous(readings)),
        _ => Err(Refusal::ambiguous(fitting)),
    }
}

/// Whether the item can be as read after the step: with no more on a side than
/// `limits`, no new modifier of a family another one of it has, and, when the
/// step has a bound, no more changes than it can make and no new modifier it
/// cannot add: one only a desecration adds, or one only an essence does where
/// the step is none that lands it.
fn can_be(
    reading: &Reading,
    known: &[Known],
    limits: Option<AffixLimits>,
    step: StepChange,
) -> bool {
    let (new, gone) = differences(reading, known);
    let on = |side: Kind| reading.iter().filter(|(r, _)| r.data.kind == side).count();
    let has_room = limits.is_none_or(|most| {
        [Kind::Prefix, Kind::Suffix]
            .iter()
            .all(|side| on(*side) <= most.on(*side))
    });
    let clashes = |one: &(ReadMod, bool)| {
        let others = reading.iter().filter(|other| !std::ptr::eq(*other, one));
        others
            .into_iter()
            .any(|(r, _)| r.data.shares_family(&one.0.data.family))
    };
    let addable = |(read, _): &(ReadMod, bool)| match read.data.section {
        Section::Normal => true,
        Section::Desecrated => false,
        Section::Essence => lands_essence_only(step),
    };
    let by_the_step = step.most.is_none_or(|most| {
        new.len() <= most.adds && gone.len() <= most.removes && new.iter().all(|n| addable(n))
    });
    has_room && by_the_step && !new.iter().any(|n| clashes(n))
}

/// How `reading` differs from `known`, the item before the step, a modifier
/// being the same with its id, tier and values: the ones only the reading
/// has, and the ones only the item has.
fn differences<'r, 'k>(
    reading: &'r Reading,
    known: &'k [Known],
) -> (Vec<&'r (ReadMod, bool)>, Vec<&'k Known>) {
    let mut gone: Vec<&Known> = known.iter().collect();
    let mut new = Vec::new();
    for read in reading {
        match gone.iter().position(|held| is_held(&read.0, held)) {
            Some(at) => {
                gone.remove(at);
            }
            None => new.push(read),
        }
    }
    (new, gone)
}

impl Search<'_> {
    fn walk(&mut self, i: usize, pending: Option<&Header>, walk: Walk) {
        if self.overflow {
            return;
        }
        if i == self.lines.len() {
            // A header with nothing under it: the last line is the one nobody
            // knows.
            if pending.is_some_and(|h| h.side.is_some()) {
                self.stuck = self.stuck.max(i - 1);
                return;
            }
            let all_found = self
                .own
                .templates
                .iter()
                .zip(&walk.used)
                .all(|((_, required), used)| !required || *used);
            if !all_found {
                self.missing = true;
                return;
            }
            self.readings.push(walk.mods);
            if self.readings.len() > MAX_READINGS {
                self.overflow = true;
            }
            return;
        }
        let (lines, headers) = (self.lines, self.headers);
        let line = &lines[i];
        let explicit_pending = pending.filter(|h| h.side.is_some());

        // A header after an explicit header with nothing under it accounts
        // for nothing.
        if let Some(header) = &headers[i] {
            if explicit_pending.is_none() {
                self.walk(i + 1, Some(header), walk);
            } else {
                self.stuck = self.stuck.max(i);
            }
            return;
        }

        if explicit_pending.is_none() {
            // The item's own lines first, each template line once.
            let unused = self
                .own
                .templates
                .iter()
                .enumerate()
                .find(|(n, (t, _))| !walk.used[*n] && similarity(&line.masked, t) >= LINE_THRESHOLD)
                .map(|(n, _)| n);
            if let Some(n) = unused {
                let mut next = walk;
                next.used[n] = true;
                self.walk(i + 1, None, next);
                return;
            }
            if self
                .own
                .keys
                .iter()
                .any(|k| starts_with_key(&line.masked, k))
                || self.accounted[i]
                || in_description(&line.masked, &self.own.description)
                || is_interface(&line.masked)
            {
                self.walk(i + 1, None, walk);
                return;
            }
        }

        let header = explicit_pending;
        let mut options = Vec::new();
        for span in &self.spans[i] {
            if header.is_some_and(|h| h.side != Some(span.data.kind)) {
                continue;
            }
            let (tier, ambiguous) = match tier_of(span, header, self.known) {
                Ok(Some(t)) => (t, false),
                Ok(None) => continue,
                Err(()) => (span.tiers[0], true),
            };
            let desecrated =
                header.is_some_and(|h| h.desecrated) || span.data.section == Section::Desecrated;
            options.push((
                span.len,
                ReadMod {
                    at: i,
                    data: span.data,
                    tier,
                    values: span.values.clone(),
                    desecrated,
                },
                ambiguous,
            ));
        }
        if options.is_empty() {
            self.stuck = self.stuck.max(i);
        }
        // The held ones first: the item as held is among the first readings.
        options.sort_by_key(|(_, read, _)| !self.known.iter().any(|held| is_held(read, held)));
        for (len, read, ambiguous) in options {
            let mut next = walk.clone();
            next.mods.push((read, ambiguous));
            self.walk(i + len, None, next);
        }
    }
}

/// The step's item with the read rarity and explicit modifiers: each built
/// from its data template and the read values, with its tier's name and
/// number, the tags and fractured and desecrated marks of the item's
/// modifier with the same id; but one an essence's step `landed` is a new one,
/// marked crafted as its copy's header marks it. Every other field is the
/// item's.
fn read_item(
    item: &Item,
    rarity: Rarity,
    reads: &[ReadMod],
    landed: impl Fn(&ReadMod) -> bool,
) -> Item {
    let joined = ch_data::join(item);
    let same_id = |id: &str| -> Option<&Modifier> {
        joined
            .mods
            .iter()
            .find(|m| m.matched().is_some_and(|found| found.mod_id == id))
            .map(|m| &item.modifiers[m.index])
    };
    let built: Vec<Modifier> = reads
        .iter()
        .map(|r| {
            let landed = landed(r);
            let before = same_id(&r.data.id).filter(|_| !landed);
            Modifier {
                tags: before.map(|m| m.tags.clone()).unwrap_or_default(),
                fractured: before.is_some_and(|m| m.fractured),
                desecrated: before.map_or(r.desecrated, |m| m.desecrated),
                crafted: landed || before.is_some_and(|m| m.crafted),
                ..built_modifier(r.data, r.tier, &r.values)
            }
        })
        .collect();
    let mut out = item.clone();
    out.rarity = rarity;
    let at = out
        .modifiers
        .iter()
        .position(|m| matches!(m.kind, ModKind::Prefix | ModKind::Suffix))
        .unwrap_or(out.modifiers.len());
    out.modifiers
        .retain(|m| !matches!(m.kind, ModKind::Prefix | ModKind::Suffix));
    let at = at.min(out.modifiers.len());
    for (n, m) in built.into_iter().enumerate() {
        out.modifiers.insert(at + n, m);
    }
    out
}

/// `item` with the unrevealed modifier at `at` revealed as `data` at `tier`
/// with `values`, as a grab after the reveal would parse it as far as the
/// join and the engine read it: marked desecrated whichever section it is
/// from, because the game's copy marks an ordinary one too.
pub(crate) fn with_revealed(
    item: &Item,
    at: usize,
    data: &DataMod,
    tier: &Tier,
    values: &[f64],
) -> Item {
    let mut out = item.clone();
    out.modifiers[at] = Modifier {
        desecrated: true,
        ..built_modifier(data, tier, values)
    };
    out
}

/// `item` with an unrevealed modifier on `side` more, as a grab after the
/// bone would parse it but for its line numbers: last among the prefixes and
/// suffixes and with these words, as in the owner's copies (a prefix
/// 2026-10-29, a suffix 2026-12-26).
fn with_unrevealed(item: &Item, side: Kind) -> Item {
    let (kind, name, line) = match side {
        Kind::Prefix => (ModKind::Prefix, "Veiled", "Desecrated Prefix"),
        Kind::Suffix => (ModKind::Suffix, "of the Veil", "Desecrated Suffix"),
    };
    let mut out = item.clone();
    let at = out
        .modifiers
        .iter()
        .rposition(|m| Kind::from_item(m.kind).is_some())
        .map_or(out.modifiers.len(), |last| last + 1);
    let unrevealed = Modifier {
        kind,
        affix_name: Some(name.to_string()),
        tier: None,
        tags: Vec::new(),
        fractured: false,
        desecrated: true,
        unrevealed: true,
        crafted: false,
        bloodmark: None,
        forgemark: None,
        unknown_mark: None,
        header_line: None,
        lines: vec![ModLine {
            index: 0,
            text: line.to_string(),
            template: line.to_string(),
            values: Vec::new(),
            unscalable: false,
            markers: Vec::new(),
        }],
    };
    out.modifiers.insert(at, unrevealed);
    out
}

/// A modifier built from its data template, its tier's name and number and
/// `values`, with no tags and no mark.
pub(crate) fn built_modifier(data: &DataMod, tier: &Tier, values: &[f64]) -> Modifier {
    let mut values = values.iter();
    let lines = data
        .lines
        .iter()
        .map(|template| {
            let mut text = String::new();
            let mut line_values = Vec::new();
            for (n, part) in template.split('#').enumerate() {
                if n > 0 {
                    let v = values.next().copied().unwrap_or_default();
                    text.push_str(&format_value(v));
                    line_values.push(Value {
                        value: v,
                        range: None,
                    });
                }
                text.push_str(part);
            }
            ModLine {
                index: 0,
                text,
                template: template.clone(),
                values: line_values,
                unscalable: false,
                markers: Vec::new(),
            }
        })
        .collect();
    Modifier {
        kind: match data.kind {
            Kind::Prefix => ModKind::Prefix,
            Kind::Suffix => ModKind::Suffix,
        },
        affix_name: Some(tier.name.clone()),
        tier: Some(tier.tier),
        tags: Vec::new(),
        fractured: false,
        desecrated: false,
        unrevealed: false,
        crafted: false,
        bloodmark: None,
        forgemark: None,
        unknown_mark: None,
        header_line: None,
        lines,
    }
}

fn format_value(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ch_engine::ch_item;

    /// `ch-item`'s constructed crossbow (plain `Vicious` Physical Damage,
    /// the `Reaver's` Physical Damage and Accuracy hybrid, flat physical),
    /// LF endings.
    fn crossbow_text() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../ch-item/fixtures/constructed/crossbows-rare-hybrid-physical.txt"
        );
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        text.replace("\r\n", "\n")
    }

    const REAVERS: &str = "{ Prefix Modifier \"Reaver's\" (Tier: 6) — Damage, Physical, Attack }\n28(25-34)% increased Physical Damage\n+55(47-72) to Accuracy Rating\n";
    const JOURNEYMANS: &str = "{ Prefix Modifier \"Journeyman's\" (Tier: 7) — Damage, Physical, Attack }\n20(20-24)% increased Physical Damage\n+40(21-46) to Accuracy Rating\n";

    fn parse(text: &str) -> Item {
        ch_item::parse(text).expect("item text")
    }

    fn shares_a_line(item: &Item) -> bool {
        shared_line(item).is_some()
    }

    /// `text` with `from` replaced by `to`, which must be there.
    fn swap(text: &str, from: &str, to: &str) -> String {
        assert!(text.contains(from), "no {from:?}");
        text.replace(from, to)
    }

    fn key_has(item: &Item, id: &str, tier: u32) -> bool {
        item_key(item)
            .expect("every explicit modifier joins")
            .mods
            .iter()
            .any(|(m, t)| m == id && *t == tier)
    }

    /// The line with every `(min-max)` range removed.
    fn strip_ranges(line: &str) -> String {
        let mut out = String::new();
        let mut rest = line;
        while let Some(open) = rest.find('(') {
            let Some(close) = rest[open..].find(')') else {
                break;
            };
            let inner = &rest[open + 1..open + close];
            let range = inner.contains('-')
                && inner
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == '-' || c == '.');
            out.push_str(&rest[..open]);
            if !range {
                out.push_str(&rest[open..=open + close]);
            }
            rest = &rest[open + close + 1..];
        }
        out.push_str(rest);
        out
    }

    /// The plain tooltip of an item text, every line on its own: its rarity,
    /// name lines and the lines below them, without headers, separators or
    /// ranges.
    fn plain_tooltip(text: &str) -> (Option<Rarity>, Vec<String>, Vec<String>) {
        let mut rarity = None;
        let mut names = Vec::new();
        let mut lines = Vec::new();
        let mut in_names = false;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with("Item Class:") || line.starts_with('{') {
                continue;
            }
            if let Some(r) = line.strip_prefix("Rarity:") {
                rarity = Some(Rarity::from_text(r.trim()));
                in_names = true;
            } else if line == "--------" {
                in_names = false;
            } else if in_names {
                names.push(line.to_string());
            } else {
                lines.push(strip_ranges(line));
            }
        }
        (rarity, names, lines)
    }

    fn separate(text: &str) -> TooltipRead {
        let (rarity, names, lines) = plain_tooltip(text);
        TooltipRead::Boxes(vec![TooltipBox::from_text(&names, &lines, rarity)])
    }

    /// The plain tooltip with the plain and the hybrid `#% increased
    /// Physical Damage` lines shown as one line `sum` in the plain one's
    /// place: the hybrid's Accuracy line stays on its own.
    fn summed(text: &str, plain: &str, hybrid: &str, sum: &str) -> TooltipRead {
        let (rarity, names, mut lines) = plain_tooltip(text);
        let at = lines.iter().position(|l| l == plain).expect("plain line");
        lines[at] = sum.to_string();
        let hybrid_at = lines.iter().position(|l| l == hybrid).expect("hybrid line");
        lines.remove(hybrid_at);
        TooltipRead::Boxes(vec![TooltipBox::from_text(&names, &lines, rarity)])
    }

    #[test]
    fn a_summed_hybrid_line_on_an_item_without_the_hybrid_is_unreadable() {
        // The step's item before an exalt: the crossbow without its hybrid.
        let text = crossbow_text();
        let prior = parse(&swap(&text, REAVERS, ""));
        assert!(key_has(&prior, "prefix-increased-physical-damage", 5));
        assert!(!prior.modifiers.iter().any(|m| m.lines.len() > 1));

        // Positive control: the hybrid added and shown on lines of its own
        // reads as the change it is.
        match classify(&separate(&text), &prior) {
            ReadKind::Changed(read) => {
                assert!(key_has(&read, "prefix-increased-physical-damage", 5));
                assert!(key_has(&read, "prefix-increased-physical-damage-2", 6));
            }
            other => panic!("the hybrid on its own lines read as {other:?}"),
        }

        // If the tooltip sums the two lines (not measured), 92 + 28 is the
        // plain modifier's tier 4 and the Accuracy line alone the plain
        // Accuracy prefix's tier 9: an exalt's outcome the item is not.
        let read = classify(
            &summed(
                &text,
                "92% increased Physical Damage",
                "28% increased Physical Damage",
                "120% increased Physical Damage",
            ),
            &prior,
        );
        assert_eq!(read, ReadKind::Unreadable(Unreadable::Ambiguous));
    }

    #[test]
    fn a_summed_hybrid_line_in_the_plain_modifiers_tier_is_unreadable() {
        // The plain value low in its tier (85 of 85-109) and a low hybrid
        // (20 of 20-24): the sum, 105, keeps the plain modifier's tier, so
        // the summed read looks like the item with one Accuracy prefix more.
        let text = swap(
            &swap(&crossbow_text(), "92(85-109)%", "85(85-109)%"),
            REAVERS,
            JOURNEYMANS,
        );
        let hybrid = parse(&text);
        assert!(key_has(&hybrid, "prefix-increased-physical-damage-2", 7));
        let prior = parse(&swap(&text, JOURNEYMANS, ""));
        assert!(key_has(&prior, "prefix-increased-physical-damage", 5));
        let (data, variant) = ch_data::variant_of(&prior).expect("crossbow data");
        let vicious = data
            .find_mod("prefix-increased-physical-damage")
            .expect("plain Physical Damage")
            .tiers_on(variant)
            .iter()
            .find(|t| t.tier == 5)
            .expect("tier 5");
        assert!(holds(vicious, &[105.0]));

        // Positive control, as above.
        assert!(matches!(
            classify(&separate(&text), &prior),
            ReadKind::Changed(_)
        ));

        let read = classify(
            &summed(
                &text,
                "85% increased Physical Damage",
                "20% increased Physical Damage",
                "105% increased Physical Damage",
            ),
            &prior,
        );
        assert_eq!(read, ReadKind::Unreadable(Unreadable::Ambiguous));
    }

    #[test]
    fn a_summed_hybrid_read_is_refused_by_the_guard_alone() {
        const VICIOUS: &str =
            "{ Prefix Modifier \"Vicious\" (Tier: 5) — Damage, Physical, Attack }\n92(85-109)%";
        // Each summed tooltip of the two tests above, and the item it reads
        // as: the plain %Physical at the sum's tier, the hybrid's Accuracy
        // line as the plain Accuracy prefix's tier 9.
        let high = crossbow_text();
        let high_as = swap(
            &swap(
                &high,
                VICIOUS,
                "{ Prefix Modifier \"Bloodthirsty\" (Tier: 4) — Damage, Physical, Attack }\n120(110-134)%",
            ),
            REAVERS,
            "{ Prefix Modifier \"Reliable\" (Tier: 9) — Attack }\n+55(33-60) to Accuracy Rating\n",
        );
        let low = swap(
            &swap(&high, "92(85-109)%", "85(85-109)%"),
            REAVERS,
            JOURNEYMANS,
        );
        let low_as = swap(
            &swap(&high, "92(85-109)%", "105(85-109)%"),
            REAVERS,
            "{ Prefix Modifier \"Reliable\" (Tier: 9) — Attack }\n+40(33-60) to Accuracy Rating\n",
        );
        let cases = [
            (&high, &high_as, REAVERS, "92", "28", "120"),
            (&low, &low_as, JOURNEYMANS, "85", "20", "105"),
        ];
        for (text, read_as, hybrid, plain, part, sum) in cases {
            let tip = summed(
                text,
                &format!("{plain}% increased Physical Damage"),
                &format!("{part}% increased Physical Damage"),
                &format!("{sum}% increased Physical Damage"),
            );
            // The lines decode cleanly: the item they read as reads unchanged.
            let read_as = parse(read_as);
            assert!(key_has(&read_as, "prefix-to-accuracy-rating", 9), "{sum}");
            assert_eq!(classify(&tip, &read_as), ReadKind::Unchanged, "{sum}");

            // The item before the hybrid shares no line, so only the hybrid
            // guard stands between that read and a change: its Accuracy
            // carrier is one the item does not hold.
            let prior = parse(&swap(text, hybrid, ""));
            assert!(!shares_a_line(&prior), "{sum}");
            assert!(!key_has(&prior, "prefix-to-accuracy-rating", 9), "{sum}");
            assert_eq!(
                classify(&tip, &prior),
                ReadKind::Unreadable(Unreadable::Ambiguous),
                "{sum}"
            );
        }
    }

    #[test]
    fn a_hybrid_that_can_add_zero_is_still_refused() {
        // Live 3's helmet (constructed, 2026-12-27): the Armour and Evasion with
        // Life hybrid held, plain Mana revealed or landed by an exalt, on a base
        // that rolls Armour and Evasion with Mana. A sum would have changed the
        // held line, unless that hybrid may add nothing to it. No hybrid of
        // today's data can, so one is made to.
        const HELMET: &str = "Item Class: Helmets\nRarity: Rare\nGrim Visor\nCryptic Helm\n\
            --------\nItem Level: 82\n--------\n\
            { Prefix Modifier \"Predator's\" (Tier: 1) — Life, Armour, Evasion }\n\
            42(39-42)% increased Armour and Evasion\n+42(42-49) to maximum Life\n";
        const VEILED: &str = "{ Prefix Modifier \"Veiled\" }\nDesecrated Prefix\n";
        const MANA: &str =
            "{ Prefix Modifier \"Beryl\" (Tier: 10) — Mana }\n+10(10-14) to maximum Mana\n";
        let (data, variant) = ch_data::variant_of(&parse(HELMET)).expect("helmet data");
        let with_armour_from = |low: f64| -> &'static ClassData {
            let mut data = data.clone();
            let hybrid = data
                .mods
                .iter_mut()
                .find(|m| m.id == "prefix-increased-armour-and-evasion-3")
                .expect("the hybrid with Mana");
            assert_eq!(hybrid.lines.len(), 2);
            let lowest = hybrid.tiers.get_mut(variant).and_then(|t| t.last_mut());
            lowest.expect("its lowest tier").values[0][0] = low;
            Box::leak(Box::new(data))
        };
        let TooltipRead::Boxes(boxes) = separate(&format!("{HELMET}{MANA}")) else {
            unreachable!()
        };
        let reveal = StepChange {
            unrevealed: UnrevealedChange::Reveals,
            ..StepChange::default()
        };
        let exalt = StepChange {
            most: Some(MostChange {
                adds: 1,
                removes: 0,
            }),
            ..StepChange::default()
        };
        let waiting = parse(&format!("{HELMET}{VEILED}"));
        for (item, step) in [(&waiting, reveal), (&parse(HELMET), exalt)] {
            let read = |data| classify_tooltip(&boxes[0], item, step, data, variant).0;
            // The controls: the data as it is, and a hybrid that adds little.
            for data in [data, with_armour_from(1.0)] {
                match read(data) {
                    Ok(ReadKind::Changed(read)) => {
                        assert!(key_has(&read, "prefix-to-maximum-mana", 10));
                    }
                    other => panic!("{step:?}: {other:?}"),
                }
            }
            let refused = read(with_armour_from(0.0)).expect_err("it may hide");
            assert_eq!(refused.why, Unreadable::Ambiguous, "{step:?}");
            assert!(matches!(
                refused.detail,
                Some(RefusalDetail::Hybrid { hybrid, .. })
                    if hybrid == "prefix-increased-armour-and-evasion-3"
            ));
        }
    }

    #[test]
    fn a_hybrid_summed_into_a_held_pair_by_a_changing_step_is_unreadable() {
        // The item before a Chaos Orb holds plain %Physical tier 3 (135) and
        // plain Accuracy tier 4 (237), with a free prefix. The orb removes
        // "of Calamity" and adds the Squire's hybrid (15% and +16): summed
        // into both lines, 150 and 253 stay in those tiers, so the read holds
        // the same two carriers (id and tier) with other values, and its key
        // differs from the item's only by the lost suffix.
        const RAZOR: &str = "{ Prefix Modifier \"Razor-sharp\" (Tier: 3) — Damage, Physical, Attack }\nAdds 27(23-35) to 48(39-59) Physical Damage\n";
        const HUNTERS: &str =
            "{ Prefix Modifier \"Hunter's\" (Tier: 4) — Attack }\n+237(237-346) to Accuracy Rating\n";
        const SQUIRES: &str = "{ Prefix Modifier \"Squire's\" (Tier: 8) — Damage, Physical, Attack }\n15(15-19)% increased Physical Damage\n+16(16-20) to Accuracy Rating\n";
        const CALAMITY: &str = "\n{ Suffix Modifier \"of Calamity\" (Tier: 3) — Attack, Critical }\n40(37-46)% increased Critical Hit Chance";
        let held = swap(
            &swap(
                &swap(
                    &crossbow_text(),
                    "\"Vicious\" (Tier: 5) — Damage, Physical, Attack }\n92(85-109)%",
                    "\"Cruel\" (Tier: 3) — Damage, Physical, Attack }\n135(135-154)%",
                ),
                REAVERS,
                HUNTERS,
            ),
            RAZOR,
            "",
        );
        let prior = parse(&held);
        assert!(key_has(&prior, "prefix-increased-physical-damage", 3));
        assert!(key_has(&prior, "prefix-to-accuracy-rating", 4));
        assert!(!shares_a_line(&prior));
        let after = swap(
            &swap(&held, CALAMITY, ""),
            HUNTERS,
            &format!("{HUNTERS}{SQUIRES}"),
        );
        let actual = parse(&after);
        assert!(key_has(&actual, "prefix-increased-physical-damage-2", 8));
        assert!(!key_has(&actual, "suffix-increased-critical-hit-chance", 3));

        // Positive control: the hybrid on lines of its own reads as the
        // change it is.
        match classify(&separate(&after), &prior) {
            ReadKind::Changed(read) => {
                assert!(key_has(&read, "prefix-increased-physical-damage-2", 8));
            }
            other => panic!("the hybrid on its own lines read as {other:?}"),
        }

        // Both lines summed: the plain modifiers' ids and tiers, other values.
        let (rarity, names, mut lines) = plain_tooltip(&after);
        for (plain, part, sum) in [
            (
                "135% increased Physical Damage",
                "15% increased Physical Damage",
                "150% increased Physical Damage",
            ),
            (
                "+237 to Accuracy Rating",
                "+16 to Accuracy Rating",
                "+253 to Accuracy Rating",
            ),
        ] {
            let at = lines.iter().position(|l| l == plain).expect("plain line");
            lines[at] = sum.to_string();
            let part_at = lines.iter().position(|l| l == part).expect("hybrid line");
            lines.remove(part_at);
        }
        let tip = TooltipRead::Boxes(vec![TooltipBox::from_text(&names, &lines, rarity)]);
        assert_eq!(
            classify(&tip, &prior),
            ReadKind::Unreadable(Unreadable::Ambiguous)
        );
    }
}
