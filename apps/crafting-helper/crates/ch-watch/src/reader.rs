//! The reader: one copy of the game's client, the tooltips found in it, and
//! their lines, over calls it is given. [`Reader::look`] looks in the same
//! copy for the reveal window first (`reveal_window.rs`), and for the
//! tooltips only when it is not there: that window shows the item in a frame
//! of its own. A caller with no item to hold a tooltip against asks for none,
//! and then a look without the window ends with the search for its frame.
//!
//! A tooltip the overlay's window overlaps is reported as covered and never
//! read in part, since a missing line would read as a lost modifier. A crop
//! identical to one the last read OCR'd is not OCR'd again: its lines are
//! reused. Copies, crops and lines stay in memory; the last read's crops and
//! lines are kept for that comparison alone, and dropped by a read that
//! finds no tooltip or was asked for none.
//!
//! The lines OCR reads in a crop are laid out as the tooltip draws them
//! (measured on the owner's screenshots, 2026-10-29): every line of a
//! tooltip is centred, and OCR may split one line where its colour changes
//! (`Requires: Level 54,` then `225` then `Dex, 90 Int`). So pieces on one
//! row with a gap under [`JOIN_GAP`] line heights are joined, left to
//! right, and a line that does not cross the box's middle is not the
//! tooltip's: the key hints drawn over or beside it (`Alt Inspect`), the
//! Alt form's `Prefix` and `Suffix` labels at its left edge, and whatever
//! of the scene lies in the box below a tooltip over a dark scene.
//!
//! Over a dark scene the locator finds no end of the tooltip, and its box
//! runs to the bottom of the copy as a cut one's does. The lines tell the two
//! apart: a cut tooltip has text up to the edge, with no gap wider than a
//! tooltip has between two lines, so one with nothing for more than
//! [`CUT_MARGIN`] below one of its lines is whole ([`shows_its_end`]). What
//! the scene shows further down in such a box is handed over with the
//! tooltip's lines: which are whose is the matcher's to say, which knows the
//! item (`matcher.rs`).

use std::fmt;

use qt_screen::{
    BackendError, Image, OverlayState, PixelLine, PixelRect, ScreenBackend, WindowHandle,
};

use crate::locator::{locate, Located, BASE_HEIGHT};
use crate::reveal_window::{is_button, is_title, painted, Plane, NO_WORDS};
use crate::{RevealRead, TooltipBox, TooltipRead};

/// The system calls a read needs. Every [`ScreenBackend`] (`qt-capture`'s
/// Windows backend among them) gives them; tests fake them.
pub trait ReadCalls {
    /// A copy of `area` (screen pixels) of the window.
    fn capture(&mut self, window: WindowHandle, area: PixelRect) -> Result<Image, BackendError>;
    /// The overlay's own window: where it is and whether it is shown.
    fn overlay(&mut self) -> Result<Option<OverlayState>, BackendError>;
    /// The lines OCR reads in `image`, their boxes in its own pixels.
    fn ocr(&mut self, image: &Image) -> Result<Vec<PixelLine>, BackendError>;
}

impl<B: ScreenBackend + ?Sized> ReadCalls for B {
    fn capture(&mut self, window: WindowHandle, area: PixelRect) -> Result<Image, BackendError> {
        ScreenBackend::capture(self, window, area)
    }

    fn overlay(&mut self) -> Result<Option<OverlayState>, BackendError> {
        ScreenBackend::overlay(self)
    }

    fn ocr(&mut self, image: &Image) -> Result<Vec<PixelLine>, BackendError> {
        ScreenBackend::ocr(self, image)
    }
}

/// What the reader did since its counts were last taken, for the watch's
/// minute line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadCounts {
    /// Copies of the client.
    pub copies: u64,
    /// Tooltips found in them.
    pub tooltips: u64,
    /// OCR calls that returned lines; a failed call is not counted.
    pub ocr_reads: u64,
}

/// Reads the item tooltips in the game's client, keeping the last read's
/// crops and lines to skip an OCR of an unchanged crop.
#[derive(Default)]
pub struct Reader {
    last: Vec<(Image, Vec<PixelLine>)>,
    /// The same of the reveal window's panel, with the app's own badges
    /// painted over.
    last_panel: Option<(Image, Vec<PixelLine>)>,
    counts: ReadCounts,
}

impl fmt::Debug for Reader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reader")
            .field("kept crops", &self.last.len())
            .field("kept panel", &self.last_panel.is_some())
            .field("counts", &self.counts)
            .finish()
    }
}

impl Reader {
    pub fn new() -> Self {
        Reader::default()
    }

    /// The counts since the last call, which resets them.
    pub fn take_counts(&mut self) -> ReadCounts {
        std::mem::take(&mut self.counts)
    }

    /// Copy the client area `client` (screen pixels) of `window`, find the
    /// tooltips in it and read them.
    pub fn read<C: ReadCalls + ?Sized>(
        &mut self,
        calls: &mut C,
        window: WindowHandle,
        client: PixelRect,
    ) -> Result<TooltipRead, BackendError> {
        let image = calls.capture(window, client)?;
        self.counts.copies += 1;
        self.last_panel = None;
        if image.is_black() {
            self.last.clear();
            return Ok(TooltipRead::Black);
        }
        self.tooltips(calls, client, &image)
    }

    /// Copy the client area `client` (screen pixels) of `window` and look
    /// for the reveal window in it. With `text`, OCR reads the window's words
    /// and its options; without it only whether the window is there is asked,
    /// and no OCR runs for it.
    ///
    /// When it is not there, the tooltips of the same copy are read, with
    /// `tooltips`; without it none is looked for, none counted and no OCR runs
    /// for one, and the answer is [`RevealRead::NotThere`].
    ///
    /// `badges` are the app's own, in client pixels, as they stand in the
    /// copy: their pixels are ignored. A line of text that one of them cuts
    /// has its box end at that badge's edge.
    pub fn look<C: ReadCalls + ?Sized>(
        &mut self,
        calls: &mut C,
        window: WindowHandle,
        client: PixelRect,
        badges: &[PixelRect],
        text: bool,
        tooltips: bool,
    ) -> Result<RevealRead, BackendError> {
        let image = calls.capture(window, client)?;
        self.counts.copies += 1;
        if image.is_black() {
            self.last.clear();
            self.last_panel = None;
            return Ok(RevealRead::Black);
        }
        let overlay = calls.overlay()?.filter(|o| o.visible).map(|o| {
            PixelRect::new(
                o.rect.left - client.left,
                o.rect.top - client.top,
                o.rect.right - client.left,
                o.rect.bottom - client.top,
            )
        });
        let hidden: Vec<PixelRect> = badges.iter().copied().chain(overlay).collect();
        let plane = Plane::new(&image, &hidden);
        let gave_up = match plane.panel() {
            Err(gave_up) => gave_up,
            Ok(panel) => {
                if overlay.is_some_and(|o| o.intersects(&panel.inside)) {
                    self.last.clear();
                    return Ok(RevealRead::Covered);
                }
                if !text {
                    self.last.clear();
                    return Ok(RevealRead::There);
                }
                // The overlay may stand over the title.
                if is_title(&self.words(calls, &image, panel.title_strip())?)
                    || is_button(&self.words(calls, &image, panel.button())?)
                {
                    self.last.clear();
                    let crop = painted(&image, panel.inside, badges);
                    let lines = match &self.last_panel {
                        Some((seen, lines)) if *seen == crop => lines.clone(),
                        _ => {
                            let lines = calls.ocr(&crop)?;
                            self.counts.ocr_reads += 1;
                            lines
                        }
                    };
                    let moved: Vec<PixelLine> = lines
                        .iter()
                        .map(|l| moved(l, panel.inside.left, panel.inside.top))
                        .collect();
                    self.last_panel = Some((crop, lines));
                    return Ok(plane
                        .options(&panel, &moved, badges)
                        .map_or(RevealRead::There, RevealRead::Options));
                }
                NO_WORDS
            }
        };
        self.last_panel = None;
        if !tooltips {
            self.last.clear();
            return Ok(RevealRead::NotThere { gave_up });
        }
        Ok(RevealRead::NoWindow {
            gave_up,
            tooltips: self.tooltips(calls, client, &image)?,
        })
    }

    /// The lines OCR reads in the part of `image` at `rect`, none when it
    /// reaches out of the image.
    fn words<C: ReadCalls + ?Sized>(
        &mut self,
        calls: &mut C,
        image: &Image,
        rect: PixelRect,
    ) -> Result<Vec<PixelLine>, BackendError> {
        let inside = rect.left >= 0
            && rect.top >= 0
            && rect.right <= image.width as i32
            && rect.bottom <= image.height as i32;
        if !inside {
            return Ok(Vec::new());
        }
        let lines = calls.ocr(&crop(image, rect))?;
        self.counts.ocr_reads += 1;
        Ok(lines)
    }

    /// Find the tooltips in a copy of the client and read them.
    fn tooltips<C: ReadCalls + ?Sized>(
        &mut self,
        calls: &mut C,
        client: PixelRect,
        image: &Image,
    ) -> Result<TooltipRead, BackendError> {
        let found = locate(image);
        if found.is_empty() {
            self.last.clear();
            return Ok(TooltipRead::NoTooltip);
        }
        self.counts.tooltips += found.len() as u64;

        if let Some(overlay) = calls.overlay()? {
            let on_screen = |r: PixelRect| {
                PixelRect::new(
                    r.left + client.left,
                    r.top + client.top,
                    r.right + client.left,
                    r.bottom + client.top,
                )
            };
            if overlay.visible
                && found
                    .iter()
                    .any(|f| overlay.rect.intersects(&on_screen(f.rect)))
            {
                return Ok(TooltipRead::Covered);
            }
        }

        let mut kept = Vec::with_capacity(found.len());
        let mut boxes = Vec::with_capacity(found.len());
        for f in found {
            let crop = crop(image, f.rect);
            let lines = match self.last.iter().find(|(seen, _)| *seen == crop) {
                Some((_, lines)) => lines.clone(),
                None => {
                    let lines = calls.ocr(&crop)?;
                    self.counts.ocr_reads += 1;
                    lines
                }
            };
            boxes.push(tooltip_box(&f, &lines, image.height as i32));
            kept.push((crop, lines));
        }
        self.last = kept;
        Ok(TooltipRead::Boxes(boxes))
    }
}

/// `line`, read in a crop whose corner is at `left`, `top` of the client.
fn moved(line: &PixelLine, left: i32, top: i32) -> PixelLine {
    let b = line.bbox;
    PixelLine::new(
        line.text.clone(),
        PixelRect::new(b.left + left, b.top + top, b.right + left, b.bottom + top),
    )
}

/// The `rect` part of `image`.
pub(crate) fn crop(image: &Image, rect: PixelRect) -> Image {
    let (w, h) = (rect.width() as u32, rect.height() as u32);
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    let stride = image.width as usize * 4;
    for y in rect.top..rect.bottom {
        let start = y as usize * stride + rect.left as usize * 4;
        bgra.extend_from_slice(&image.bgra[start..start + w as usize * 4]);
    }
    Image {
        width: w,
        height: h,
        bgra,
    }
}

/// Pieces of one row this many line heights apart or closer are one line.
pub const JOIN_GAP: f64 = 1.5;

/// A line is the tooltip's when it reaches within this share of the box's
/// width of the box's middle column.
pub const MIDDLE_SLACK: f64 = 1.0 / 40.0;

/// The crop's lines laid out as the tooltip draws them: the pieces of one
/// row joined left to right, then only the lines that cross the middle of a
/// crop `width` wide, top to bottom.
fn tooltip_lines(lines: &[PixelLine], width: i32) -> Vec<PixelLine> {
    let mut pieces: Vec<&PixelLine> = lines.iter().collect();
    pieces.sort_by_key(|l| (l.bbox.left, l.bbox.top));
    let mut rows: Vec<PixelLine> = Vec::new();
    for piece in pieces {
        let b = piece.bbox;
        let joined = rows.iter_mut().find(|row| {
            let r = row.bbox;
            let height = r.height().min(b.height()).max(1);
            let overlap = r.bottom.min(b.bottom) - r.top.max(b.top);
            let gap = b.left - r.right;
            overlap * 2 >= height && gap >= -height && (gap as f64) <= JOIN_GAP * height as f64
        });
        match joined {
            Some(row) => {
                row.text.push(' ');
                row.text.push_str(&piece.text);
                row.bbox = PixelRect::new(
                    row.bbox.left.min(b.left),
                    row.bbox.top.min(b.top),
                    row.bbox.right.max(b.right),
                    row.bbox.bottom.max(b.bottom),
                );
            }
            None => rows.push(piece.clone()),
        }
    }
    let middle = width as f64 / 2.0;
    let slack = width as f64 * MIDDLE_SLACK;
    rows.retain(|l| l.bbox.left as f64 <= middle + slack && l.bbox.right as f64 >= middle - slack);
    rows.sort_by_key(|l| (l.bbox.top, l.bbox.left));
    rows
}

/// A gap below a line wider than this (pixels at 1440, scaled by the copy's
/// height) is none a tooltip has inside. From the bottom of one line to the
/// top of the next a tooltip of the owner's shots has at most 24 pixels, and
/// 66 where the unread row of an unrevealed modifier lies (measured on OCR's
/// boxes, 2026-12-27; `tests/shots.rs` holds both), so text that goes on
/// below the edge has a line nearer to it than this. OCR would have to lose at
/// least three lines in a row for such a gap.
pub const CUT_MARGIN: f64 = 120.0;

/// Whether the lines below the header show that the tooltip ends inside the
/// copy: one of them, not the last, has a gap wider than [`CUT_MARGIN`] below
/// it, whatever the scene shows after that, or the last one stands further
/// than that above the copy's bottom. Not when there is no line: such a box
/// stays cut, which only asks for another look.
fn shows_its_end(tip: &TooltipBox) -> bool {
    let margin = CUT_MARGIN * f64::from(tip.copy_height) / BASE_HEIGHT;
    (1..tip.lines.len()).any(|n| tip.gap_above(n) > CUT_MARGIN)
        || tip
            .lines
            .iter()
            .map(|l| l.bbox.bottom)
            .max()
            .is_some_and(|last| f64::from(tip.copy_height - last) > margin)
}

/// A located box and its crop's lines: the lines laid out
/// ([`tooltip_lines`]), moved to client pixels and split at the header
/// band's bottom into name lines and the rest. A box that runs to the bottom
/// of the copy, `copy_height` high, is cut unless [`shows_its_end`].
fn tooltip_box(found: &Located, lines: &[PixelLine], copy_height: i32) -> TooltipBox {
    let header = found.header_bottom - found.rect.top;
    let mut name_lines = Vec::new();
    let mut rest = Vec::new();
    for l in &tooltip_lines(lines, found.rect.width()) {
        let moved = moved(l, found.rect.left, found.rect.top);
        if (l.bbox.top + l.bbox.bottom) / 2 < header {
            name_lines.push(moved);
        } else {
            rest.push(moved);
        }
    }
    let mut tip = TooltipBox {
        rect: found.rect,
        name_lines,
        lines: rest,
        rarity: found.rarity.clone(),
        touches_edge: found.touches_edge,
        copy_height,
    };
    tip.touches_edge = tip.touches_edge && !shows_its_end(&tip);
    tip
}
