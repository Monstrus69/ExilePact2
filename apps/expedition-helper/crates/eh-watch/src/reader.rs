//! The reader the app uses: the layout, the small check, the rows and their
//! text, put together ([`PanelReader`]).

use qt_screen::{BackendError, Image, PixelLine, PixelRect};

use crate::check;
use crate::layout::{Layout, ROW, TILE, TILE_STEP};
use crate::rows::{Kind, Picture, Shown};
use crate::{Areas, ClientSize, List, ListRead, ListReader, Ocr, Row};

/// Finds the list of a Remnant's Runeshape combinations in the owner's
/// client, by what was measured there. It keeps nothing between calls.
#[derive(Debug, Clone, Copy, Default)]
pub struct PanelReader;

impl ListReader for PanelReader {
    fn areas(&self, client: ClientSize) -> Option<Areas> {
        Layout::of(client).map(|layout| layout.areas())
    }

    fn panel_open(&mut self, client: ClientSize, small: &Image) -> bool {
        let Some(area) = self.areas(client).map(|a| a.small) else {
            return false;
        };
        i64::from(small.width) == i64::from(area.width())
            && i64::from(small.height) == i64::from(area.height())
            && check::is_open(small)
    }

    fn read_list(
        &mut self,
        client: ClientSize,
        list: &Image,
        ocr: &mut Ocr<'_>,
    ) -> Result<ListRead, BackendError> {
        let Some(picture) = Layout::of(client).and_then(|layout| Picture::of(list, layout)) else {
            return Ok(ListRead::NoList);
        };
        let shown = picture.rows();
        // The view is higher than any two rows: a list has a whole one.
        if shown.iter().all(|row| row.whole.is_none()) {
            return Ok(ListRead::NoList);
        }
        let names: Vec<Option<PixelRect>> = shown.iter().map(|row| name(&picture, row)).collect();
        let lines = ocr(&only(&picture, &names))?;
        let thumb = picture.thumb();
        let (above, below) = picture.hidden(&shown, thumb);
        let tiles = picture.tiles(&shown);
        let looks = picture.looks(&shown, &tiles);
        let rows = shown.iter().zip(&names).zip(tiles);
        let rows = rows.map(|((row, name), tiles)| Row {
            rect: row.rect,
            whole: row.whole.is_some(),
            text: name.and_then(|name| text_in(&lines, name, picture.area)),
            tiles,
        });
        Ok(ListRead::List(List {
            panel: picture.layout.panel(),
            list: picture.list(&shown, thumb),
            rows: rows.collect(),
            looks,
            odd: picture.odd(&shown),
            above,
            below,
        }))
    }

    fn same_list(&mut self, client: ClientSize, before: &Image, now: &Image) -> bool {
        compared(client, before, now, |before, now| before.same(now))
    }

    fn same_rows(&mut self, client: ClientSize, before: &Image, now: &Image) -> bool {
        compared(client, before, now, |before, now| before.same_rows(now))
    }
}

/// Two copies, compared by `same` unless every pixel is the same. One that is
/// not of the list's area shows no list.
fn compared(
    client: ClientSize,
    before: &Image,
    now: &Image,
    same: fn(&Picture<'_>, &Picture<'_>) -> bool,
) -> bool {
    if before == now {
        return true;
    }
    let Some(layout) = Layout::of(client) else {
        return false;
    };
    match (Picture::of(before, layout), Picture::of(now, layout)) {
        (Some(before), Some(now)) => same(&before, &now),
        _ => false,
    }
}

/// Where a whole row has its reward's name: right of its runes, or below them.
/// A cut row has no such place: what the OCR makes of a part of a name can come
/// close to the name of another reward.
///
/// Beside the runes it starts 4 px right of the last tile. Not less: a gold frame
/// takes the 3 columns right of its tile (measured), and its dark line could pass
/// for the `1` of a quantity. Not more: a reward as wide as its room starts 3 px
/// from the tile (measured), and at 7 px so much of its first letter was cut off
/// that `Skill` read as `5kill`. The one column of it that 4 px still cost does no
/// harm (measured).
fn name(picture: &Picture<'_>, row: &Shown) -> Option<PixelRect> {
    let layout = &picture.layout;
    let (left, top) = match row.whole? {
        Kind::OneLine => match picture.runes_beside(row.rect.top) {
            0 => (ROW.0, 6),
            runes => (TILE.1 + (runes - 1) * TILE_STEP, 6),
        },
        Kind::TwoLines => (ROW.0, 54),
    };
    let top = row.rect.top + layout.len(top);
    Some(PixelRect::new(
        layout.x(left + 4),
        top,
        layout.x(ROW.1 - 5),
        top + layout.len(40),
    ))
}

/// The picture with nothing left but the names, on paper of one brightness.
/// Read whole, the owner's shots gave stray marks from the panel's edge, and a
/// row cut through its letters moved the other lines' boxes.
fn only(picture: &Picture<'_>, names: &[Option<PixelRect>]) -> Image {
    const PAPER: u8 = 170;
    let area = picture.area;
    let mut bgra = vec![PAPER; picture.image.bgra.len()];
    for name in names.iter().flatten() {
        for y in name.top.max(area.top)..name.bottom.min(area.bottom) {
            let line = (y - area.top) * area.width();
            let at = |x: i32| (line + x - area.left) as usize * 4;
            let bytes = at(name.left)..at(name.right);
            bgra[bytes.clone()].copy_from_slice(&picture.image.bgra[bytes]);
        }
    }
    Image {
        bgra,
        ..*picture.image
    }
}

/// The lines whose middle is in `name`, left to right.
fn text_in(lines: &[PixelLine], name: PixelRect, area: PixelRect) -> Option<String> {
    let inside = |line: &&PixelLine| {
        let middle = |a: i32, b: i32| (a + b).div_euclid(2);
        let x = middle(line.bbox.left, line.bbox.right) + area.left;
        let y = middle(line.bbox.top, line.bbox.bottom) + area.top;
        (name.left..name.right).contains(&x) && (name.top..name.bottom).contains(&y)
    };
    let mut lines: Vec<&PixelLine> = lines.iter().filter(inside).collect();
    lines.sort_by_key(|line| line.bbox.left);
    let words: Vec<&str> = lines
        .iter()
        .flat_map(|l| l.text.split_whitespace())
        .collect();
    (!words.is_empty()).then(|| words.join(" "))
}
