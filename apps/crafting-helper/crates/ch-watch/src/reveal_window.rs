//! The reveal window (the Well of Souls) in a copy of the game's client: its
//! panel, the panel's rows, and which of OCR's lines belong to which option.
//!
//! Measured on the owner's screenshots of 2026-12-26 (three reveals, 2560 x
//! 1440 and 1920 x 1080) and 2026-12-27 (one, 3440 x 1417; the research
//! note's `## Reveal window (Well of Souls)`). Lengths are given for a
//! 1440-pixel client and scaled by the client's height. That it is the height
//! and not the width is measured on the last one, whose shape differs: its
//! frame is 687 pixels wide, where its height makes it 688 and its width would
//! make it 939. A client narrower than 16:9 was not seen, so what scales the
//! window there is not established; a window the lengths do not fit is not
//! found.
//!
//! - **The panel** the options stand in has a frame on all four sides: a band
//!   [`BAND`] pixels thick, brighter than the dark lines along both its
//!   edges. No stored picture is compared: a side is a line where that holds
//!   over [`SIDE_SHARE`] of its length ([`Plane::edge_share`]). The window
//!   before the reveal has the same title and no such frame, and it stands
//!   further left with the inventory open, so its place is searched for.
//! - **The rows** are the panel's whole inside: each [`ROW`] pixels high,
//!   nothing between them, one dark line above the first and one below the
//!   last. Each begins and ends darker than its middle, lit or not, so where
//!   two meet is a dark line across the panel ([`Plane::rows_meet`]). When
//!   the inside is a whole number of rows and every pair meets where it
//!   should, the rows are all there are; that, never their number, is what
//!   makes a set complete.
//! - **The text** is far brighter than anything else in a row ([`INK`]),
//!   whatever the row's light, but for the flecks along a lit row's edges
//!   ([`ROW_EDGE`]). It is centred, in lines of its own, with a thin line
//!   under some words. So how many lines a row has, how far each reaches and
//!   how many words it holds ([`Plane::words`]) is known without OCR, and an
//!   option OCR read only in part is told: its lines are left out, since one
//!   line of a two-line modifier, or a line without one of its words, may be
//!   another modifier's whole text.
//! - **Whose window it is** is said by its title or its button's word, which
//!   OCR reads with the options.

use qt_screen::{fuzzy_score, normalize, Image, PixelLine, PixelRect};

use crate::locator::{Pixels, BASE_HEIGHT};
use crate::{OptionBox, OptionSet, RevealWindow};

/// The frame's thickness.
const BAND: f64 = 7.0;
/// Between the frame's sides.
const INSIDE: f64 = 685.0;
/// One option's row.
const ROW: f64 = 108.0;
/// The most rows looked for.
const MOST_ROWS: i32 = 8;
/// The dark lines above the first row and below the last, together, pixels
/// at any size.
const DARK_LINES: i32 = 2;
/// The frame's band is brighter than the darker of the two pixels on either
/// side of it by more than this (luma, 0-255).
const RISE: u32 = 6;
/// A side of the frame shows over this share of its length. Measured over one
/// row's height: the weakest of top, left and right shows over 0.90 or more in
/// the six shots with options (least with the first row pointed at, at 1080),
/// and over 0.71 at most anywhere in the sixteen others
/// (`nothing_else_comes_near_the_frame`).
const SIDE_SHARE: f64 = 0.8;
/// The least share of a side that must be visible beside the app's own
/// windows for it to be judged.
const SEEN_SHARE: f64 = 0.25;
/// The frame's corners are left out of its sides.
const CORNER: f64 = 4.0;
/// Two rows meet at a line this much darker than the rows around it.
const MEET_RATIO: f64 = 1.3;
/// A pixel of an option's text is this bright: grey text reaches 166 and lit
/// text 186, the ground of a lit row 74 away from its edges.
const INK: u32 = 100;
/// A lit row's bright flecks lie this near its upper and lower edge.
const ROW_EDGE: f64 = 13.0;
/// A run of rows with ink lower than this is the line under a word, and one
/// higher than [`TALLEST`] is two lines run together.
const THINNEST: f64 = 6.0;
const TALLEST: f64 = 26.0;
/// Between two words no column is as bright as [`LETTER_INK`] over more than
/// [`WORD_GAP`]. Measured on the 20 lines of the six shots, grey and lit, and
/// on the tooltips' modifier lines, which have the same letters: at 1440 at
/// most 5 pixels between two letters and at least 7 between two words, at
/// 1080 at most 4 and at least 5 (`words_stand_further_apart_than_letters`).
/// At [`INK`] thin strokes are lost at 1080, and letters stand 5 apart too.
/// The ground of a lit row is 74 at most.
const LETTER_INK: u32 = 80;
const WORD_GAP: f64 = 6.0;
/// Two lines of one option start this close; two options' never do.
const LINE_STEP: f64 = 40.0;
/// How far OCR's box may end from the ink it read, and a centred line's two
/// halves may differ.
const TEXT_SLACK: f64 = 4.0;

/// The title's strip and the plate the title is written on, the close button
/// (from the panel's top left corner) and the button below the panel (from
/// its left edge and the bottom frame's first row): left, top, right, bottom.
const TITLE_STRIP: [f64; 4] = [199.0, -382.0, 499.0, -322.0];
const TITLE: [f64; 4] = [210.0, -374.0, 488.0, -327.0];
const CLOSE: [f64; 4] = [490.0, -371.0, 528.0, -331.0];
const BUTTON: [f64; 4] = [236.0, 9.0, 463.0, 62.0];

/// The window's title and its button's word while options are on offer.
const TITLE_WORDS: &str = "the well of souls";
const BUTTON_WORD: &str = "confirm";
/// How well OCR's text must contain one of them.
const WORDS_THRESHOLD: f64 = 0.85;

/// Where a look that found no window gave up, nearest to a window last. No
/// panel's top, no sides to it, no bottom, and a frame with neither the
/// window's title nor its button.
pub(crate) const NO_TOP: &str = "no panel top";
pub(crate) const NO_SIDES: &str = "no panel sides";
pub(crate) const NO_BOTTOM: &str = "no panel bottom";
pub(crate) const NO_WORDS: &str = "no title or button";

/// The panel, in the copy's own pixels.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Panel {
    /// The frame's outer edge.
    pub frame: PixelRect,
    /// What the frame encloses.
    pub inside: PixelRect,
    /// The rows, top to bottom; empty when they are not proven to be all of
    /// the inside.
    pub rows: Vec<PixelRect>,
    scale: f64,
}

impl Panel {
    fn at(&self, [left, top, right, bottom]: [f64; 4], from: i32) -> PixelRect {
        let px = |v: f64| (v * self.scale).round() as i32;
        let x = self.frame.left;
        PixelRect::new(
            x + px(left),
            from + px(top),
            x + px(right),
            from + px(bottom),
        )
    }

    /// Where the title is read.
    pub fn title_strip(&self) -> PixelRect {
        self.at(TITLE_STRIP, self.frame.top)
    }

    /// The button below the panel.
    pub fn button(&self) -> PixelRect {
        self.at(BUTTON, self.inside.bottom)
    }

    /// What of the window's own a badge beside the panel must leave free:
    /// the title, the close button and the button below.
    fn keep_clear(&self) -> Vec<PixelRect> {
        vec![
            self.at(TITLE, self.frame.top),
            self.at(CLOSE, self.frame.top),
            self.button(),
        ]
    }
}

/// Whether OCR's lines of the title's strip hold the window's title.
pub(crate) fn is_title(lines: &[PixelLine]) -> bool {
    says(lines, TITLE_WORDS)
}

/// Whether OCR's lines of the button hold the word it has while options are
/// on offer.
pub(crate) fn is_button(lines: &[PixelLine]) -> bool {
    says(lines, BUTTON_WORD)
}

fn says(lines: &[PixelLine], words: &str) -> bool {
    let mut lines: Vec<&PixelLine> = lines.iter().collect();
    lines.sort_by_key(|l| (l.bbox.left, l.bbox.top));
    let text: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
    fuzzy_score(words, &normalize(&text.join(" "))) >= WORDS_THRESHOLD
}

/// Along which way a side of the frame runs.
#[derive(Clone, Copy)]
enum Side {
    /// A row of the copy.
    Level,
    /// A column of it.
    Upright,
}

/// The copy's brightness, and the parts of it the app's own windows hide.
pub(crate) struct Plane<'a> {
    w: i32,
    h: i32,
    luma: Vec<u8>,
    hidden: &'a [PixelRect],
}

impl<'a> Plane<'a> {
    pub fn new(image: &Image, hidden: &'a [PixelRect]) -> Self {
        let px = Pixels::new(image);
        let mut luma = Vec::with_capacity((px.w * px.h) as usize);
        for y in 0..px.h {
            luma.extend((0..px.w).map(|x| px.luma(x, y) as u8));
        }
        Plane {
            w: px.w,
            h: px.h,
            luma,
            hidden,
        }
    }

    fn at(&self, x: i32, y: i32) -> u32 {
        u32::from(self.luma[(y * self.w + x) as usize])
    }

    fn is_hidden(&self, x: i32, y: i32) -> bool {
        let inside = |r: &PixelRect| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
        self.hidden.iter().any(inside)
    }

    /// The pixel at `across` on a side's thickness and `along` on its length.
    fn on(&self, side: Side, along: i32, across: i32) -> u32 {
        match side {
            Side::Level => self.at(along, across),
            Side::Upright => self.at(across, along),
        }
    }

    fn hides(&self, side: Side, along: i32, across: i32) -> bool {
        match side {
            Side::Level => self.is_hidden(along, across),
            Side::Upright => self.is_hidden(across, along),
        }
    }

    /// Whether the frame's band, `band` pixels from `pos` on, shows at
    /// `along`; `None` where one of the app's own windows hides it.
    fn edge(&self, side: Side, pos: i32, along: i32, band: i32) -> Option<bool> {
        if self.hides(side, along, pos - 1) || self.hides(side, along, pos + band) {
            return None;
        }
        let dark = |a: i32| {
            let two = [self.on(side, along, a), self.on(side, along, a + 1)];
            two[0].min(two[1]) + RISE
        };
        let sum: u32 = (pos..pos + band).map(|a| self.on(side, along, a)).sum();
        let bright = |than: u32| sum > than * band as u32;
        Some(bright(dark(pos - 2)) && bright(dark(pos + band)))
    }

    /// The copy's extent across a side.
    fn extent(&self, side: Side) -> i32 {
        match side {
            Side::Level => self.h,
            Side::Upright => self.w,
        }
    }

    /// The share of `from..to`, every `step`th pixel, over which the frame's
    /// band shows from `pos` on. 0 where too little of it is visible.
    fn edge_share(&self, side: Side, pos: i32, from: i32, to: i32, band: i32, step: i32) -> f64 {
        if pos < 2 || pos + band + 2 > self.extent(side) {
            return 0.0;
        }
        let (mut hits, mut seen, mut all) = (0, 0, 0);
        for along in (from..to).step_by(step as usize) {
            all += 1;
            if let Some(hit) = self.edge(side, pos, along, band) {
                seen += 1;
                hits += i32::from(hit);
            }
        }
        if seen == 0 || f64::from(seen) < SEEN_SHARE * f64::from(all) {
            return 0.0;
        }
        f64::from(hits) / f64::from(seen)
    }

    /// The place within two pixels of `near` where the band stands out most
    /// from the lines along both its edges.
    fn sharpest(&self, side: Side, near: i32, from: i32, to: i32, band: i32) -> i32 {
        let line = |a: i32| {
            let seen = (from..to).filter(|&along| !self.hides(side, along, a));
            let (sum, n) = seen.fold((0u32, 0u32), |(sum, n), along| {
                (sum + self.on(side, along, a), n + 1)
            });
            f64::from(sum) / f64::from(n.max(1))
        };
        let first = (near - 2).max(2);
        let last = (near + 2).min(self.extent(side) - band - 2);
        let mut best = (f64::MIN, near);
        for pos in first..=last {
            let mean = (pos..pos + band).map(line).sum::<f64>() / f64::from(band);
            let rise = mean - line(pos - 1).max(line(pos + band));
            if rise > best.0 {
                best = (rise, pos);
            }
        }
        best.1
    }

    /// The reveal window's panel, or where the look for it gave up.
    pub fn panel(&self) -> Result<Panel, &'static str> {
        let scale = f64::from(self.h) / BASE_HEIGHT;
        let at = |v: f64| ((v * scale).round() as i32).max(1);
        let (band, inside, row, corner) = (at(BAND), at(INSIDE), at(ROW), at(CORNER));
        let mut gave_up = NO_TOP;
        if self.w < inside + 2 * band + 4 || self.h < row + 2 * band + 4 {
            return Err(gave_up);
        }
        // Each row of the copy as the frame's top, sampled: where enough of
        // it shows, the sides are looked for.
        let step = at(6.0);
        let columns: Vec<i32> = (0..self.w).step_by(step as usize).collect();
        let span = ((inside - 2 * corner) / step) as usize;
        for y in 2..self.h - 2 * band - row - 4 {
            // Hits and visible samples before each column.
            let mut before = Vec::with_capacity(columns.len() + 1);
            before.push((0i32, 0i32));
            let (mut hits, mut seen) = (0, 0);
            for &x in &columns {
                if let Some(hit) = self.edge(Side::Level, y, x, band) {
                    seen += 1;
                    hits += i32::from(hit);
                }
                before.push((hits, seen));
            }
            for (n, &x) in columns.iter().enumerate() {
                let Some(end) = before.get(n + span) else {
                    break;
                };
                let (hits, seen) = (end.0 - before[n].0, end.1 - before[n].1);
                if f64::from(seen) < SEEN_SHARE * span as f64
                    || f64::from(hits) < SIDE_SHARE * f64::from(seen)
                {
                    continue;
                }
                if gave_up == NO_TOP {
                    gave_up = NO_SIDES;
                }
                let (from, to) = (y + band + corner, y + band + row);
                for left in x - corner - step + 1..=x - corner {
                    let sides = [left - band, left + inside];
                    let shown = |&pos: &i32| {
                        self.edge_share(Side::Upright, pos, from, to, band, step) >= SIDE_SHARE
                    };
                    if !sides.iter().all(shown) {
                        continue;
                    }
                    match self.panel_at(left, y, scale) {
                        Ok(panel) => return Ok(panel),
                        Err(NO_BOTTOM) => gave_up = NO_BOTTOM,
                        Err(_) => {}
                    }
                }
            }
        }
        Err(gave_up)
    }

    /// The panel whose inside starts near `left` under a frame whose top is
    /// near `top`, every side of it held to its whole length.
    fn panel_at(&self, left: i32, top: i32, scale: f64) -> Result<Panel, &'static str> {
        let at = |v: f64| ((v * scale).round() as i32).max(1);
        let (band, inside, row, corner) = (at(BAND), at(INSIDE), at(ROW), at(CORNER));
        let (x0, x1) = (left + corner, left + inside - corner);
        let shows = |side: Side, pos: i32, from: i32, to: i32| {
            self.edge_share(side, pos, from, to, band, 1) >= SIDE_SHARE
        };
        let top = self.sharpest(Side::Level, top, x0, x1, band);
        if !shows(Side::Level, top, x0, x1) {
            return Err(NO_TOP);
        }
        let (y0, y1) = (top + band + corner, top + band + row);
        let left = self.sharpest(Side::Upright, left - band, y0, y1, band) + band;
        let right = self.sharpest(Side::Upright, left + inside, y0, y1, band);
        let (x0, x1) = (left + corner, right - corner);
        let sides = |bottom: i32| {
            [left - band, right]
                .iter()
                .all(|&pos| shows(Side::Upright, pos, y0, bottom - corner))
        };
        if !sides(y1) {
            return Err(NO_SIDES);
        }
        // The bottom where a whole number of rows ends, else wherever it is.
        let first = top + band;
        let after = |rows: i32| first + DARK_LINES + (f64::from(rows) * ROW * scale).round() as i32;
        let whole = (1..=MOST_ROWS).map(after);
        let anywhere = (first + row / 2..first + MOST_ROWS * row)
            .filter(|&pos| self.edge_share(Side::Level, pos, x0, x1, band, at(6.0)) >= SIDE_SHARE);
        let bottom = whole
            .chain(anywhere)
            .filter(|&pos| pos + band + 4 <= self.h)
            .map(|pos| self.sharpest(Side::Level, pos, x0, x1, band))
            .find(|&pos| shows(Side::Level, pos, x0, x1) && sides(pos))
            .ok_or(NO_BOTTOM)?;
        let panel = PixelRect::new(left, first, right, bottom);
        Ok(Panel {
            frame: PixelRect::new(left - band, top, right + band, bottom + band),
            inside: panel,
            rows: self.rows(panel, scale),
            scale,
        })
    }

    /// The rows of a panel's inside, when they fill it and meet where they
    /// should; else none.
    fn rows(&self, inside: PixelRect, scale: f64) -> Vec<PixelRect> {
        let filled = f64::from(inside.height() - DARK_LINES) / (ROW * scale);
        let count = filled.round() as i32;
        if count < 1 || (filled - f64::from(count)).abs() * ROW * scale > 2.0 {
            return Vec::new();
        }
        // From the measured height, so that no rounding adds up.
        let each = f64::from(inside.height() - DARK_LINES) / f64::from(count);
        let edge = |n: i32| inside.top + DARK_LINES / 2 + (f64::from(n) * each).round() as i32;
        if !(1..count).all(|n| self.rows_meet(inside, edge(n), scale)) {
            return Vec::new();
        }
        (0..count)
            .map(|n| PixelRect::new(inside.left, edge(n), inside.right, edge(n + 1)))
            .collect()
    }

    /// Whether two rows meet at `y`: a line across the panel darker than what
    /// lies a little above it and a little below.
    fn rows_meet(&self, inside: PixelRect, y: i32, scale: f64) -> bool {
        let at = |v: f64| ((v * scale).round() as i32).max(1);
        let margin = at(20.0);
        let (x0, x1) = (inside.left + margin, inside.right - margin);
        let middle = |rows: std::ops::RangeInclusive<i32>| -> Option<Vec<f64>> {
            rows.map(|r| self.median(r, x0, x1)).collect()
        };
        let mean = |v: Vec<f64>| v.iter().sum::<f64>() / v.len() as f64;
        let (Some(line), Some(above), Some(below)) = (
            middle(y - 2..=y + 2),
            middle(y - at(14.0)..=y - at(11.0)),
            middle(y + at(8.0)..=y + at(11.0)),
        ) else {
            return false;
        };
        let line = line.into_iter().fold(f64::MAX, f64::min).max(1.0) * MEET_RATIO;
        mean(above) >= line && mean(below) >= line
    }

    /// The middle brightness of what is visible of row `y`, columns
    /// `x0..x1`; `None` when that is too little.
    fn median(&self, y: i32, x0: i32, x1: i32) -> Option<f64> {
        if y < 0 || y >= self.h {
            return None;
        }
        let mut seen: Vec<u32> = (x0..x1)
            .filter(|&x| !self.is_hidden(x, y))
            .map(|x| self.at(x, y))
            .collect();
        if (seen.len() as f64) < SEEN_SHARE * f64::from(x1 - x0) {
            return None;
        }
        seen.sort_unstable();
        Some(f64::from(seen[seen.len() / 2]))
    }

    /// The ink of each line of text in `zone`, top to bottom. The lines under
    /// words are left out; two lines that run together are one, higher than a
    /// line can be.
    fn ink(&self, zone: PixelRect, scale: f64) -> Vec<PixelRect> {
        let inked = |x: i32, y: i32| self.at(x, y) >= INK && !self.is_hidden(x, y);
        let mut lines: Vec<PixelRect> = Vec::new();
        let mut open: Option<PixelRect> = None;
        for y in zone.top..=zone.bottom {
            let mut on = (zone.left..zone.right).filter(|&x| y < zone.bottom && inked(x, y));
            match (on.next(), open.as_mut()) {
                (Some(first), Some(line)) => {
                    let last = on.next_back().unwrap_or(first);
                    line.left = line.left.min(first);
                    line.right = line.right.max(last + 1);
                    line.bottom = y + 1;
                }
                (Some(first), None) => {
                    let last = on.next_back().unwrap_or(first);
                    open = Some(PixelRect::new(first, y, last + 1, y + 1));
                }
                (None, _) => lines.extend(open.take()),
            }
        }
        lines.retain(|l| f64::from(l.height()) >= THINNEST * scale);
        lines
    }

    /// Whether any of `ink`'s columns `from..to` has ink.
    fn any_ink(&self, ink: PixelRect, from: i32, to: i32) -> bool {
        (from.max(ink.left)..to.min(ink.right))
            .any(|x| (ink.top..ink.bottom).any(|y| self.at(x, y) >= INK && !self.is_hidden(x, y)))
    }

    /// The widths of the gaps in the line whose ink is `ink`: its columns
    /// without a letter.
    fn gaps(&self, ink: PixelRect) -> Vec<i32> {
        let letter = |&x: &i32| {
            (ink.top..ink.bottom).any(|y| self.at(x, y) >= LETTER_INK && !self.is_hidden(x, y))
        };
        let letters: Vec<i32> = (ink.left..ink.right).filter(letter).collect();
        let gaps = letters.windows(2).map(|two| two[1] - two[0] - 1);
        gaps.filter(|&gap| gap > 0).collect()
    }

    /// How many words that line has, by the gaps between them.
    fn words(&self, ink: PixelRect, scale: f64) -> usize {
        let apart = |&&gap: &&i32| f64::from(gap) > WORD_GAP * scale;
        self.gaps(ink).iter().filter(apart).count() + 1
    }

    /// The options in `panel`, from OCR's `lines` of its inside (boxes in the
    /// copy's pixels). `badges` are the app's own, over which nothing was
    /// read. `None` when no row shows any text.
    pub fn options(
        &self,
        panel: &Panel,
        lines: &[PixelLine],
        badges: &[PixelRect],
    ) -> Option<RevealWindow> {
        let scale = panel.scale;
        let at = |v: f64| ((v * scale).round() as i32).max(1);
        let zone = |r: &PixelRect| {
            PixelRect::new(
                r.left + at(CORNER),
                r.top + at(ROW_EDGE),
                r.right - at(CORNER),
                r.bottom - at(ROW_EDGE),
            )
        };
        // Each option's place, its row's when the rows are proven, and ink.
        let mut found: Vec<(PixelRect, Option<PixelRect>, Vec<PixelRect>)> = Vec::new();
        if panel.rows.is_empty() {
            let mut last = i32::MIN;
            for ink in self.ink(zone(&panel.inside), scale) {
                let near = ink.top.saturating_sub(last) <= at(LINE_STEP);
                last = ink.top;
                match found.last_mut().filter(|_| near) {
                    Some((rect, _, inks)) => {
                        rect.bottom = ink.bottom;
                        inks.push(ink);
                    }
                    None => {
                        let i = panel.inside;
                        let rect = PixelRect::new(i.left, ink.top, i.right, ink.bottom);
                        found.push((rect, None, vec![ink]));
                    }
                }
            }
        } else {
            for row in &panel.rows {
                let ink = self.ink(zone(row), scale);
                if !ink.is_empty() {
                    found.push((*row, Some(*row), ink));
                }
            }
        }
        if found.is_empty() {
            return None;
        }
        let complete = !panel.rows.is_empty() && found.len() == panel.rows.len();
        let mut rows = Vec::with_capacity(found.len());
        let mut options = Vec::with_capacity(found.len());
        for (rect, row, inks) in found {
            let read: Option<Vec<PixelLine>> = inks
                .iter()
                .map(|ink| self.line(panel, *ink, lines, badges))
                .collect();
            rows.push(row);
            options.push(OptionBox {
                rect,
                lines: read.unwrap_or_default(),
            });
        }
        Some(RevealWindow {
            set: OptionSet { options, complete },
            rows,
            panel: panel.frame,
            keep_clear: panel.keep_clear(),
        })
    }

    /// The line of text whose ink is `ink`: OCR's pieces of it, left to
    /// right; `None` when they do not account for all of the ink, to its ends
    /// and word for word. A piece's box spans a word lost inside it, so the
    /// words are counted. Where a badge cuts the line, its box ends at the
    /// badge's edge and the words are not counted: the text is known to be
    /// cut, and who asked reads it again without the badge.
    fn line(
        &self,
        panel: &Panel,
        ink: PixelRect,
        lines: &[PixelLine],
        badges: &[PixelRect],
    ) -> Option<PixelLine> {
        if f64::from(ink.height()) > TALLEST * panel.scale {
            return None;
        }
        let slack = (TEXT_SLACK * panel.scale).ceil() as i32;
        // The two halves of a centred line are alike: where the one seen
        // whole says that the text goes on under a badge, it does.
        let sum = panel.inside.left + panel.inside.right;
        let level = |b: &&PixelRect| b.top < ink.bottom && ink.top < b.bottom;
        let cut_right = (badges.iter().filter(level))
            .filter(|b| b.left > ink.left && ink.right <= b.left + 1)
            .filter(|b| sum - ink.left > b.left + slack)
            .map(|b| b.left)
            .min();
        let cut_left = (badges.iter().filter(level))
            .filter(|b| b.right < ink.right && ink.left >= b.right - 1)
            .filter(|b| sum - ink.right < b.right - slack)
            .map(|b| b.right)
            .max();

        let mut pieces: Vec<&PixelLine> = lines
            .iter()
            .filter(|l| {
                let shared = l.bbox.bottom.min(ink.bottom) - l.bbox.top.max(ink.top);
                shared * 2 >= l.bbox.height().min(ink.height()).max(1)
                    && l.bbox.left < ink.right
                    && ink.left < l.bbox.right
            })
            .collect();
        pieces.sort_by_key(|l| l.bbox.left);
        let (first, last) = (pieces.first()?, pieces.iter().max_by_key(|l| l.bbox.right)?);
        let missed = (cut_left.is_none() && first.bbox.left > ink.left + slack)
            || (cut_right.is_none() && last.bbox.right < ink.right - slack)
            || pieces
                .windows(2)
                .any(|two| self.any_ink(ink, two[0].bbox.right + slack, two[1].bbox.left - slack));
        let text: Vec<&str> = pieces.iter().map(|l| l.text.as_str()).collect();
        let text = text.join(" ");
        let cut = cut_left.is_some() || cut_right.is_some();
        if missed || !cut && words_read(&text) != self.words(ink, panel.scale) {
            return None;
        }
        Some(PixelLine::new(
            text,
            PixelRect::new(
                cut_left.unwrap_or(ink.left),
                ink.top,
                cut_right.unwrap_or(ink.right),
                ink.bottom,
            ),
        ))
    }
}

/// How many words OCR read; a mark it reads alone (`+ 12%`, `--`) is none.
fn words_read(text: &str) -> usize {
    let is_word = |w: &&str| w.contains(char::is_alphanumeric);
    text.split_whitespace().filter(is_word).count()
}

/// `rect` of `image` with every pixel of `hidden` painted over: in each row
/// of pixels, the middle colour of what is visible of that row.
pub(crate) fn painted(image: &Image, rect: PixelRect, hidden: &[PixelRect]) -> Image {
    let mut out = crate::reader::crop(image, rect);
    let (w, h) = (rect.width(), rect.height());
    for y in 0..h {
        let covered: Vec<(i32, i32)> = hidden
            .iter()
            .filter(|r| rect.top + y >= r.top && rect.top + y < r.bottom)
            .map(|r| ((r.left - rect.left).max(0), (r.right - rect.left).min(w)))
            .filter(|(from, to)| from < to)
            .collect();
        if covered.is_empty() {
            continue;
        }
        let row = (y * w * 4) as usize;
        let mut ground = [0u8; 3];
        for (c, ground) in ground.iter_mut().enumerate() {
            let mut seen: Vec<u8> = (0..w)
                .filter(|x| !covered.iter().any(|(from, to)| x >= from && x < to))
                .map(|x| out.bgra[row + x as usize * 4 + c])
                .collect();
            seen.sort_unstable();
            *ground = seen.get(seen.len() / 2).copied().unwrap_or(0);
        }
        for x in covered.iter().flat_map(|&(from, to)| from..to) {
            let i = row + x as usize * 4;
            out.bgra[i..i + 3].copy_from_slice(&ground);
        }
    }
    out
}

#[cfg(all(test, windows))]
mod tests {
    use qt_capture::WindowsBackend;
    use qt_screen::{BackendError, OverlayState, ScreenBackend, WindowHandle};

    use super::*;
    use crate::{ReadCalls, Reader, RevealRead, TooltipRead};

    fn folder() -> std::path::PathBuf {
        std::env::var_os("CH_TOOLTIP_SHOTS")
            .expect("set CH_TOOLTIP_SHOTS")
            .into()
    }

    /// The game's client in a screenshot: left, top, right, bottom.
    fn client_image(file: &str, client: &[i32]) -> Image {
        let shot = qt_capture::decode_jpeg_file(&folder().join(file))
            .unwrap_or_else(|e| panic!("{file}: {}", e.message));
        let mut bgra = Vec::new();
        for y in client[1]..client[3] {
            let start = (y as usize * shot.width as usize + client[0] as usize) * 4;
            let width = (client[2] - client[0]) as usize * 4;
            bgra.extend_from_slice(&shot.bgra[start..start + width]);
        }
        Image {
            width: (client[2] - client[0]) as u32,
            height: (client[3] - client[1]) as u32,
            bgra,
        }
    }

    /// The read calls over one image, and Windows' OCR.
    struct Calls(Image, WindowsBackend);

    impl ReadCalls for Calls {
        fn capture(&mut self, _: WindowHandle, _: PixelRect) -> Result<Image, BackendError> {
            Ok(self.0.clone())
        }

        fn overlay(&mut self) -> Result<Option<OverlayState>, BackendError> {
            Ok(None)
        }

        fn ocr(&mut self, image: &Image) -> Result<Vec<PixelLine>, BackendError> {
            ScreenBackend::ocr(&mut self.1, image)
        }
    }

    /// The margin [`WORD_GAP`] stands in, on every line of the options and,
    /// for more letters, on every modifier line of the tooltips that OCR read
    /// as the item's copy has it: the gaps between its words are the widest.
    #[test]
    #[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
    fn words_stand_further_apart_than_letters() {
        let letters = |text: &str| -> String {
            // A `(min-max)` range is drawn with Alt held alone.
            let mut deep = 0;
            let outside = text.chars().filter(|c| {
                deep += i32::from(*c == '(') - i32::from(*c == ')');
                deep == 0
            });
            let letters = outside.filter(|c| c.is_alphabetic());
            letters.flat_map(char::to_lowercase).collect()
        };
        // For each client's height, in hundreds (shot 19 is 1439 high): lines,
        // the widest gap between letters, the narrowest between words.
        let mut seen = std::collections::BTreeMap::new();
        let mut take = |plane: &Plane, line: &PixelLine, what: &str| {
            let mut gaps = plane.gaps(line.bbox);
            gaps.sort_unstable_by(|a, b| b.cmp(a));
            let between = words_read(&line.text) - 1;
            assert!(gaps.len() > between, "{what}");
            let at = seen.entry(plane.h / 100).or_insert((0, 0, 99));
            at.0 += 1;
            at.1 = at.1.max(gaps[between]);
            at.2 = at.2.min(gaps[..between].last().copied().unwrap_or(99));
            let scale = f64::from(plane.h) / BASE_HEIGHT;
            assert_eq!(plane.words(line.bbox, scale), between + 1, "{what}");
        };
        let numbers = |words: &[&str]| -> Vec<i32> {
            words.iter().map(|w| w.parse().expect("a number")).collect()
        };
        let (mut options, mut modifiers) = (0, 0);
        for line in include_str!("../tests/reveal_shots.txt").lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            if w.first() != Some(&"shot") || w[2] == "closed" {
                continue;
            }
            let image = client_image(w[1], &numbers(&w[3..7]));
            let area = PixelRect::new(0, 0, image.width as i32, image.height as i32);
            let mut calls = Calls(image.clone(), WindowsBackend::new(None));
            let read = Reader::new().look(&mut calls, WindowHandle(0), area, &[], true, true);
            let Ok(RevealRead::Options(window)) = read else {
                panic!("{}: no options", w[1]);
            };
            let plane = Plane::new(&image, &[]);
            for option in &window.set.options {
                assert!(!option.lines.is_empty(), "{}: an option unread", w[1]);
                for line in &option.lines {
                    take(&plane, line, w[1]);
                    options += 1;
                }
            }
        }
        for line in include_str!("../tests/shots.txt").lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            if w.is_empty() || w[0].starts_with('#') {
                continue;
            }
            let Ok(copy) = std::fs::read_to_string(folder().join(w[0]).with_extension("txt"))
            else {
                continue;
            };
            // The copy's lines with a number, its headers left out.
            let own: Vec<String> = (copy.lines())
                .filter(|l| !l.contains(['{', ':']) && l.contains(|c: char| c.is_ascii_digit()))
                .map(letters)
                .filter(|l| l.len() > 4)
                .collect();
            let image = client_image(w[0], &numbers(&w[2..6]));
            let area = PixelRect::new(0, 0, image.width as i32, image.height as i32);
            let mut calls = Calls(image.clone(), WindowsBackend::new(None));
            let read = Reader::new().read(&mut calls, WindowHandle(0), area);
            let Ok(TooltipRead::Boxes(boxes)) = read else {
                continue;
            };
            let plane = Plane::new(&image, &[]);
            for line in boxes.iter().flat_map(|b| &b.lines) {
                if own.contains(&letters(&line.text)) {
                    take(&plane, line, w[0]);
                    modifiers += 1;
                }
            }
        }
        println!("{options} option lines, {modifiers} modifier lines: {seen:?}");
        assert!(options == 20 && modifiers > 40, "{options}, {modifiers}");
    }

    /// The margin [`SIDE_SHARE`] stands in: for each of the owner's
    /// screenshots the place whose weakest side of three (top, left and
    /// right, over one row's height, as [`Plane::panel`] looks) shows best.
    #[test]
    #[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
    fn nothing_else_comes_near_the_frame() {
        let numbers = |words: &[&str]| -> Vec<i32> {
            words.iter().map(|w| w.parse().expect("a number")).collect()
        };
        // File, client and, with options on offer, where the frame starts.
        type Shot = (&'static str, Vec<i32>, Option<Vec<i32>>);
        let mut shots: Vec<Shot> = Vec::new();
        for line in include_str!("../tests/shots.txt").lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            if w.first().is_some_and(|f| !f.starts_with('#')) {
                shots.push((w[0], numbers(&w[2..6]), None));
            }
        }
        for line in include_str!("../tests/reveal_shots.txt").lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            if w.first() == Some(&"shot") {
                shots.push((w[1], numbers(&w[3..7]), w.get(7..9).map(numbers)));
            }
        }
        assert_eq!(shots.len(), 22);
        for (file, client, frame) in shots {
            let image = client_image(file, &client);
            let plane = Plane::new(&image, &[]);
            let scale = f64::from(plane.h) / BASE_HEIGHT;
            let at = |v: f64| ((v * scale).round() as i32).max(1);
            let (band, inside, row, corner) = (at(BAND), at(INSIDE), at(ROW), at(CORNER));
            let mut best = (0.0, 0, 0);
            for y in 2..plane.h - 2 * band - row - 4 {
                let mut before = vec![0];
                for x in 0..plane.w {
                    let hit = plane.edge(Side::Level, y, x, band) == Some(true);
                    before.push(before[x as usize] + i32::from(hit));
                }
                for left in band + 2..plane.w - inside - band - 2 {
                    let (x0, x1) = (left + corner, left + inside - corner);
                    let hits = before[x1 as usize] - before[x0 as usize];
                    let mut weakest = f64::from(hits) / f64::from(x1 - x0);
                    for pos in [left - band, left + inside] {
                        if weakest > best.0 {
                            let (y0, y1) = (y + band + corner, y + band + row);
                            let side = plane.edge_share(Side::Upright, pos, y0, y1, band, 1);
                            weakest = side.min(weakest);
                        }
                    }
                    if weakest > best.0 {
                        best = (weakest, left - band, y);
                    }
                }
            }
            let (share, left, top) = best;
            println!("{file}: {share:.2} at {left}, {top}");
            match frame {
                Some(frame) => {
                    assert!(share >= SIDE_SHARE + 0.05, "{file}: {share}");
                    let off = (left - frame[0]).abs().max((top - frame[1]).abs());
                    assert!(off <= 1, "{file}: {left}, {top}");
                }
                None => assert!(share <= SIDE_SHARE - 0.05, "{file}: {share}"),
            }
        }
    }
}
