//! Where the game draws the panel of Runeshape combinations, as measured in
//! the owner's screenshots (`docs/expedition-helper/expedition-helper-research.md`
//! § "The Runeshape Combinations panel"), and what follows from it for a
//! client of another size.
//!
//! The numbers are pixels of a client 1440 high, from the left edge of the
//! game's picture. Every one of them scales with the client's height
//! (measured at heights of 1440, 1417 and 1080). The panel hangs on the
//! picture's left edge, which is the client's own up to a width of
//! [`WIDEST`] times the height and stands behind a black bar beyond it.
//!
//! **That limit rests on one size**, 3440x1417 with bars of 20 columns. So
//! nothing here is trusted on its own: the small check matches only where the
//! panel's right edge is where it should be, within 4 of these pixels,
//! and a row counts only with both its ends in place. Where the rule is wrong
//! the list reads as closed; no label stands in a wrong place.

use qt_screen::PixelRect;

use crate::{Areas, ClientSize};

/// The client height the numbers are given for.
const HEIGHT: f64 = 1440.0;
/// The game's picture is at most this many times as wide as it is high.
const WIDEST: f64 = 2.4;
/// The narrowest shape the panel was seen in is 16:9; a little less, because
/// some 16:9 modes are off by a few pixels (1360x768).
const NARROWEST: f64 = 1.76;
/// The lowest height the reader was tried at, with resampled shots. The lowest
/// one measured in the game is 1080.
const LOWEST: u32 = 720;

/// The panel, its uneven right edge included.
const PANEL: [i32; 4] = [0, 44, 794, 1039];
/// What the small check copies: the band above the parchment, where the
/// hideout's Runeshape Tome has its tabs, and the parchment's upper right.
pub(crate) const SMALL: [i32; 4] = [388, 82, 768, 162];
/// What a look at the list copies.
const LIST: [i32; 4] = [52, 190, 794, 926];

/// The rows show between these heights and are cut off there.
pub(crate) const VIEW: (i32, i32) = (198, 918);
/// The first row's top in a list at its start, and the last one's bottom in a
/// list at its end.
pub(crate) const FIRST_TOP: i32 = 203;
pub(crate) const LAST_BOTTOM: i32 = 912;
/// A row, left to right.
pub(crate) const ROW: (i32, i32) = (68, 723);
/// A row's height with its reward beside the runes, and with it below them.
pub(crate) const ONE_LINE: i32 = 52;
pub(crate) const TWO_LINES: i32 = 97;
/// The first rune's tile: left and right edge; the next stands 54 on.
pub(crate) const TILE: (i32, i32) = (76, 121);
pub(crate) const TILE_STEP: i32 = 54;
/// The most runes seen in a row with its reward beside them; every row seen with
/// more has it below. That is what was seen and not the game's rule, so no row
/// counts as whole for its number of runes alone.
pub(crate) const RUNES_BESIDE: i32 = 5;
/// The scrollbar with its track's border, and the inside of its thumb.
pub(crate) const BAR: (i32, i32) = (731, 751);
pub(crate) const THUMB: (i32, i32) = (739, 746);
/// The thumb's flat part: its top in a list at its start, its bottom in one at
/// its end.
pub(crate) const THUMB_TOP: i32 = 213;
pub(crate) const THUMB_BOTTOM: i32 = 904;

/// The panel's place in a client of one size.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Layout {
    /// The left edge of the game's picture.
    left: i32,
    scale: f64,
}

impl Layout {
    /// `None` for a client lower or narrower than the panel was seen in.
    pub(crate) fn of(client: ClientSize) -> Option<Layout> {
        let (width, height) = (f64::from(client.width), f64::from(client.height));
        if client.height < LOWEST || width < NARROWEST * height {
            return None;
        }
        let bar = ((width - WIDEST * height) / 2.0).max(0.0);
        Some(Layout {
            left: bar.round() as i32,
            scale: height / HEIGHT,
        })
    }

    /// A length, to the nearest pixel.
    pub(crate) fn len(&self, n: i32) -> i32 {
        (f64::from(n) * self.scale).round() as i32
    }

    pub(crate) fn x(&self, x: i32) -> i32 {
        self.left + self.len(x)
    }

    pub(crate) fn y(&self, y: i32) -> i32 {
        self.len(y)
    }

    fn rect(&self, [left, top, right, bottom]: [i32; 4]) -> PixelRect {
        PixelRect::new(self.x(left), self.y(top), self.x(right), self.y(bottom))
    }

    pub(crate) fn areas(&self) -> Areas {
        Areas {
            small: self.rect(SMALL),
            list: self.rect(LIST),
        }
    }

    pub(crate) fn panel(&self) -> PixelRect {
        self.rect(PANEL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(width: u32, height: u32) -> Option<Layout> {
        Layout::of(ClientSize { width, height })
    }

    #[test]
    fn the_places_follow_the_clients_height() {
        let at = |w, h| layout(w, h).unwrap();
        assert_eq!(at(2560, 1440).panel(), PixelRect::new(0, 44, 794, 1039));
        assert_eq!(at(1920, 1080).panel(), PixelRect::new(0, 33, 596, 779));
        // Wider than 16:9: the same size, still at the left edge.
        assert_eq!(at(3440, 1440).panel(), PixelRect::new(0, 44, 794, 1039));
        // Behind a black bar, 20 columns as measured.
        assert_eq!(at(3440, 1417).panel(), PixelRect::new(20, 43, 801, 1022));
    }

    #[test]
    fn a_size_the_panel_was_not_seen_in_has_no_place() {
        for (w, h) in [(1280, 1024), (1920, 1200), (1024, 768), (1066, 600), (0, 0)] {
            assert!(layout(w, h).is_none(), "{w}x{h}");
        }
        for (w, h) in [(1280, 720), (1366, 768), (1360, 768), (3840, 2160)] {
            assert!(layout(w, h).is_some(), "{w}x{h}");
        }
    }

    /// The budget: a look at the small area copies at most 1 % of the client,
    /// and the labels stand right of whatever is copied.
    #[test]
    fn the_areas_are_small_and_end_at_the_panel() {
        for (w, h) in [(2560, 1440), (1920, 1080), (3440, 1417), (1280, 720)] {
            let at = layout(w, h).unwrap();
            let areas = at.areas();
            let pixels = f64::from(areas.small.width() * areas.small.height());
            assert!(pixels <= 0.01 * f64::from(w) * f64::from(h), "{w}x{h}");
            assert_eq!(areas.list.right, at.panel().right);
            assert!(areas.small.right <= at.panel().right);
        }
    }
}
