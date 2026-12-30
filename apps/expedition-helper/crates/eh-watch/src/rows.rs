//! The rows and the scrollbar in a copy of the list's area, by brightness
//! alone: no picture is stored and no text is read.
//!
//! **A row is a run of light lines** between two dark ones. A line's
//! brightness is its median over the row's width, which the text does not move
//! and the runes only at the edge of their tiles; the parchment between and
//! below the rows is darker at every height of the list ([`PAPER`]). A run
//! counts only when both ends of the row are where the layout puts them.
//!
//! **Whole or cut** is told by the box. Away from the edges of the view a row
//! has one of two heights. At an edge it may lack its border and no more; and
//! because half of a high row is as high as a low one, a low one there has to
//! show what such a half lacks: at the upper edge its first rune, and at the
//! lower one its reward, on the line of the runes. The number of runes does not
//! settle it, though it fits every row seen. Beside five runes a long reward stays
//! in a low row, in smaller letters up to the last tile (measured, three rows);
//! what one does that has no room beside fewer runes was not seen
//! (`docs/expedition-helper/expedition-helper-research.md` § "Rows").

use qt_screen::{Image, PixelRect};

use crate::layout::{
    Layout, BAR, FIRST_TOP, LAST_BOTTOM, ONE_LINE, ROW, RUNES_BESIDE, THUMB, THUMB_BOTTOM,
    THUMB_TOP, TILE, TILE_STEP, TWO_LINES, VIEW,
};
use crate::{OddRow, Unseen};

/// The least median brightness (0-255) of a row's line. Measured: the parchment
/// beside the rows reaches 115, right under the view's upper edge, and a row's
/// paper is 128 and more but for single lines ([`SEAM`]). With any limit from
/// 114 to 122 every shot's rows come out right, the resampled ones included.
const PAPER: u8 = 118;
/// A dark line or two inside a row are no gap: the seam between the halves of a
/// high one, and the upper edge of its runes' tiles. The gap between two rows is
/// 9 and more.
const SEAM: i32 = 3;
/// How much a row's height may be off; the one under the mouse has a border 2
/// wider on each side.
const HEIGHT_OFF: i32 = 5;
/// What a row at the edge of the view may lack and still be whole: its border.
/// Below the runes' tiles it is this high, above them one less.
const BORDER: i32 = 4;
/// The right end of every reward seen: they end at about 715, and the narrowest
/// one measured is 146 wide.
const REWARD_END: (i32, i32) = (640, 716);
/// Ink is darker than this part of the mean brightness around it, and a low row
/// has at least this share of it at its reward's right end, over the height of
/// the runes. Measured there at client heights of 1440, 1417 and 1080: 10 to
/// 12 % in every low row, 9.5 % and more with the shots scaled to heights from
/// 720 to 2160; in the high rows, all of six runes and more, none, their darkest
/// pixel at 0.57.
///
/// **Both limits hold for the rewards seen**: alloys, orbs, runes and gems, all
/// in dark text. A complete low row at the view's lower edge whose reward is
/// lighter or coloured could have too little ink. It would count as cut and get
/// no label until it is scrolled up.
const INK: f64 = 0.5;
const INK_SHARE: f64 = 0.03;
/// How much lighter a row's ends are than the parchment beside them, at least.
/// Measured: 40 and more.
const END_STEP: f64 = 20.0;
/// The thumb is one flat dark bar: the greatest brightness and the greatest
/// difference across a line of it. The track is as flat and lighter.
const THUMB_DARK: f64 = 84.0;
const THUMB_FLAT: u8 = 12;
/// A pixel has changed when its brightness did by more than this; so many of
/// them, in all the rows, are no change of the list (measured with the mouse
/// put on a row: none). A `2` put over the `1` of one quantity changed 134, and
/// 75 with the shot scaled to a height of 1080.
const SHADE: u8 = 40;
const STRAY: i32 = 12;
/// The shortest thumb looked for. The Tome's, of a list far longer than any
/// Remnant's, is 42 high.
const THUMB_LEAST: i32 = 20;

/// Where the reward's name stands in a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Beside the runes.
    OneLine,
    /// Below them.
    TwoLines,
}

impl Kind {
    pub(crate) fn height(self) -> i32 {
        match self {
            Kind::OneLine => ONE_LINE,
            Kind::TwoLines => TWO_LINES,
        }
    }
}

/// A row as the picture shows it, in the client's pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Shown {
    /// Of a whole row, the box it has with its borders at rest; of a cut one,
    /// the part that shows.
    pub(crate) rect: PixelRect,
    /// `None` for a cut row.
    pub(crate) whole: Option<Kind>,
}

/// A copy of the list's area.
pub(crate) struct Picture<'a> {
    pub(crate) image: &'a Image,
    /// Where it lies in the client.
    pub(crate) area: PixelRect,
    pub(crate) layout: Layout,
    /// The brightness of each of its pixels.
    luma: Vec<u8>,
}

impl<'a> Picture<'a> {
    /// `None` when the copy is not of that area.
    pub(crate) fn of(image: &'a Image, layout: Layout) -> Option<Picture<'a>> {
        let area = layout.areas().list;
        let fits = i64::from(image.width) == i64::from(area.width())
            && i64::from(image.height) == i64::from(area.height())
            && image.bgra.len() == image.width as usize * image.height as usize * 4;
        let luma = |pixel: &[u8]| {
            let [b, g, r] = [pixel[0], pixel[1], pixel[2]].map(u32::from);
            ((114 * b + 587 * g + 299 * r) / 1000) as u8
        };
        fits.then(|| Picture {
            image,
            area,
            layout,
            luma: image.bgra.chunks_exact(4).map(luma).collect(),
        })
    }

    /// The brightness of a line from `left` to `right`, all in the client's
    /// pixels and kept inside the area.
    pub(crate) fn across(&self, y: i32, left: i32, right: i32) -> &[u8] {
        let area = self.area;
        let y = y.clamp(area.top, area.bottom - 1) - area.top;
        let left = left.clamp(area.left, area.right);
        let right = right.clamp(left, area.right);
        let at = |x: i32| (y * area.width() + x - area.left) as usize;
        &self.luma[at(left)..at(right)]
    }

    /// The view's first line, and the one past its last.
    pub(crate) fn view(&self) -> (i32, i32) {
        (self.layout.y(VIEW.0), self.layout.y(VIEW.1))
    }

    /// The median brightness of a line, over the inside of the rows.
    fn line(&self, y: i32) -> u8 {
        let (left, right) = (self.layout.x(ROW.0 + 6), self.layout.x(ROW.1 - 3));
        let mut count = [0u32; 256];
        for luma in self.across(y, left, right) {
            count[usize::from(*luma)] += 1;
        }
        let half = (right - left).unsigned_abs() / 2;
        let mut seen = 0;
        let median = count.iter().position(|n| {
            seen += n;
            seen > half
        });
        median.unwrap_or(0) as u8
    }

    fn mean(&self, area: PixelRect) -> f64 {
        let (mut sum, mut pixels) = (0u64, 0usize);
        for y in area.top..area.bottom {
            let line = self.across(y, area.left, area.right);
            sum += line.iter().map(|l| u64::from(*l)).sum::<u64>();
            pixels += line.len();
        }
        sum as f64 / pixels.max(1) as f64
    }

    /// The runs of light lines in the view, a seam bridged.
    fn runs(&self) -> Vec<(i32, i32)> {
        let (top, bottom) = self.view();
        let seam = self.layout.len(SEAM);
        let mut runs: Vec<(i32, i32)> = Vec::new();
        for y in (top..bottom).filter(|y| self.line(*y) >= PAPER) {
            match runs.last_mut() {
                Some(run) if y - run.1 <= seam => run.1 = y + 1,
                _ => runs.push((y, y + 1)),
            }
        }
        runs
    }

    /// Whether a run of light lines has the ends of a row in their places.
    fn has_ends(&self, (top, bottom): (i32, i32)) -> bool {
        let strip = |left: i32, right: i32| {
            let (left, right) = (self.layout.x(left), self.layout.x(right));
            self.mean(PixelRect::new(left, top, right, bottom))
        };
        let (left, right) = ROW;
        strip(left + 1, left + 5) - strip(left - 14, left - 6) >= END_STEP
            && strip(right - 7, right - 2) - strip(right + 4, right + 11) >= END_STEP
    }

    /// Whether the rune in this slot, the first being 0, has a tile in a row
    /// that starts at `top`: a dark line down each side, over most of its
    /// height. A letter is not as high.
    fn has_tile(&self, top: i32, slot: i32) -> bool {
        let (left, right) = (TILE.0 + slot * TILE_STEP, TILE.1 + slot * TILE_STEP);
        let lines = top + self.layout.len(8)..top + self.layout.len(44);
        // The paper between two tiles, or right of the last one. There a wide
        // reward's first letter can stand in this strip, and it would darken the
        // mean; the upper quartile is still paper.
        let (from, to) = (self.layout.x(right + 3), self.layout.x(right + 7));
        let strip = lines.clone().flat_map(|y| self.across(y, from, to));
        let mut strip: Vec<u8> = strip.copied().collect();
        strip.sort_unstable();
        let paper = f64::from(strip.get(strip.len() * 3 / 4).copied().unwrap_or(0));
        let dark = |edge: i32| {
            let (from, to) = (self.layout.x(edge - 3), self.layout.x(edge + 3));
            let dark = lines.clone().filter(|y| {
                let least = self.across(*y, from, to).iter().min();
                least.is_some_and(|l| f64::from(*l) < 0.75 * paper)
            });
            dark.count() * 10 >= lines.len() * 9
        };
        dark(left) && dark(right)
    }

    /// How many of a low row's runes there are at most: the last slot with a
    /// tile.
    pub(crate) fn runes_beside(&self, top: i32) -> i32 {
        (0..RUNES_BESIDE)
            .rev()
            .find(|slot| self.has_tile(top, *slot))
            .map_or(0, |slot| slot + 1)
    }

    /// Whether a row that starts at `top` has its reward on the line of its
    /// runes, as a low one does: ink at that line's right end. A high one has
    /// it below that line. So a yes also says that the name is in sight where
    /// the reader takes a low row's from.
    fn has_reward_beside(&self, top: i32) -> bool {
        let area = PixelRect::new(
            self.layout.x(REWARD_END.0),
            top + self.layout.len(8),
            self.layout.x(REWARD_END.1),
            top + self.layout.len(44),
        );
        let dark = INK * self.mean(area);
        let ink = |y: i32| {
            let line = self.across(y, area.left, area.right).iter();
            line.filter(|l| f64::from(**l) < dark).count()
        };
        let inked: usize = (area.top..area.bottom).map(ink).sum();
        inked as f64 >= INK_SHARE * f64::from(area.width() * area.height())
    }

    /// Whether a run of light lines is at the view's upper edge and at its
    /// lower one. Up to a seam's width off it still is, because the seam may be
    /// what the edge cuts; but a list at its start keeps its first row clear of
    /// the edge, by two pixels and more.
    fn at_edge(&self, (top, bottom): (i32, i32)) -> (bool, bool) {
        let view = self.view();
        let at_rest = self.layout.y(FIRST_TOP) - view.0;
        let off = self.layout.len(SEAM).min(at_rest - 2);
        (top <= view.0 + off, bottom >= view.1 - off)
    }

    /// What a run of light lines is, when it is a whole row.
    fn whole(&self, (top, bottom): (i32, i32)) -> Option<Kind> {
        let (at_top, at_bottom) = self.at_edge((top, bottom));
        let off = self.layout.len(HEIGHT_OFF);
        let missing = |kind: Kind| self.layout.len(kind.height()) - (bottom - top);
        let kind = [Kind::OneLine, Kind::TwoLines].into_iter().find(|kind| {
            let most = match at_top || at_bottom {
                // In a low client the edges are a pixel off by rounding alone.
                true => self.layout.len(BORDER).max(3),
                false => off,
            };
            (-off..=most).contains(&missing(*kind))
        })?;
        // At the lower edge the reward decides. A sixth tile still counts
        // against a low row, for no low one with six was seen: were there one,
        // it would pass as cut there and get no label.
        let half_of_a_high_one = kind == Kind::OneLine
            && (at_top && !self.has_tile(bottom - self.layout.len(ONE_LINE), 0)
                || at_bottom && (!self.has_reward_beside(top) || self.has_tile(top, RUNES_BESIDE)));
        (!half_of_a_high_one).then_some(kind)
    }

    /// The rows top to bottom.
    pub(crate) fn rows(&self) -> Vec<Shown> {
        let view = self.view();
        let (left, right) = (self.layout.x(ROW.0), self.layout.x(ROW.1));
        let row = |run: (i32, i32)| {
            let (mut top, mut bottom) = run;
            let whole = self.whole(run);
            if let Some(kind) = whole {
                let height = self.layout.len(kind.height());
                // Its middle is the same with the mouse on it and without. At
                // an edge the other end is the one to go by.
                match self.at_edge(run) {
                    (_, true) => bottom = top + height,
                    (true, false) => top = bottom - height,
                    (false, false) => {
                        top = (top + bottom - height).div_euclid(2);
                        bottom = top + height;
                    }
                }
                (top, bottom) = (top.max(view.0), bottom.min(view.1));
            }
            Shown {
                rect: PixelRect::new(left, top, right, bottom),
                whole,
            }
        };
        let runs = self.runs().into_iter();
        runs.filter(|run| self.has_ends(*run)).map(row).collect()
    }

    /// Of `rows`, the ones clear of the view's edges that have neither known
    /// height: they count as cut, and no edge cuts them.
    pub(crate) fn odd(&self, rows: &[Shown]) -> Vec<OddRow> {
        let known = [Kind::OneLine, Kind::TwoLines].map(|kind| self.layout.len(kind.height()));
        let clear = |r: &PixelRect| self.at_edge((r.top, r.bottom)) == (false, false);
        rows.iter()
            .filter(|r| r.whole.is_none() && clear(&r.rect))
            .map(|r| OddRow {
                height: r.rect.height(),
                known,
            })
            .collect()
    }

    /// The top and the bottom of the scrollbar's thumb, if there is one.
    pub(crate) fn thumb(&self) -> Option<(i32, i32)> {
        let (left, right) = (self.layout.x(THUMB.0), self.layout.x(THUMB.1));
        let (top, bottom) = self.view();
        let flat_and_dark = |y: &i32| {
            let line = self.across(*y, left, right);
            let (least, most) = (line.iter().min(), line.iter().max());
            let sum: f64 = line.iter().map(|l| f64::from(*l)).sum();
            let flat = least
                .zip(most)
                .is_some_and(|(least, most)| most - least <= THUMB_FLAT);
            flat && sum <= THUMB_DARK * line.len() as f64
        };
        let mut runs: Vec<(i32, i32)> = Vec::new();
        for y in (top..bottom).filter(flat_and_dark) {
            match runs.last_mut() {
                Some(run) if y - run.1 <= self.layout.len(2) => run.1 = y + 1,
                _ => runs.push((y, y + 1)),
            }
        }
        let longest = runs.into_iter().max_by_key(|run| run.1 - run.0)?;
        (longest.1 - longest.0 >= self.layout.len(THUMB_LEAST)).then_some(longest)
    }

    /// Whether rows are hidden above and below `rows`: a thumb away from an end
    /// says yes. A plain no needs two things that agree, the scrollbar (there
    /// is none, or its thumb is at that end) and the outermost row, whole and
    /// where the list's first or last one stands; without the second the reader
    /// cannot tell. In a panel that is still being drawn the scrollbar may be
    /// missing.
    pub(crate) fn hidden(&self, rows: &[Shown], thumb: Option<(i32, i32)>) -> (Unseen, Unseen) {
        let off = self.layout.len(3).max(2);
        let above = thumb.is_some_and(|t| t.0 > self.layout.y(THUMB_TOP) + off);
        let below = thumb.is_some_and(|t| t.1 < self.layout.y(THUMB_BOTTOM) - off);
        let first = rows
            .first()
            .is_some_and(|r| r.whole.is_some() && r.rect.top <= self.layout.y(FIRST_TOP) + off);
        // With a scrollbar the last row ends where the view does; without one,
        // anywhere above that.
        let end = self.layout.y(LAST_BOTTOM);
        let last = rows.last().is_some_and(|r| {
            r.whole.is_some()
                && r.rect.bottom <= end + off
                && (thumb.is_none() || r.rect.bottom >= end - off)
        });
        let unseen = |scrolled: bool, in_place: bool| match (scrolled, in_place) {
            (true, _) => Unseen::Yes,
            (false, true) => Unseen::No,
            (false, false) => Unseen::Unknown,
        };
        (unseen(above, first), unseen(below, last))
    }

    /// Whether `now` shows the same rows and the same scrollbar, whichever row
    /// the mouse is on. That row's border is wider and its paper lighter by
    /// less than [`SHADE`] (measured: 25); its runes and its text stay as they
    /// are, and so does every pixel of the others.
    ///
    /// The marks on the tiles have no say of their own. Part of the gold frame is
    /// within [`SHADE`] of the paper it covers, as the blue edge is of the
    /// red-brown one, so a mark can read otherwise in the same rows; but a frame
    /// drawn or gone in full may change more pixels than [`STRAY`], and then
    /// these are other rows.
    pub(crate) fn same_rows(&self, now: &Picture<'_>) -> bool {
        self.shows(now, &self.rows(), &now.rows())
    }

    /// Whether `now` shows the same rows ([`Picture::same_rows`]) and the same
    /// marks on their tiles, compared as marks: the gold frame tells which rune
    /// a row passes on.
    pub(crate) fn same(&self, now: &Picture<'_>) -> bool {
        let (before, rows) = (self.rows(), now.rows());
        self.shows(now, &before, &rows) && self.tiles(&before) == now.tiles(&rows)
    }

    /// [`Picture::same_rows`], with the rows of this picture and of `now`.
    fn shows(&self, now: &Picture<'_>, before: &[Shown], rows: &[Shown]) -> bool {
        let near = |a: i32, b: i32, off: i32| (a - b).abs() <= off;
        let bar = match (self.thumb(), now.thumb()) {
            (Some(a), Some(b)) => near(a.0, b.0, 1) && near(a.1, b.1, 1),
            (a, b) => a.is_none() && b.is_none(),
        };
        if !bar || before.len() != rows.len() {
            return false;
        }
        let border = self.layout.len(3).max(2);
        let mut pairs = before.iter().zip(rows);
        let in_place = pairs.all(|(a, b)| {
            a.whole == b.whole
                && near(a.rect.top, b.rect.top, border)
                && near(a.rect.bottom, b.rect.bottom, border)
        });
        // Clear of the border under the mouse on all sides; without a row, all
        // there is.
        let inside: Vec<PixelRect> = match before.is_empty() {
            true => vec![self.area],
            false => {
                let (left, right) = (self.layout.x(ROW.0 + 5), self.layout.x(ROW.1 - 5));
                let clear = self.layout.len(5).max(3);
                let of = |r: &Shown| {
                    PixelRect::new(left, r.rect.top + clear, right, r.rect.bottom - clear)
                };
                before.iter().map(of).collect()
            }
        };
        let changed = |area: &PixelRect| -> i32 {
            let line = |y: i32| {
                let before = self.across(y, area.left, area.right).iter();
                let pairs = before.zip(now.across(y, area.left, area.right));
                pairs.filter(|(a, b)| a.abs_diff(**b) > SHADE).count() as i32
            };
            (area.top..area.bottom).map(line).sum()
        };
        in_place && inside.iter().map(changed).sum::<i32>() <= self.layout.len(STRAY)
    }

    /// The box around the rows and the scrollbar.
    pub(crate) fn list(&self, rows: &[Shown], thumb: Option<(i32, i32)>) -> PixelRect {
        let (left, right) = (self.layout.x(ROW.0), self.layout.x(ROW.1));
        let (top, bottom) = self.view();
        match thumb {
            Some(_) => PixelRect::new(left, top, self.layout.x(BAR.1), bottom),
            None => PixelRect::new(
                left,
                rows.first().map_or(top, |r| r.rect.top),
                right,
                rows.last().map_or(bottom, |r| r.rect.bottom),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ClientSize;

    const SIZES: [(u32, u32); 4] = [(2560, 1440), (1920, 1080), (3440, 1417), (1280, 720)];

    /// Rows drawn alike, one below the other, in greys as bright as the game's.
    /// A row's height is set apart from its number of runes: what makes the
    /// game draw a high one is not established.
    #[derive(Debug, Clone, Copy)]
    struct Drawn {
        size: (u32, u32),
        kind: Kind,
        runes: i32,
        /// How wide the reward's name is.
        reward: i32,
        scrolled: i32,
    }

    impl Drawn {
        fn layout(&self) -> Layout {
            let (width, height) = self.size;
            Layout::of(ClientSize { width, height }).expect("a size it places")
        }

        /// From one row's top to the next one's.
        fn step(&self) -> i32 {
            self.kind.height() + 11
        }

        /// Each row's top and bottom, whether it shows or not.
        fn rows(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
            let top = |k: i32| FIRST_TOP - self.scrolled + k * self.step();
            (0..16).map(move |k| (top(k), top(k) + self.kind.height()))
        }

        /// What is copied of the list.
        fn copy(&self) -> Image {
            let layout = self.layout();
            let area = layout.areas().list;
            let (width, height) = (area.width() as usize, area.height() as usize);
            let mut bgra = vec![104; width * height * 4];
            // Cut off where the view ends; a thin line covers a pixel at least.
            let mut fill = |[left, top, right, bottom]: [i32; 4], grey: u8| {
                let (top, bottom) = (top.clamp(VIEW.0, VIEW.1), bottom.clamp(VIEW.0, VIEW.1));
                if top == bottom {
                    return;
                }
                let (left, top) = (layout.x(left), layout.y(top));
                let (right, bottom) = (layout.x(right), layout.y(bottom));
                for y in top..bottom.max(top + 1) {
                    let at = |x: i32| ((y - area.top) * area.width() + x - area.left) as usize * 4;
                    bgra[at(left)..at(right.max(left + 1))].fill(grey);
                }
            };
            for (top, bottom) in self.rows() {
                fill([ROW.0, top, ROW.1, bottom], 160);
                for rune in 0..self.runes {
                    let (left, right) = (TILE.0 + rune * TILE_STEP, TILE.1 + rune * TILE_STEP);
                    fill([left, top + 3, right, top + 48], 50);
                    fill([left + 1, top + 4, right - 1, top + 47], 195);
                }
                // Thin letters: a tenth of the reward's place is ink, as little
                // as in the shots.
                let line = match self.kind {
                    Kind::OneLine => top,
                    Kind::TwoLines => bottom - ONE_LINE,
                };
                for left in (715 - self.reward..713).step_by(14) {
                    fill([left, line + 14, left + 2, line + 38], 15);
                }
            }
            Image {
                width: width as u32,
                height: height as u32,
                bgra,
            }
        }

        /// Asserts of every row that shows whether it is a whole one, and gives
        /// how many parts of a high row at the view's lower edge were as high
        /// as a low one.
        fn check(&self) -> usize {
            let layout = self.layout();
            let copy = self.copy();
            let shown = Picture::of(&copy, layout).expect("its area").rows();
            let mut halves = 0;
            for (top, bottom) in self.rows() {
                let (top, bottom) = (layout.y(top), layout.y(bottom));
                let (first, last) = (layout.y(VIEW.0), layout.y(VIEW.1));
                let middle = |r: &PixelRect| (r.top + r.bottom) / 2;
                let mut there = shown.iter().filter(|r| r.whole.is_some());
                let whole = there.any(|r| (top..bottom).contains(&middle(&r.rect)));
                // In the client's own pixels, as the border's allowance is.
                let missing = (first - top).max(bottom - last);
                if missing <= 2 {
                    assert!(whole, "{self:?}: the row at {top} is whole");
                } else if missing > layout.len(BORDER).max(3) + 1 {
                    assert!(!whole, "{self:?}: the row at {top} is cut");
                }
                let half = (last - top - layout.len(ONE_LINE)).abs() <= 3;
                halves += usize::from(self.kind == Kind::TwoLines && half);
            }
            halves
        }
    }

    /// Few runes and a long name in a high row, cut anywhere: neither half of it
    /// is a low row.
    #[test]
    fn a_high_row_with_few_runes_is_never_half_a_row() {
        for size in SIZES {
            for runes in 1..=6 {
                let mut halves = 0;
                for scrolled in 0..Kind::TwoLines.height() + 11 {
                    let list = Drawn {
                        size,
                        kind: Kind::TwoLines,
                        runes,
                        reward: 480,
                        scrolled,
                    };
                    halves += list.check();
                }
                assert!(halves >= 5, "{size:?}, {runes} runes: {halves} halves");
            }
        }
    }

    /// The other side: a low row that lacks its border alone stays a whole one,
    /// with the narrowest reward seen, a narrower one, and the widest seen.
    #[test]
    fn a_low_row_is_whole_while_only_its_border_is_cut() {
        for size in SIZES {
            for (runes, reward) in [(1, 110), (2, 148), (3, 148), (4, 203), (5, 203), (5, 360)] {
                for scrolled in 0..Kind::OneLine.height() + 11 {
                    let list = Drawn {
                        size,
                        kind: Kind::OneLine,
                        runes,
                        reward,
                        scrolled,
                    };
                    list.check();
                }
            }
        }
    }
}
