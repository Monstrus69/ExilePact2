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
//! because half of a high row is as high as a low one, the runes have to be
//! those of a low one, too: present at its left end, and five at most.

use qt_screen::{Image, PixelRect};

use crate::layout::{
    Layout, BAR, FIRST_TOP, LAST_BOTTOM, ONE_LINE, ROW, RUNES_BESIDE, THUMB, THUMB_BOTTOM,
    THUMB_TOP, TILE, TILE_STEP, TWO_LINES, VIEW,
};
use crate::Unseen;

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
    fn across(&self, y: i32, left: i32, right: i32) -> &[u8] {
        let area = self.area;
        let y = y.clamp(area.top, area.bottom - 1) - area.top;
        let left = left.clamp(area.left, area.right);
        let right = right.clamp(left, area.right);
        let at = |x: i32| (y * area.width() + x - area.left) as usize;
        &self.luma[at(left)..at(right)]
    }

    /// The view's first line, and the one past its last.
    fn view(&self) -> (i32, i32) {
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
        // The paper between two tiles, or right of the last one.
        let paper = self.mean(PixelRect::new(
            self.layout.x(right + 3),
            lines.start,
            self.layout.x(right + 7),
            lines.end,
        ));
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
        let half_of_a_high_one = kind == Kind::OneLine
            && (at_top && !self.has_tile(bottom - self.layout.len(ONE_LINE), 0)
                || at_bottom && self.has_tile(top, RUNES_BESIDE));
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
    pub(crate) fn same(&self, now: &Picture<'_>) -> bool {
        let near = |a: i32, b: i32, off: i32| (a - b).abs() <= off;
        let bar = match (self.thumb(), now.thumb()) {
            (Some(a), Some(b)) => near(a.0, b.0, 1) && near(a.1, b.1, 1),
            (a, b) => a.is_none() && b.is_none(),
        };
        let (before, rows) = (self.rows(), now.rows());
        if !bar || before.len() != rows.len() {
            return false;
        }
        let border = self.layout.len(3).max(2);
        let mut pairs = before.iter().zip(&rows);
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
