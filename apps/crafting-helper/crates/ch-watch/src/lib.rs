//! The crafting helper's screen watch, its pure part: the item tooltips and
//! the reveal window in a copy of the game's client, their lines, and what
//! those lines say of the item the current craft step was shown on. No
//! thread, no clock, no Windows call: `ch-app`'s watch thread drives it over
//! the calls the glue gives it (`qt-capture`'s Windows backend), and the
//! tests over fakes.
//!
//! - [`Reader`]: copy the client through [`ReadCalls`], find the tooltips
//!   ([`locate`]), report one the overlay's window overlaps as covered, OCR
//!   each other one's crop (once per distinct crop), and return a
//!   [`TooltipRead`]: no tooltip, covered, a black copy, or per box its name
//!   lines, its other lines and the rarity its name colour says.
//!   [`Reader::look`] looks for the reveal window (the Well of Souls) first
//!   and returns a [`RevealRead`]: its options with their places, that it is
//!   there or covered, or, without it, the tooltips of the same copy. Asked for
//!   no tooltips, it says only that the window is not there.
//! - [`classify`]: a read and the item in, a [`ReadKind`] out (no tooltip,
//!   covered, another item, unreadable with an [`Unreadable`] reason,
//!   unchanged, or changed with the read item). The matcher prefers
//!   unreadable to a guess: every line must be accounted for, every tier
//!   told. [`classify_step`] is the same, told what the current step can do
//!   ([`StepChange`]): only so is an item with an unrevealed modifier read,
//!   at the step that leaves it and at the reveal ([`UnrevealedChange`]).
//!   [`classify_step_detailed`] adds what a log line can say of a refusal
//!   ([`RefusalDetail`]): ids, counts and places, never what OCR read; and
//!   [`judge_step`] whether text below the tooltip was left out ([`Judged`]).
//! - [`item_key`]: an item's rarity and explicit modifiers as (data id,
//!   tier), and the side of an unrevealed one: what "the same item" means for
//!   the guide.
//! - [`RevealPool`]: the modifiers the reveal of a grabbed item may offer.
//!   An option of the reveal window (an [`OptionBox`] of a [`RevealRead`])
//!   in, what it offers out ([`OptionRead`]), and the item revealing it
//!   would leave.
//! - [`read_without_item`] and [`tiers_without_item`]: the same options with no
//!   item known. One option in, every class, base variant and side whose reveal
//!   may offer its text at its values out ([`LooseRead`]); then the options of
//!   one window together, each with every tier it has on the items that by the
//!   data could offer them all ([`SetTiers`]). An answer is no better than the
//!   data: `without_item.rs` says when even a single one can be wrong.
//!
//! **Measured on the owner's screenshots** (2026-10-29, 2560 x 1440 and
//! 1920 x 1080; `docs/crafting-helper/crafting-helper-research.md` §
//! "Item tooltip on screen"): [`locate`] finds a tooltip by its opaque
//! header (a frame line along its top and bottom around the name lines, one
//! name line or two) and follows its body, which darkens the scene behind
//! it to about a fifth, down to where the scene shows again; the reader
//! joins the pieces OCR splits one line into and keeps the lines that cross
//! the box's middle (every tooltip line is centred); the matcher accounts
//! for the class line and the key hints ([`INTERFACE_STRINGS`]), and leaves
//! out text of the scene below the tooltip by how far it stands from it. The
//! plain form is the one to read: held Alt adds ranges but loses values to
//! OCR.
//! The reveal window is found by the frame around its options and its rows
//! by the frame's height and the dark lines between them (2026-12-26, the
//! same document, § "Reveal window (Well of Souls)"). `tests/shots.rs` and
//! `tests/reveal_shots.rs` read the screenshots themselves when
//! `CH_TOOLTIP_SHOTS` names their folder; the images are never committed.
//!
//! OCR text is private. Copies, crops and lines live in memory only while a
//! read is processed (the reader keeps the last read's crops and lines to
//! skip an unchanged one); nothing here writes a file or formats a line's
//! text, and the `Debug` forms of lines print their length, not their text.

mod locator;
mod matcher;
mod reader;
mod reveal;
mod reveal_window;
mod text;
mod without_item;

use ch_engine::ch_item::Rarity;
use qt_screen::{PixelLine, PixelRect};

pub use locator::{locate, Located};
pub use matcher::{
    classify, classify_step, classify_step_detailed, item_key, judge_step, ItemKey, Judged,
    MostChange, ReadKind, RefusalDetail, StepChange, Unreadable, UnrevealedChange,
    INTERFACE_STRINGS, LINE_THRESHOLD,
};
pub use reader::{ReadCalls, ReadCounts, Reader};
pub use reveal::{Offer, OptionRead, RevealPool, UnreadOption};
pub use without_item::{
    read_without_item, tiers_without_item, why_unread_without_item, Fit, Home, LooseRead, SetTiers,
    TierOf,
};

/// One read of the game's client.
#[derive(Clone, Debug, PartialEq)]
pub enum TooltipRead {
    /// No tooltip in the copy.
    NoTooltip,
    /// A tooltip lies under the overlay's window: nothing was read.
    Covered,
    /// The copy came back black.
    Black,
    /// One entry per tooltip found, never empty.
    Boxes(Vec<TooltipBox>),
}

/// One tooltip and what OCR read of it.
#[derive(Clone, Debug, PartialEq)]
pub struct TooltipBox {
    /// The tooltip, in client pixels.
    pub rect: PixelRect,
    /// The lines in the header band, top to bottom; boxes in client pixels.
    pub name_lines: Vec<PixelLine>,
    /// The lines below it.
    pub lines: Vec<PixelLine>,
    /// The rarity the name lines' colour says, when it is near one.
    pub rarity: Option<Rarity>,
    /// The box runs to the copy's bottom and its lines do not show that the
    /// tooltip ends above it: it may be cut.
    pub touches_edge: bool,
    /// The height of the copy the box was found in, which scales every length
    /// on it; 0 for a box with no geometry.
    pub copy_height: i32,
}

impl TooltipBox {
    /// A box with these lines and no geometry, for a caller that has the
    /// text alone (tests, a replay).
    pub fn from_text<S: AsRef<str>>(name_lines: &[S], lines: &[S], rarity: Option<Rarity>) -> Self {
        let line = |s: &S| PixelLine::new(s.as_ref(), PixelRect::new(0, 0, 0, 0));
        TooltipBox {
            rect: PixelRect::new(0, 0, 0, 0),
            name_lines: name_lines.iter().map(line).collect(),
            lines: lines.iter().map(line).collect(),
            rarity,
            touches_edge: false,
            copy_height: 0,
        }
    }

    /// How far line `n` of [`TooltipBox::lines`] starts below the lowest line
    /// before it, in pixels at 1440. 0 for the first one and for one that
    /// starts higher, and in a box with no geometry.
    pub fn gap_above(&self, n: usize) -> f64 {
        let above = self.lines[..n].iter().map(|l| l.bbox.bottom).max();
        match above {
            Some(bottom) if self.copy_height > 0 => {
                let gap = f64::from((self.lines[n].bbox.top - bottom).max(0));
                gap * locator::BASE_HEIGHT / f64::from(self.copy_height)
            }
            _ => 0.0,
        }
    }
}

/// One look for the reveal window (the Well of Souls) in a copy of the
/// game's client.
#[derive(Clone, Debug, PartialEq)]
pub enum RevealRead {
    /// No reveal window with options in the copy.
    NoWindow {
        /// How far the look got before it gave up: one of a few fixed words,
        /// never anything read.
        gave_up: &'static str,
        /// The item tooltips of the same copy instead.
        tooltips: TooltipRead,
    },
    /// The same, asked for no tooltips: none was looked for, which does not
    /// say that none is there.
    NotThere {
        /// As in [`RevealRead::NoWindow`].
        gave_up: &'static str,
    },
    /// The window is there, and either its options' text was not asked for,
    /// or it was and no row of the panel showed any.
    There,
    /// An option lies under the overlay's window: nothing was read.
    Covered,
    /// The copy came back black.
    Black,
    /// The window's options.
    Options(RevealWindow),
}

/// The options of the reveal window and where they stand. Every box is in
/// client pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct RevealWindow {
    pub set: OptionSet,
    /// Each option's row, in the set's order; `None` where the panel is not
    /// proven to be rows.
    pub rows: Vec<Option<PixelRect>>,
    /// The panel the options stand in, its frame included.
    pub panel: PixelRect,
    /// The window's title, its close button and the button below the panel.
    pub keep_clear: Vec<PixelRect>,
}

/// The options one read found in the reveal window.
#[derive(Clone, Debug, PartialEq)]
pub struct OptionSet {
    /// Top to bottom, then left to right.
    pub options: Vec<OptionBox>,
    /// The window's own geometry shows that every option was found. Never
    /// taken from their number.
    pub complete: bool,
}

/// One option of the reveal window and what OCR read of it.
#[derive(Clone, Debug, PartialEq)]
pub struct OptionBox {
    /// The option, in client pixels.
    pub rect: PixelRect,
    /// All of its text's lines, in reading order; boxes in client pixels. A
    /// line or a word missed here is not noticed later: one line of a two-line
    /// modifier, or a line without one of its words, may be another modifier's
    /// whole text. So there are none when OCR did not read every line whole.
    pub lines: Vec<PixelLine>,
}

impl OptionBox {
    /// An option with these lines and no geometry, for a caller that has the
    /// text alone (tests, a replay).
    pub fn from_text<S: AsRef<str>>(lines: &[S]) -> Self {
        let nowhere = PixelRect::new(0, 0, 0, 0);
        OptionBox {
            rect: nowhere,
            lines: lines
                .iter()
                .map(|l| PixelLine::new(l.as_ref(), nowhere))
                .collect(),
        }
    }
}
