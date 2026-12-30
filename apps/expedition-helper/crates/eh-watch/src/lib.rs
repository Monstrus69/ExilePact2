//! The reader's contract: what the rest of the app asks of whatever finds the
//! list of Runeshape combinations in a copy of the game's window, and what it
//! answers. Pure: no capture, no thread, no clock.
//!
//! Five questions ([`ListReader`]):
//!
//! 1. **Which area to copy**, from the client's size alone: a small one that
//!    tells whether the list is open, and the list's own. None for a size the
//!    reader cannot place.
//! 2. **Is the panel open**, from a copy of the small area.
//! 3. **What the list holds**, from a copy of the list's area and the OCR it
//!    is given: no list there ([`ListRead::NoList`], an answer of its own and
//!    not a list without rows), or the panel's box, the list's box with its
//!    scrollbar, the rows top to bottom and whether rows are hidden above and
//!    below ([`List`]). Of each whole row also the tiles of its runes: which have
//!    the gold frame, which the blue corners, and which look alike ([`Tile`],
//!    [`Looks`]). It names no rune.
//! 4. **Is this the same picture of the list** as an earlier copy. The
//!    reader's answer, not a comparison of every pixel: the row under the
//!    mouse changes shade. A mark on a rune that reads otherwise makes another
//!    picture.
//! 5. **Are these the same rows**, whatever their marks. Rewards that were read
//!    in the one copy are then the other's too, and only the marks have to be
//!    looked at.
//!
//! Every box in an answer is in the client's own pixels, 0,0 at its top left,
//! wherever the copied area lies in it.
//!
//! **OCR text is private.** It lives in memory while a read is worked on and
//! never reaches a `Debug` output, a log line, an error or the pages: a
//! [`Row`] prints its text's length, as `qt_screen::PixelLine` does. What the
//! app writes about a row comes from its own data.
//!
//! [`PanelReader`] is the reader of the app; its numbers were measured in the
//! owner's client (`docs/expedition-helper/expedition-helper-research.md`).
//! [`scripted`] has one that answers what a test tells it to.

#![forbid(unsafe_code)]

use std::fmt;

pub use qt_screen::{BackendError, Image, PixelLine, PixelRect};

mod check;
mod layout;
mod marks;
mod reader;
mod rows;
pub mod scripted;
mod tiles;

pub use marks::{measured, Measured, Shares};
pub use reader::PanelReader;
pub use tiles::{Look, Looks, Mark, Tile, TileAt};

/// The size of the game's client area, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClientSize {
    pub width: u32,
    pub height: u32,
}

/// What to copy of a client, in its own pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Areas {
    /// The small area that tells whether the list is open.
    pub small: PixelRect,
    /// The area the list and its scrollbar lie in, whatever it holds.
    ///
    /// Like the small one it ends at the panel's right edge ([`List::panel`]).
    /// The labels stand right of that, and the app shows none that would lie in
    /// what it copies.
    pub list: PixelRect,
}

/// The OCR a read is given: the lines it finds in an image, their boxes in
/// that image's own pixels, or the call that failed.
pub type Ocr<'a> = dyn FnMut(&Image) -> Result<Vec<PixelLine>, BackendError> + 'a;

/// Whether the list has rows it does not show, on one side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unseen {
    Yes,
    No,
    /// The reader cannot tell. It counts as yes ([`Unseen::possible`]).
    Unknown,
}

impl Unseen {
    /// Whether rows may be hidden there: only a plain no says that none are.
    pub fn possible(self) -> bool {
        self != Unseen::No
    }
}

/// One row of the list.
#[derive(Clone, PartialEq, Eq)]
pub struct Row {
    /// In the client's pixels; of a cut row, the part that shows.
    pub rect: PixelRect,
    /// Whole, or cut by the list's edge. A row that lacks no more than its
    /// border there is whole: its runes and its text are all to be seen.
    pub whole: bool,
    /// The row's text as the OCR read it; `None` when it gave none, and from
    /// [`PanelReader`] always `None` for a cut row, whose rest can read like
    /// another reward's name. Private: see the module's own notes.
    pub text: Option<String>,
    /// The runes' tiles, left to right, with the marks on them. None in a cut
    /// row, whose tiles may be cut too, and none in a whole one whose tiles the
    /// reader did not find.
    pub tiles: Vec<Tile>,
}

impl fmt::Debug for Row {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self.text.as_ref().map(|t| t.chars().count());
        f.debug_struct("Row")
            .field("rect", &self.rect)
            .field("whole", &self.whole)
            .field("text", &text.map(|n| format!("<{n} chars>")))
            .field("tiles", &self.tiles)
            .finish()
    }
}

/// A row that no edge of the view cuts and that has neither of the heights a
/// row is known to have. Whether the game has such a row is not established,
/// none of the owner's screenshots shows one. The log names one that is met in
/// a list that settled, but a log without that line does not say there was
/// none. No line is written when no row in view is whole (there is no list
/// then), when the row touches an edge of the view, when its height is within
/// the tolerance of a known one, or when the list never settles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OddRow {
    /// In the client's pixels, as are the known ones.
    pub height: i32,
    pub known: [i32; 2],
}

/// What an open list holds, as one copy shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct List {
    /// The game's panel: the labels start right of its right edge.
    pub panel: PixelRect,
    /// The box around the rows and the scrollbar, the gaps between rows and
    /// the cut rows included: what the mouse pointer is on when the labels
    /// step aside.
    pub list: PixelRect,
    /// Top to bottom, whole and cut. May be empty: a panel that is there and
    /// in which no row was found.
    pub rows: Vec<Row>,
    /// Which of the rows' tiles look alike, all of this one copy.
    pub looks: Looks,
    /// Of the rows that are not whole, the ones that no edge cuts, top to
    /// bottom. They are among [`List::rows`] as cut ones all the same. A panel
    /// without one whole row is no list and says nothing of them.
    pub odd: Vec<OddRow>,
    /// Rows hidden above the first one shown.
    pub above: Unseen,
    /// Rows hidden below the last one shown.
    pub below: Unseen,
}

/// The answer to what the list's area holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListRead {
    /// No list was found in the area.
    NoList,
    List(List),
}

/// Finds the list in copies of the game's window. The app's watch thread owns
/// one and calls it there alone, so an implementation may keep state between
/// calls.
pub trait ListReader: Send {
    /// What to copy of a client of this size, or `None` for one it cannot
    /// place.
    fn areas(&self, client: ClientSize) -> Option<Areas>;

    /// Whether the panel is open, from a copy of [`Areas::small`].
    fn panel_open(&mut self, client: ClientSize, small: &Image) -> bool;

    /// What the list holds, from a copy of [`Areas::list`]. `Err` is an OCR
    /// call that failed, never "nothing there".
    fn read_list(
        &mut self,
        client: ClientSize,
        list: &Image,
        ocr: &mut Ocr<'_>,
    ) -> Result<ListRead, BackendError>;

    /// Whether `now` shows the list as `before` did, both copies of
    /// [`Areas::list`]: the same rows in the same places, whatever the mouse
    /// lights up, the same marks on their runes, and the same scrollbar. One
    /// that came or moved makes it another picture: the app looks at a list
    /// again only when this says so, the gold frame tells which rune a row
    /// passes on, and the scrollbar whether rows are hidden.
    fn same_list(&mut self, client: ClientSize, before: &Image, now: &Image) -> bool;

    /// The same question without the marks: the same rows in the same places
    /// and the same scrollbar, so the same rewards. A yes to
    /// [`ListReader::same_list`] is one here, too.
    fn same_rows(&mut self, client: ClientSize, before: &Image, now: &Image) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rows_text_never_reaches_its_debug_form() {
        let row = Row {
            rect: PixelRect::new(10, 20, 300, 60),
            whole: true,
            text: Some("2x Runic Alloy".to_string()),
            tiles: vec![],
        };
        let list = ListRead::List(List {
            panel: PixelRect::new(0, 0, 320, 400),
            list: PixelRect::new(10, 20, 310, 380),
            rows: vec![row.clone(), Row { text: None, ..row }],
            looks: Looks::default(),
            odd: vec![],
            above: Unseen::No,
            below: Unseen::Unknown,
        });
        let shown = format!("{list:?}");
        assert!(!shown.contains("Runic"), "{shown}");
        // The control: the rest of the row does show, and so does a text's
        // being there.
        assert!(shown.contains("<14 chars>"), "{shown}");
        assert!(shown.contains("None"), "{shown}");
    }

    #[test]
    fn only_a_plain_no_rules_hidden_rows_out() {
        assert!(Unseen::Yes.possible());
        assert!(Unseen::Unknown.possible());
        assert!(!Unseen::No.possible());
    }
}
