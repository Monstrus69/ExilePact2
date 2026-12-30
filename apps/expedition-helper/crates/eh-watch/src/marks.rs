//! The runes' tiles of the whole rows, by colour: how many a row has, which of
//! them have the gold frame and which the blue corners, and which look alike.
//!
//! **The two marks lie on different pixels.** The gold frame is a band just
//! outside of the tile. The blue corners change the tile's own thin edge, from
//! red-brown to blue. So a tile with both shows each of them whole.
//!
//! **A mark is told by both sides of the tile**, over the lines between its
//! corners: the share of lines that have a pixel of the mark's colour there.
//! The top and the bottom are left out, because the view cuts the frame's
//! bottom in a last row, and the light under the mouse touches both.
//!
//! The figures beside the limits are of the owner's 14 screenshots of an open
//! list, which show 7 different lists, and of the Tome: 114 whole rows at client
//! heights of 1440, 1417 and 1080. "Scaled" are the ones of 1440 resampled to
//! 720, 900, 1200 and 2160, which is no measurement of the game (`tests/shots.rs`
//! prints them all). There the marks fade below 1080 and never appear where there
//! are none.

use qt_screen::Image;

use crate::layout::{Layout, ONE_LINE, TILE, TILE_STEP, TWO_LINES};
use crate::rows::{Kind, Picture, Shown};
use crate::tiles::{Look, Looks, Mark, Tile, TileAt};
use crate::ClientSize;

/// A tile's top and bottom edge below its row's top.
const TILE_DOWN: (i32, i32) = (3, 48);
/// What is left out of a tile's sides at each end: its corners.
const CORNER: i32 = 6;
/// The most runes a row is looked at for. The longest combination known has ten
/// (poe2db's list, read 2026-12-28); the longest seen in the game has nine.
const SLOTS: i32 = 10;

/// A tile is there when so many of the lines on both its sides have its edge.
/// Measured on the weaker side: every one of the 546 tiles 1.00, scaled 0.25
/// and more. On the stronger side of the empty slots, some with letters in
/// them: 0.00, scaled too.
const TILE_SEEN: f64 = 0.15;
/// A mark is there when so many of the lines on both sides have it. Measured on
/// the weaker side: gold 0.92 and more, blue 1.00. Scaled to 900 and more: 0.80
/// and more, the blue ones less than this only at 720.
const MARK_YES: f64 = 0.6;
/// A mark is missing when no side has more. Measured without a mark, on the
/// stronger side: gold 0.12 and less, blue 0.00, and scaled the same. The
/// faintest one there is, blue and scaled to 720, has 0.25 on its weaker side.
/// In between the answer is unsure.
const MARK_NO: f64 = 0.18;

/// Two glyphs are alike from this correlation on, and different up to the
/// other one. Measured within one picture, by the names poe2db gives these
/// rows' runes: of one name 0.81 and more, of two names 0.55 and less; scaled
/// 0.74 and more, 0.59 and less.
const ALIKE: f64 = 0.70;
const DIFFERENT: f64 = 0.62;
/// How far inside of its tile's edges a glyph is looked at. The gold frame does
/// not reach there; the blue corners' squares do, by 3. No picture has a rune
/// both fixed and not, so that was measured across pictures at a height of 1440:
/// a fixed rune and the same one elsewhere correlate at 0.94 and more.
const INSET: i32 = 4;
/// A glyph is compared as so many means across and down, whatever the size of
/// the client. The lowest client's tiles have a pixel for each.
const CELLS: usize = 18;
/// The least spread of a glyph's brightness that there is something to compare.
const PLAIN: f64 = 2.0;

/// The frame's bright band. With 70 and 45 for red and green over blue the
/// frames still have 0.78 and more; with 45 and 30 one side alone of a slot
/// without one has 0.44, and with 40 and 25 bare paper passes.
fn is_gold([b, g, r]: [i32; 3]) -> bool {
    r - b > 50 && g - b > 35 && r > 140
}

/// The tile's edge with the blue corners. From 5 to 20 the marked and the others
/// keep 0.92 and more, and 0.03 and less.
fn is_blue([b, _, r]: [i32; 3]) -> bool {
    b - r > 10
}

/// A tile's edge, with the blue corners or without. The parchment and the ink
/// on it have more green: at 0.87 of the red they begin to pass, and at 0.70
/// some edges no longer do.
fn is_edge([b, g, r]: [i32; 3]) -> bool {
    r - b > 30 && f64::from(g) < 0.82 * f64::from(r) || is_blue([b, g, r])
}

/// The shares of lines that a slot of a row was judged by, on its left side and
/// on its right one: for the tests that look at real pictures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shares {
    pub edge: [f64; 2],
    pub gold: [f64; 2],
    pub blue: [f64; 2],
}

/// The numbers behind the tiles of a copy ([`measured`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Measured {
    /// Every slot of each row, with a tile or without; none for a cut row.
    pub slots: Vec<Vec<Shares>>,
    /// Every two tiles, and how much they correlate; `None` when one of them
    /// has nothing on it.
    pub pairs: Vec<(TileAt, TileAt, Option<f64>)>,
}

/// What the reader's answers about the tiles rest on, for the tests that look
/// at real pictures and print it. The app has no use for it.
pub fn measured(client: ClientSize, list: &Image) -> Option<Measured> {
    let picture = Layout::of(client).and_then(|layout| Picture::of(list, layout))?;
    let rows = picture.rows();
    let slots = |row: &Shown| -> Vec<Shares> {
        let top = picture.tiles_row(row);
        let shares = |top| (0..SLOTS).map(move |slot| (top, slot));
        let slots = top.into_iter().flat_map(shares);
        slots.map(|(top, slot)| picture.shares(top, slot)).collect()
    };
    let glyphs = picture.glyphs(&rows, &picture.tiles(&rows));
    let mut pairs = Vec::new();
    for (row, those) in glyphs.iter().enumerate() {
        for (tile, glyph) in those.iter().enumerate() {
            let at = TileAt { row, tile };
            pairs.extend(pairs_before(&glyphs, at).map(|(b, other)| (b, at, other.like(glyph))));
        }
    }
    Some(Measured {
        slots: rows.iter().map(slots).collect(),
        pairs,
    })
}

/// The glyphs before one, in the order of the tiles.
fn pairs_before(glyphs: &[Vec<Glyph>], at: TileAt) -> impl Iterator<Item = (TileAt, &Glyph)> {
    let all = glyphs.iter().enumerate().flat_map(|(row, those)| {
        let tiles = those.iter().enumerate();
        tiles.map(move |(tile, glyph)| (TileAt { row, tile }, glyph))
    });
    all.take_while(move |(b, _)| *b < at)
}

/// A mark by the shares of its two sides.
fn mark([left, right]: [f64; 2]) -> Mark {
    if left.min(right) >= MARK_YES {
        Mark::Yes
    } else if left.max(right) <= MARK_NO {
        Mark::No
    } else {
        Mark::Unsure
    }
}

/// The inside of a tile as means of its brightness, for as long as one read
/// takes. As it stands and moved by a pixel each way, because a tile's place is
/// rounded to pixels; `None` when nothing is on it.
pub(crate) struct Glyph(Option<[Vec<f64>; 9]>);

/// The one of a [`Glyph`]'s nine that is not moved.
const IN_PLACE: usize = 4;

impl Glyph {
    /// How much two correlate, at best. Brighter paper, as under the mouse, does
    /// not matter to it.
    fn like(&self, other: &Glyph) -> Option<f64> {
        let (this, others) = (&self.0.as_ref()?[IN_PLACE], other.0.as_ref()?);
        let with = |o: &Vec<f64>| this.iter().zip(o).map(|(a, b)| a * b).sum::<f64>();
        Some(others.iter().map(with).fold(-1.0, f64::max))
    }

    fn look(&self, other: &Glyph) -> Look {
        match self.like(other) {
            Some(like) if like >= ALIKE => Look::Alike,
            Some(like) if like <= DIFFERENT => Look::Different,
            _ => Look::Unsure,
        }
    }
}

impl Picture<'_> {
    /// The top of a whole row as the runes' tiles stand below it. Where the
    /// view's upper edge cuts the border off, it is above what shows.
    fn tiles_row(&self, row: &Shown) -> Option<i32> {
        let height = match row.whole? {
            Kind::OneLine => ONE_LINE,
            Kind::TwoLines => TWO_LINES,
        };
        Some(match row.rect.top > self.view().0 {
            true => row.rect.top,
            false => row.rect.bottom - self.layout.len(height),
        })
    }

    /// The share of the lines from `top` to `bottom` that have a pixel of a
    /// colour between `left` and `right`, those two unscaled.
    fn share(
        &self,
        (top, bottom): (i32, i32),
        (left, right): (i32, i32),
        is: fn([i32; 3]) -> bool,
    ) -> f64 {
        let area = self.area;
        let (left, right) = (self.layout.x(left), self.layout.x(right));
        let has = |y: &i32| {
            let y = (*y).clamp(area.top, area.bottom - 1) - area.top;
            let at = |x: i32| (y * area.width() + x - area.left) as usize * 4;
            let mut pixels = self.image.bgra[at(left)..at(right)].chunks_exact(4);
            pixels.any(|p| is([p[0], p[1], p[2]].map(i32::from)))
        };
        (top..bottom).filter(has).count() as f64 / f64::from((bottom - top).max(1))
    }

    /// How much of the edge and of the marks a slot shows, in a row whose top is
    /// at `top`. The next tile stands 9 further on: no slot sees its
    /// neighbour's frame.
    fn shares(&self, top: i32, slot: i32) -> Shares {
        let (left, right) = (TILE.0 + slot * TILE_STEP, TILE.1 + slot * TILE_STEP);
        let lines = (
            top + self.layout.len(TILE_DOWN.0 + CORNER),
            top + self.layout.len(TILE_DOWN.1 - CORNER),
        );
        let edges = [(left - 1, left + 3), (right - 3, right + 1)];
        let frame = [(left - 5, left), (right, right + 4)];
        Shares {
            edge: edges.map(|across| self.share(lines, across, is_edge)),
            gold: frame.map(|across| self.share(lines, across, is_gold)),
            blue: edges.map(|across| self.share(lines, across, is_blue)),
        }
    }

    /// The tiles of each row, left to right; none of a cut one. There are as
    /// many as the last slot with a tile says: one before it whose edge does not
    /// show is there all the same.
    pub(crate) fn tiles(&self, rows: &[Shown]) -> Vec<Vec<Tile>> {
        let of = |row: &Shown| {
            let Some(top) = self.tiles_row(row) else {
                return Vec::new();
            };
            let slots: Vec<Shares> = (0..SLOTS).map(|slot| self.shares(top, slot)).collect();
            let there = |s: &Shares| s.edge[0].min(s.edge[1]) >= TILE_SEEN;
            let count = slots.iter().rposition(there).map_or(0, |last| last + 1);
            let tile = |s: &Shares| Tile {
                gold: mark(s.gold),
                blue: mark(s.blue),
            };
            slots[..count].iter().map(tile).collect()
        };
        rows.iter().map(of).collect()
    }

    /// How the tiles of the picture look beside each other.
    pub(crate) fn looks(&self, rows: &[Shown], tiles: &[Vec<Tile>]) -> Looks {
        let glyphs = self.glyphs(rows, tiles);
        let counts: Vec<usize> = tiles.iter().map(Vec::len).collect();
        let glyph = |at: TileAt| &glyphs[at.row][at.tile];
        Looks::of(&counts, |a, b| glyph(a).look(glyph(b)))
    }

    fn glyphs(&self, rows: &[Shown], tiles: &[Vec<Tile>]) -> Vec<Vec<Glyph>> {
        let of = |(row, tiles): (&Shown, &Vec<Tile>)| {
            let tops = self.tiles_row(row).into_iter();
            let slots = tops.flat_map(|top| (0..tiles.len() as i32).map(move |slot| (top, slot)));
            slots.map(|(top, slot)| self.glyph(top, slot)).collect()
        };
        rows.iter().zip(tiles).map(of).collect()
    }

    fn glyph(&self, top: i32, slot: i32) -> Glyph {
        let left = self.layout.x(TILE.0 + slot * TILE_STEP + INSET);
        let top = top + self.layout.len(TILE_DOWN.0 + INSET);
        let size = self.layout.len(TILE.1 - TILE.0 - 2 * INSET) as usize;
        let mut plain = false;
        let moved = std::array::from_fn(|k| {
            let (dx, dy) = (k as i32 % 3 - 1, k as i32 / 3 - 1);
            let mut cells = self.cells(left + dx, top + dy, size);
            let mean = cells.iter().sum::<f64>() / cells.len() as f64;
            cells.iter_mut().for_each(|c| *c -= mean);
            let length = cells.iter().map(|c| c * c).sum::<f64>().sqrt();
            plain |= length < PLAIN * CELLS as f64;
            cells.iter_mut().for_each(|c| *c /= length.max(1.0));
            cells
        });
        Glyph((!plain).then_some(moved))
    }

    /// The mean brightness of each of [`CELLS`] by as many parts of a square.
    fn cells(&self, left: i32, top: i32, size: usize) -> Vec<f64> {
        let part = |k: usize| k * size / CELLS..(k + 1) * size / CELLS;
        let mut cells = Vec::with_capacity(CELLS * CELLS);
        for down in 0..CELLS {
            for across in 0..CELLS {
                let (mut sum, mut pixels) = (0u32, 0u32);
                for y in part(down) {
                    let line = self.across(top + y as i32, left, left + size as i32);
                    let line = &line[part(across)];
                    sum += line.iter().map(|l| u32::from(*l)).sum::<u32>();
                    pixels += line.len() as u32;
                }
                cells.push(f64::from(sum) / f64::from(pixels.max(1)));
            }
        }
        cells
    }
}
