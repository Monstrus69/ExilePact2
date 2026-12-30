//! The reader over lists drawn for the test, at sizes and scroll positions the
//! owner's screenshots do not have. Greys as bright as the game's, the marks in
//! its colours, and boxes where it has them; the glyphs are bars of our own. No
//! picture of the game. These run everywhere; what the
//! game itself draws is `tests/shots.rs`'s.

use eh_watch::{
    measured, BackendError, ClientSize, Image, List, ListRead, ListReader, Look, Mark, OddRow,
    PanelReader, PixelLine, PixelRect, TileAt, Unseen,
};

const SIZES: [(u32, u32); 6] = [
    (2560, 1440),
    (1920, 1080),
    (3440, 1440),
    (3440, 1417),
    (3840, 2160),
    (1280, 720),
];

/// Blue, green and red, as in the pixels.
type Colour = [u8; 3];

/// Measured on the shots: a tile's edge, the same with the blue corners, the
/// frame's bright band and its dark line, and the light around the row under
/// the mouse.
const EDGE: Colour = [39, 67, 126];
const BLUE: Colour = [110, 94, 62];
const GOLD: Colour = [115, 205, 224];
const GOLD_LINE: Colour = [57, 96, 136];
const LIGHT: Colour = [135, 185, 195];

/// A glyph: bars across and down on the 37 pixels inside of a tile.
type Glyph = &'static [[i32; 4]];

const BAR: Glyph = &[[8, 8, 28, 12]];
const GLYPHS: [Glyph; 6] = [
    BAR,
    &[[4, 4, 8, 33], [4, 29, 33, 33]],
    &[[17, 3, 21, 34], [6, 20, 32, 24]],
    &[[5, 5, 32, 9], [28, 5, 32, 32], [12, 20, 20, 28]],
    &[[3, 16, 14, 20], [22, 16, 34, 20], [16, 26, 21, 34]],
    &[[8, 22, 12, 34], [24, 3, 28, 15], [8, 22, 28, 26]],
];

/// Of a mark, what is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    /// Its left side, or its right one.
    Left,
    Right,
    /// Both sides, over the upper part of the tile.
    Upper,
}

/// Where the thumb is.
#[derive(Clone, Copy)]
struct Thumb(i32, i32);

/// A list, in pixels of a client 1440 high.
#[derive(Clone)]
struct Drawn {
    size: ClientSize,
    /// Each row's number of runes. More than five make it a high one here, as
    /// in every row seen in the game; that is not known to be the game's rule,
    /// and the tests in `src/rows.rs` set the two apart.
    runes: Vec<i32>,
    /// A row that is this high, whatever its runes say: none of the owner's
    /// screenshots has one.
    odd: Option<(usize, i32)>,
    scrolled: i32,
    thumb: Option<Thumb>,
    mouse_on: Option<usize>,
    /// The slots with the gold frame and the one with the blue corners, in every
    /// row that is long enough.
    gold: Vec<i32>,
    fixed: Option<i32>,
    /// If the marks are not drawn whole, what of them is.
    part: Option<Part>,
    /// Each row's glyphs; a tile without one here has [`BAR`].
    glyphs: Vec<Vec<Glyph>>,
    /// How many letters the reward's name has.
    letters: i32,
    /// How far right of the last tile's edge one more letter starts, in the low
    /// rows: the first one of a name that is as wide as its room.
    first_letter: Option<i32>,
}

struct Canvas {
    image: Image,
    left: i32,
    scale: f64,
}

impl Canvas {
    /// A box that is not empty covers a pixel at least, as the game's thin
    /// lines do at any size.
    fn fill(&mut self, [left, top, right, bottom]: [i32; 4], colour: Colour) {
        let len = |n: i32| (f64::from(n) * self.scale).round() as i32;
        let end = |from: i32, to: i32| match to > from {
            true => len(to).max(len(from) + 1),
            false => len(from),
        };
        for y in len(top)..end(top, bottom) {
            for x in self.left + len(left)..self.left + end(left, right) {
                let at = (y as usize * self.image.width as usize + x as usize) * 4;
                self.image.bgra[at..at + 3].copy_from_slice(&colour);
            }
        }
    }
}

impl Drawn {
    fn new((width, height): (u32, u32), runes: &[i32]) -> Drawn {
        Drawn {
            size: ClientSize { width, height },
            runes: runes.to_vec(),
            odd: None,
            scrolled: 0,
            thumb: None,
            mouse_on: None,
            gold: Vec::new(),
            fixed: None,
            part: None,
            glyphs: Vec::new(),
            letters: 12,
            first_letter: None,
        }
    }

    fn marked(&self, gold: &[i32], fixed: Option<i32>) -> Drawn {
        Drawn {
            gold: gold.to_vec(),
            fixed,
            ..self.clone()
        }
    }

    fn with_mouse_on(&self, row: usize) -> Drawn {
        Drawn {
            mouse_on: Some(row),
            ..self.clone()
        }
    }

    fn scrolled(&self, scrolled: i32) -> Drawn {
        Drawn {
            scrolled,
            ..self.clone()
        }
    }

    fn with_thumb(&self, top: i32, bottom: i32) -> Drawn {
        Drawn {
            thumb: Some(Thumb(top, bottom)),
            ..self.clone()
        }
    }

    /// Each row's top and bottom, whether it shows or not.
    fn rows(&self) -> Vec<(i32, i32)> {
        let mut top = 203 - self.scrolled;
        let row = |(k, runes): (usize, &i32)| {
            let height = match self.odd {
                Some((odd, height)) if odd == k => height,
                _ if *runes > 5 => 97,
                _ => 52,
            };
            let row = (top, top + height);
            top += height + 11;
            row
        };
        self.runes.iter().enumerate().map(row).collect()
    }

    /// The whole client.
    fn paint(&self) -> Image {
        let (width, height) = (self.size.width, self.size.height);
        let picture = f64::from(width).min(2.4 * f64::from(height));
        let mut canvas = Canvas {
            image: Image {
                width,
                height,
                bgra: vec![40; width as usize * height as usize * 4],
            },
            left: ((f64::from(width) - picture) / 2.0).round() as i32,
            scale: f64::from(height) / 1440.0,
        };
        // The parchment, lighter between and below the rows than left of them.
        canvas.fill([66, 190, 780, 930], [104; 3]);
        for (k, (top, bottom)) in self.rows().into_iter().enumerate() {
            let mut fill = |[l, t, r, b]: [i32; 4], colour: Colour| {
                canvas.fill([l, t.clamp(198, 918), r, b.clamp(198, 918)], colour);
            };
            let lit = self.mouse_on == Some(k);
            if lit {
                fill([66, top - 2, 725, bottom + 2], LIGHT);
            }
            fill(
                [68, top, 723, bottom],
                if lit { [180; 3] } else { [160; 3] },
            );
            if lit {
                // It lies on the row's upper edge too, down to the tiles.
                fill([68, top, 723, top + 3], LIGHT);
            }
            for rune in 0..self.runes[k] {
                let left = 76 + 54 * rune;
                let (right, first, last) = (left + 45, top + 3, top + 48);
                let part = |p: Part| self.part.is_none_or(|drawn| drawn == p);
                let (on_left, on_right) = match self.part {
                    Some(Part::Upper) => (true, true),
                    _ => (part(Part::Left), part(Part::Right)),
                };
                let end = match self.part {
                    Some(Part::Upper) => first + 16,
                    _ => last,
                };
                if self.gold.contains(&rune) {
                    // The band with its dark line outside, and three spikes on
                    // top that rise above the row.
                    if on_left {
                        fill([left - 4, first - 4, left, end + 4], GOLD_LINE);
                        fill([left - 3, first - 3, left, end + 3], GOLD);
                    }
                    if on_right {
                        fill([right, first - 4, right + 4, end + 4], GOLD_LINE);
                        fill([right, first - 3, right + 3, end + 3], GOLD);
                    }
                    fill([left, first - 3, right, first], GOLD);
                    if self.part.is_none() {
                        fill([left, last, right, last + 3], GOLD);
                    }
                    for spike in [8, 20, 32] {
                        fill([left + spike, top - 5, left + spike + 5, top], GOLD);
                    }
                }
                fill([left, first, right, last], [195; 3]);
                let glyph = self.glyphs.get(k).and_then(|row| row.get(rune as usize));
                for [l, t, r, b] in *glyph.unwrap_or(&BAR) {
                    let (x, y) = (left + 4, first + 4);
                    fill([x + l, y + t, x + r, y + b], [20; 3]);
                }
                fill([left, first, right, first + 1], EDGE);
                fill([left, last - 1, right, last], EDGE);
                fill([left, first, left + 1, last], EDGE);
                fill([right - 1, first, right, last], EDGE);
                if self.fixed == Some(rune) {
                    if on_left {
                        fill([left, first, left + 2, end], BLUE);
                        for y in [first, last - 7] {
                            fill([left, y, left + 7, y + 2], BLUE);
                            fill([left + 5, y, left + 7, y + 7], BLUE);
                        }
                    }
                    if on_right {
                        fill([right - 2, first, right, end], BLUE);
                        for y in [first, last - 7] {
                            fill([right - 7, y, right, y + 2], BLUE);
                            fill([right - 7, y, right - 5, y + 7], BLUE);
                        }
                    }
                }
            }
            // The reward: strokes of letters, the first ones a quantity.
            let line = if self.runes[k] > 5 { bottom - 52 } else { top };
            for letter in 0..self.letters {
                let left = 710 - 14 * letter;
                fill([left, line + 14, left + 4, line + 38], [15; 3]);
            }
            if let Some(from) = self.first_letter {
                let left = last_edge(self.runes[k]) + from;
                fill([left, line + 14, left + 4, line + 38], [15; 3]);
            }
            fill(
                [68, bottom, 723, bottom + 2],
                if lit { LIGHT } else { [60; 3] },
            );
        }
        if let Some(Thumb(top, bottom)) = self.thumb {
            canvas.fill([736, 208, 749, 909], [134; 3]);
            canvas.fill([739, 210, 746, 907], [104; 3]);
            canvas.fill([739, top, 746, bottom], [66; 3]);
        }
        canvas.image
    }

    fn copy(&self) -> Image {
        cut(&self.paint(), self.area())
    }

    fn area(&self) -> PixelRect {
        PanelReader.areas(self.size).expect("a size it places").list
    }

    fn read(&self) -> List {
        match PanelReader.read_list(self.size, &self.copy(), &mut |i| Ok(strokes(i))) {
            Ok(ListRead::List(list)) => list,
            other => panic!("{:?}: {other:?}", self.size),
        }
    }

    /// Pixels of the client, down or across.
    fn px(&self, n: i32) -> i32 {
        (f64::from(n) * f64::from(self.size.height) / 1440.0).round() as i32
    }
}

/// The right edge of the last of so many tiles, at a height of 1440.
fn last_edge(runes: i32) -> i32 {
    121 + 54 * (runes - 1)
}

fn cut(image: &Image, area: PixelRect) -> Image {
    let mut bgra = Vec::new();
    for y in area.top..area.bottom {
        let start = (y as usize * image.width as usize + area.left as usize) * 4;
        bgra.extend_from_slice(&image.bgra[start..start + area.width() as usize * 4]);
    }
    Image {
        width: area.width() as u32,
        height: area.height() as u32,
        bgra,
    }
}

/// An OCR that reads a reward wherever lines of the image have ink in them,
/// also where that is a rune.
fn strokes(image: &Image) -> Vec<PixelLine> {
    let mut lines: Vec<PixelRect> = Vec::new();
    for y in 0..image.height as i32 {
        let row = &image.bgra[y as usize * image.width as usize * 4..][..image.width as usize * 4];
        let inked = |x: &i32| row[*x as usize * 4] < 90;
        let ink: Vec<i32> = (0..image.width as i32).filter(inked).collect();
        let (Some(left), Some(right)) = (ink.first(), ink.last()) else {
            continue;
        };
        match lines.last_mut() {
            Some(line) if line.bottom == y => {
                line.bottom = y + 1;
                line.left = line.left.min(*left);
                line.right = line.right.max(right + 1);
            }
            _ => lines.push(PixelRect::new(*left, y, right + 1, y + 1)),
        }
    }
    let line = |bbox: PixelRect| PixelLine::new("lx Swift Alloy", bbox);
    lines.into_iter().map(line).collect()
}

#[test]
fn the_rows_are_found_at_every_size() {
    for size in SIZES {
        let drawn = Drawn::new(size, &[8, 6, 5, 3, 1]);
        let left = PanelReader.areas(drawn.size).unwrap().list.left - drawn.px(52);
        let mut read_from = Vec::new();
        let read = PanelReader.read_list(drawn.size, &drawn.copy(), &mut |image| {
            let lines = strokes(image);
            read_from.push(lines.clone());
            Ok(lines)
        });
        let Ok(ListRead::List(list)) = read else {
            panic!("{size:?}: {read:?}");
        };
        assert_eq!(list.rows.len(), 5, "{size:?}: {list:?}");
        for (row, (top, bottom)) in list.rows.iter().zip(drawn.rows()) {
            assert!(row.whole, "{size:?}: {row:?}");
            assert!(
                (row.rect.top - drawn.px(top)).abs() <= 1,
                "{size:?}: {row:?}"
            );
            assert!(
                (row.rect.bottom - drawn.px(bottom)).abs() <= 2,
                "{size:?}: {row:?}"
            );
            assert!((row.rect.left - left - drawn.px(68)).abs() <= 1);
            assert_eq!(row.text.as_deref(), Some("lx Swift Alloy"), "{size:?}");
        }
        assert_eq!(
            (list.above, list.below),
            (Unseen::No, Unseen::No),
            "{size:?}"
        );
        // One call, and the runes were not in what it was given: each line it
        // found starts where a name does.
        assert_eq!(read_from.len(), 1, "{size:?}");
        assert_eq!(read_from[0].len(), 5, "{size:?}");
        let names = left + drawn.px(540) - drawn.area().left;
        assert!(read_from[0].iter().all(|l| l.bbox.left > names), "{size:?}");
    }
}

/// A row's paper as it is drawn, and the reader's around the names.
const PAPERS: [Colour; 2] = [[160; 3], [170; 3]];

/// What the reader hands to the OCR.
fn handed_over(list: &Drawn) -> Image {
    let mut given = None;
    let read = PanelReader.read_list(list.size, &list.copy(), &mut |image| {
        given = Some(image.clone());
        Ok(strokes(image))
    });
    assert!(matches!(read, Ok(ListRead::List(_))), "{read:?}");
    given.expect("an OCR call")
}

/// A pixel of an image, by its place in it.
fn pixel(image: &Image, x: i32, y: i32) -> Colour {
    let at = (y * image.width as i32 + x) as usize * 4;
    [image.bgra[at], image.bgra[at + 1], image.bgra[at + 2]]
}

/// A name too wide for its room comes close to the last tile: after five runes
/// the game's own was seen to start at 340, where the tile ends at 337. From 341
/// on it has to reach the OCR.
#[test]
fn a_name_beside_the_last_tile_keeps_its_first_letter() {
    for size in SIZES {
        for runes in 1..=5 {
            let list = Drawn {
                first_letter: Some(4),
                ..Drawn::new(size, &[runes; 3])
            };
            let (given, copy, area) = (handed_over(&list), list.copy(), list.area());
            let left = area.left - list.px(52);
            let from = last_edge(runes) + 4;
            for (top, _) in list.rows() {
                for y in list.px(top + 14)..list.px(top + 38) {
                    for x in list.px(from)..list.px(from + 4) {
                        let at = (left + x - area.left, y - area.top);
                        let what = format!("{size:?}, {runes} runes, x {x}, y {y}");
                        assert_eq!(pixel(&copy, at.0, at.1), [15; 3], "drawn: {what}");
                        assert_eq!(pixel(&given, at.0, at.1), [15; 3], "{what}");
                    }
                }
            }
            for row in list.read().rows {
                assert_eq!(row.tiles.len(), runes as usize, "{size:?}: {row:?}");
            }
            // And the last tile does not come with it: the letter beside it must not
            // hide it from the reader.
            for y in 0..given.height as i32 {
                for x in 0..given.width as i32 {
                    let seen = pixel(&given, x, y);
                    let paper = PAPERS.contains(&seen) || seen == [15; 3];
                    assert!(paper, "{size:?}, {runes} runes: {seen:?} at {x}, {y}");
                }
            }
        }
    }
}

/// The other side of the same place: a tile's edge in the picture could pass for
/// the `1` of a quantity. Rows without a reward, so that all the OCR may see is
/// paper: the rows' own, 160 here, and the reader's around it.
#[test]
fn no_tile_and_no_mark_is_handed_to_the_ocr() {
    for size in SIZES {
        for runes in 1..=5 {
            let last = runes - 1;
            for (gold, fixed) in [
                (vec![last], None),
                (vec![], Some(last)),
                (vec![last], Some(last)),
                (vec![], None),
            ] {
                let list = Drawn {
                    letters: 0,
                    ..Drawn::new(size, &[runes; 3]).marked(&gold, fixed)
                };
                let what = format!("{size:?}, {runes} runes, gold {gold:?}, blue {fixed:?}");
                let (given, copy) = (handed_over(&list), list.copy());
                let (width, height) = (given.width as i32, given.height as i32);
                let mut first = width;
                for y in 0..height {
                    for x in 0..width {
                        let seen = pixel(&given, x, y);
                        assert!(PAPERS.contains(&seen), "{what}: {seen:?} at {x}, {y}");
                        if seen == PAPERS[0] {
                            first = first.min(x);
                        }
                    }
                }
                // The control: the names' places were handed over, and with a gold
                // frame one column more to the left would have had its line in it.
                assert!(first < width, "{what}");
                let line = (0..height).any(|y| pixel(&copy, first - 1, y) == GOLD_LINE);
                assert_eq!(line, !gold.is_empty(), "{what}");
            }
        }
    }
}

/// High rows alone, and low ones, at every scroll position of one step: at
/// the edges a row is whole while it lacks no more than its border, and half a
/// high row is not a low one.
#[test]
fn a_cut_row_is_never_a_whole_one() {
    for size in [(2560, 1440), (1920, 1080), (1280, 720)] {
        for runes in [6, 9, 5, 2] {
            let list = Drawn::new(size, &[runes; 16]).with_thumb(400, 600);
            let step = if runes > 5 { 108 } else { 63 };
            for scrolled in 0..step {
                let drawn = list.scrolled(scrolled + step);
                let whole: Vec<PixelRect> = drawn
                    .read()
                    .rows
                    .iter()
                    .filter(|r| r.whole)
                    .map(|r| r.rect)
                    .collect();
                for (top, bottom) in drawn.rows() {
                    // In the client's own pixels, as the border's allowance is.
                    let above = drawn.px(198) - drawn.px(top);
                    let missing = above.max(drawn.px(bottom) - drawn.px(918));
                    let there = whole.iter().any(|r| {
                        let middle = (r.top + r.bottom) / 2;
                        (drawn.px(top)..drawn.px(bottom)).contains(&middle)
                    });
                    let what = format!("{size:?}, {runes} runes, scrolled by {scrolled}: {top}");
                    if missing <= 2 {
                        assert!(there, "{what} is whole");
                    } else if missing >= 6 {
                        assert!(!there, "{what} is cut");
                    }
                }
            }
        }
    }
}

#[test]
fn a_cut_row_keeps_its_box_and_gives_no_text() {
    let drawn = Drawn::new((2560, 1440), &[7; 9])
        .with_thumb(300, 700)
        .scrolled(60);
    let list = drawn.read();
    let shown: Vec<(i32, i32, bool, bool)> = (list.rows.iter())
        .map(|r| (r.rect.top, r.rect.bottom, r.whole, r.text.is_some()))
        .collect();
    assert_eq!(shown.len(), 8);
    assert_eq!(shown[0], (198, 240, false, false));
    assert_eq!(shown[1], (251, 348, true, true));
    assert_eq!(shown[6], (791, 888, true, true));
    assert_eq!(shown[7], (899, 918, false, false));
    assert_eq!(list.list, PixelRect::new(68, 198, 751, 918));
}

/// A row of a third height is told with its own and the two known ones, and
/// stays a cut row: no text, and rows beyond it that are whole.
#[test]
fn a_row_of_neither_known_height_is_told_and_stays_cut() {
    for size in SIZES {
        for height in [62, 75, 86, 120] {
            for mouse_on in [None, Some(2)] {
                let drawn = Drawn {
                    odd: Some((2, height)),
                    mouse_on,
                    ..Drawn::new(size, &[3, 7, 4, 8, 2])
                };
                let list = drawn.read();
                let what = format!("{size:?}, {height} high, mouse on {mouse_on:?}: {list:?}");
                let [odd] = list.odd[..] else {
                    panic!("{what}");
                };
                // Its border is 2 wider on each side under the mouse.
                let real = drawn.px(height + if mouse_on.is_some() { 4 } else { 0 });
                assert!((odd.height - real).abs() <= 2, "{what}");
                assert_eq!(odd.known, [drawn.px(52), drawn.px(97)], "{what}");
                let whole: Vec<bool> = list.rows.iter().map(|r| r.whole).collect();
                assert_eq!(whole, [true, true, false, true, true], "{what}");
                assert_eq!(list.rows[2].text, None, "{what}");
                assert_eq!(list.rows[2].rect.height(), odd.height, "{what}");
            }
            // The control: the same list with its row as high as the others.
            assert_eq!(Drawn::new(size, &[3, 7, 4, 8, 2]).read().odd, []);
        }
    }
}

/// At the view's edges any height is that of a row the edge cuts: none is told
/// there, at any scroll position, and a row of a third height is told while it
/// is clear of them.
#[test]
fn a_row_the_edge_cuts_has_no_odd_height() {
    for size in [(2560, 1440), (1920, 1080), (1280, 720)] {
        for runes in [9, 5] {
            let list = Drawn::new(size, &[runes; 16]).with_thumb(400, 600);
            let step = if runes > 5 { 108 } else { 63 };
            let mut cut = 0;
            for scrolled in 0..step {
                let list = list.scrolled(scrolled + step).read();
                let what = format!("{size:?}, {runes} runes, scrolled by {scrolled}: {list:?}");
                assert_eq!(list.odd, [], "{what}");
                cut += list.rows.iter().filter(|r| !r.whole).count();
            }
            assert!(cut > step as usize / 2, "the control: {cut} cut rows");
        }
        let list = Drawn {
            odd: Some((11, 75)),
            ..Drawn::new(size, &[4; 20]).with_thumb(400, 600)
        };
        let (mut told, mut not_told) = (0, 0);
        // Every position at either edge, and some between them.
        let between = (80..680).step_by(40);
        for scrolled in (0..80).chain(between).chain(680..780) {
            let drawn = list.scrolled(scrolled);
            let (top, bottom) = drawn.rows()[11];
            let known = [drawn.px(52), drawn.px(97)];
            let odd = drawn.read().odd;
            let what = format!("{size:?}, scrolled by {scrolled}: {odd:?}");
            if top >= 198 + 6 && bottom <= 918 - 6 {
                let [OddRow { height, known: k }] = odd[..] else {
                    panic!("{what}");
                };
                assert!((height - drawn.px(75)).abs() <= 2 && k == known, "{what}");
                told += 1;
            } else if top < 198 || bottom > 918 {
                assert_eq!(odd, [], "{what}");
                not_told += 1;
            }
        }
        assert!(told > 40 && not_told > 100, "{told} told, {not_told} not");
    }
}

#[test]
fn hidden_rows_are_told_by_the_scrollbar_and_the_outermost_rows() {
    let long = Drawn::new((2560, 1440), &[3; 14]);
    let ends = |d: &Drawn| {
        let list = d.read();
        (list.above, list.below)
    };
    let end = 5 + 14 * 63 - 11 + 5 + 1 - 720;
    use Unseen::{No, Unknown, Yes};
    assert_eq!(ends(&long.with_thumb(213, 650)), (No, Yes));
    assert_eq!(ends(&long.scrolled(70).with_thumb(260, 700)), (Yes, Yes));
    assert_eq!(ends(&long.scrolled(end).with_thumb(470, 904)), (Yes, No));
    // A list that fits has none, and neither end is in doubt.
    let short = Drawn::new((2560, 1440), &[3; 7]);
    assert_eq!(ends(&short), (No, No));
    assert_eq!(short.read().list, PixelRect::new(68, 203, 723, 633));
    // The rows contradict the scrollbar: it is not drawn yet, or it stands at
    // an end that the rows do not show. Neither is a plain no.
    assert_eq!(ends(&long), (No, Unknown));
    assert_eq!(ends(&long.scrolled(30)), (Unknown, Unknown));
    assert_eq!(
        ends(&long.scrolled(30).with_thumb(213, 904)),
        (Unknown, Unknown)
    );
}

/// A copy of `list` with one letter more in the fifth row's reward.
fn with_another_letter(list: &Drawn) -> Image {
    let mut now = list.copy();
    let area = list.area();
    let left = area.left - list.px(52);
    let (top, _) = list.rows()[4];
    for y in list.px(top + 14)..list.px(top + 38) {
        for x in list.px(717 - 14 * 12)..list.px(721 - 14 * 12) {
            let line = (y - area.top) * area.width();
            let at = (line + left + x - area.left) as usize * 4;
            now.bgra[at..at + 3].fill(15);
        }
    }
    now
}

#[test]
fn the_same_list_is_told_from_another() {
    for size in SIZES {
        let list = Drawn::new(size, &[8, 7, 6, 5, 4, 3, 3, 3, 3]).with_thumb(213, 600);
        let same = |a: &Drawn, b: &Drawn| {
            let (a, b) = (a.copy(), b.copy());
            let answer = PanelReader.same_list(list.size, &a, &b);
            assert_eq!(answer, PanelReader.same_list(list.size, &b, &a));
            answer
        };
        assert!(same(&list, &list));
        let mouse_on = |row: usize| Drawn {
            mouse_on: Some(row),
            ..list.clone()
        };
        for row in 0..7 {
            assert!(same(&list, &mouse_on(row)), "{size:?}: row {row}");
        }
        assert!(same(&mouse_on(1), &mouse_on(4)), "{size:?}");
        // A pixel of the client is the least it can be scrolled by.
        let step = (1440 / size.1 as i32).max(1);
        assert!(!same(&list, &list.scrolled(step)), "{size:?}");
        // The scrollbar alone: it came, or its thumb moved.
        let without = Drawn {
            thumb: None,
            ..list.clone()
        };
        assert!(!same(&list, &without), "{size:?}");
        assert!(!same(&list, &list.with_thumb(219, 606)), "{size:?}");
        // Another reward, by one letter of it.
        assert!(
            !PanelReader.same_list(list.size, &list.copy(), &with_another_letter(&list)),
            "{size:?}"
        );
        // One row less.
        let shorter = Drawn {
            runes: list.runes[..4].to_vec(),
            ..list.clone()
        };
        assert!(!same(&list, &shorter), "{size:?}");
    }
}

/// Each whole row's marks: `g` for the gold frame, `b` for the blue corners,
/// `2` for both, `.` for neither and `?` where one of them is unsure.
fn marks(list: &List) -> Vec<String> {
    let tile = |t: &eh_watch::Tile| match (t.gold, t.blue) {
        (Mark::Unsure, _) | (_, Mark::Unsure) => '?',
        (Mark::Yes, Mark::Yes) => '2',
        (Mark::Yes, Mark::No) => 'g',
        (Mark::No, Mark::Yes) => 'b',
        (Mark::No, Mark::No) => '.',
    };
    let whole = list.rows.iter().filter(|r| r.whole);
    whole.map(|r| r.tiles.iter().map(tile).collect()).collect()
}

/// In high rows and in low ones, and in a last row whose frame the view cuts, or
/// a first one that lacks its border; a row that is cut has no tiles.
#[test]
fn a_gold_frame_and_blue_corners_are_told_apart() {
    for size in SIZES {
        let list = Drawn::new(size, &[8, 6, 5, 3, 1]).marked(&[2], Some(1));
        let expected = [".bg.....", ".bg...", ".bg..", ".bg", "."];
        assert_eq!(marks(&list.read()), expected, "{size:?}");
        // The other way round, so that neither answer rests on the slot.
        let list = list.marked(&[1], Some(2));
        let expected = [".gb.....", ".gb...", ".gb..", ".gb", "."];
        assert_eq!(marks(&list.read()), expected, "{size:?}");
    }
    for size in [(2560, 1440), (1920, 1080), (1280, 720)] {
        for runes in [7, 4] {
            let list = Drawn::new(size, &[runes; 16]).marked(&[2], Some(0));
            let list = list.with_thumb(400, 600);
            let step = if runes > 5 { 108 } else { 63 };
            let expected = &"b.g......"[..runes as usize];
            let (mut without_border, mut cut) = (0, 0);
            for scrolled in step..2 * step {
                let list = list.scrolled(scrolled);
                let read = list.read();
                for marks in marks(&read) {
                    assert_eq!(marks, expected, "{size:?}, scrolled by {scrolled}");
                }
                for row in &read.rows {
                    assert_eq!(row.tiles.is_empty(), !row.whole, "{row:?}");
                    let missing = list.px(if runes > 5 { 97 } else { 52 }) - row.rect.height();
                    without_border += usize::from(row.whole && missing > 0);
                    cut += usize::from(!row.whole);
                }
            }
            assert!(without_border >= 4, "{size:?}: {without_border}");
            assert!(cut > 30, "{size:?}: {cut}");
        }
    }
}

#[test]
fn both_marks_on_one_tile_are_both_seen() {
    for size in SIZES {
        let list = Drawn::new(size, &[7, 4, 3]).marked(&[1], Some(1));
        assert_eq!(marks(&list.read()), [".2.....", ".2..", ".2."], "{size:?}");
    }
}

#[test]
fn two_gold_tiles_side_by_side_are_two() {
    for size in SIZES {
        let list = Drawn::new(size, &[7, 5, 3]);
        let first_fixed = list.marked(&[0, 1], Some(0));
        let expected = ["2g.....", "2g...", "2g."];
        assert_eq!(marks(&first_fixed.read()), expected, "{size:?}");
        // Between two frames stands a tile with neither.
        let apart = list.marked(&[0, 2], None);
        assert_eq!(
            marks(&apart.read()),
            ["g.g....", "g.g..", "g.g"],
            "{size:?}"
        );
    }
}

#[test]
fn a_row_without_a_gold_tile_has_none() {
    for size in SIZES {
        // Too short for the gold slot, below one that has it.
        let list = Drawn::new(size, &[5, 3, 3, 2]).marked(&[3], Some(1));
        assert_eq!(
            marks(&list.read()),
            [".b.g.", ".b.", ".b.", ".b"],
            "{size:?}"
        );
        let list = list.marked(&[], None);
        assert_eq!(
            marks(&list.read()),
            [".....", "...", "...", ".."],
            "{size:?}"
        );
    }
}

/// One side of a mark, or a part of both: neither a yes nor a no.
#[test]
fn a_half_drawn_mark_is_unsure() {
    for size in SIZES {
        for part in [Part::Left, Part::Right, Part::Upper] {
            let half = |gold: &[i32], fixed| Drawn {
                part: Some(part),
                ..Drawn::new(size, &[7, 4]).marked(gold, fixed)
            };
            let read = half(&[2], Some(0)).read();
            assert_eq!(marks(&read), ["?.?....", "?.?."], "{size:?}, {part:?}");
            for row in &read.rows {
                let seen = [row.tiles[0], row.tiles[2]].map(|t| (t.gold, t.blue));
                let expected = [(Mark::No, Mark::Unsure), (Mark::Unsure, Mark::No)];
                assert_eq!(seen, expected, "{size:?}, {part:?}");
            }
            // Once it is whole it is another picture, and gets read again.
            let whole = Drawn::new(size, &[7, 4]).marked(&[2], Some(0));
            let (half, whole) = (half(&[2], Some(0)).copy(), whole.copy());
            assert!(!PanelReader.same_list(read_size(size), &half, &whole));
        }
    }
}

fn read_size((width, height): (u32, u32)) -> ClientSize {
    ClientSize { width, height }
}

#[test]
fn the_tiles_of_a_row_are_counted_at_every_size() {
    for size in SIZES {
        for (gold, fixed) in [(vec![], None), (vec![0, 1], Some(0)), (vec![4], Some(3))] {
            let counts = |list: &Drawn| -> Vec<usize> {
                let rows = list.marked(&gold, fixed).read().rows;
                rows.iter().map(|r| r.tiles.len()).collect()
            };
            assert_eq!(
                counts(&Drawn::new(size, &[10, 9, 8, 7, 6])),
                [10, 9, 8, 7, 6]
            );
            // A long name, whose letters stand in the slots after the runes.
            let low = Drawn {
                letters: 25,
                ..Drawn::new(size, &[5, 4, 3, 2, 1])
            };
            assert_eq!(counts(&low), [5, 4, 3, 2, 1], "{size:?}");
            // And in a high row, where it stands below them.
            let high = Drawn {
                letters: 40,
                ..Drawn::new(size, &[6, 7])
            };
            assert_eq!(counts(&high), [6, 7], "{size:?}");
        }
    }
}

/// The groups of tiles that look alike are the ones drawn alike, whatever marks
/// they have and whichever row the mouse is on.
#[test]
fn like_glyphs_share_a_group_and_others_do_not() {
    let rows: [&[usize]; 4] = [&[1, 0, 2, 0, 3, 4, 5], &[2, 0, 5, 1], &[3, 0, 3], &[4, 0]];
    let runes: Vec<i32> = rows.iter().map(|r| r.len() as i32).collect();
    let mut tiles = Vec::new();
    for (row, glyphs) in rows.iter().enumerate() {
        tiles.extend((0..glyphs.len()).map(|tile| TileAt { row, tile }));
    }
    for size in SIZES {
        for (gold, fixed) in [(vec![], None), (vec![2], Some(1)), (vec![0], Some(0))] {
            for mouse_on in [None, Some(1)] {
                let list = Drawn {
                    glyphs: rows
                        .iter()
                        .map(|row| row.iter().map(|k| GLYPHS[*k]).collect())
                        .collect(),
                    mouse_on,
                    ..Drawn::new(size, &runes).marked(&gold, fixed)
                };
                let looks = list.read().looks;
                for a in &tiles {
                    for b in &tiles {
                        let alike = rows[a.row][a.tile] == rows[b.row][b.tile];
                        let expected = if alike { Look::Alike } else { Look::Different };
                        let what = format!("{size:?}, {gold:?}, {fixed:?}: {a:?} and {b:?}");
                        assert_eq!(looks.between(*a, *b), expected, "{what}");
                    }
                }
            }
        }
    }
}

/// A glyph that has a good part of another is neither like it nor another one,
/// and one that is not there is like nothing.
#[test]
fn a_glyph_between_two_is_unsure() {
    const WHOLE: Glyph = &[[4, 4, 9, 33], [16, 4, 21, 33], [28, 4, 33, 33]];
    const PART: Glyph = &[[4, 4, 9, 33], [16, 4, 21, 15], [28, 4, 33, 15]];
    let list = Drawn {
        glyphs: vec![vec![WHOLE, PART, WHOLE, &[]]],
        ..Drawn::new((2560, 1440), &[4])
    };
    let read = list.read();
    let look = |a, b| {
        let at = |tile| TileAt { row: 0, tile };
        read.looks.between(at(a), at(b))
    };
    assert_eq!(look(0, 2), Look::Alike);
    assert_eq!(look(0, 1), Look::Unsure, "{:?}", scores(&list));
    assert_eq!(look(0, 3), Look::Unsure);
}

fn scores(list: &Drawn) -> Vec<Option<f64>> {
    let measured = measured(list.size, &list.copy()).expect("a size it places");
    measured.pairs.iter().map(|pair| pair.2).collect()
}

/// It touches the tiles' upper and lower edges, and is yellow.
#[test]
fn the_light_under_the_mouse_is_no_mark() {
    for size in SIZES {
        for (gold, fixed) in [(vec![], None), (vec![1], Some(1)), (vec![0, 1], Some(0))] {
            let list = Drawn::new(size, &[8, 6, 5, 3, 2]).marked(&gold, fixed);
            let (at_rest, copy) = (marks(&list.read()), list.copy());
            for row in 0..5 {
                let lit = list.with_mouse_on(row);
                let what = format!("{size:?}, {gold:?}, {fixed:?}: row {row}");
                assert_eq!(marks(&lit.read()), at_rest, "{what}");
                assert!(
                    PanelReader.same_list(list.size, &copy, &lit.copy()),
                    "{what}"
                );
            }
        }
    }
}

#[test]
fn a_gold_frame_that_moved_is_another_list() {
    for size in SIZES {
        let list = Drawn::new(size, &[7, 5, 4, 3]).marked(&[1], Some(1));
        let same = |other: &Drawn| {
            let (a, b) = (list.copy(), other.copy());
            let answer = PanelReader.same_list(list.size, &a, &b);
            assert_eq!(answer, PanelReader.same_list(list.size, &b, &a));
            answer
        };
        assert!(same(&list) && same(&list.with_mouse_on(2)), "{size:?}");
        for (gold, fixed) in [
            (vec![2], Some(1)),
            (vec![], Some(1)),
            (vec![1, 2], Some(1)),
            (vec![1], Some(2)),
            // In the first row alone, the others being too short.
            (vec![1, 6], Some(1)),
        ] {
            let other = list.marked(&gold, fixed);
            assert!(!same(&other), "{size:?}: {gold:?}, {fixed:?}");
            assert!(
                !same(&other.with_mouse_on(0)),
                "{size:?}: {gold:?}, {fixed:?}"
            );
        }
    }
}

/// The frame's colour alone tells the mark: in a grey of the same brightness it
/// is none, and no pixel of the rows changed as far as the rows go.
#[test]
fn a_mark_that_reads_otherwise_leaves_the_same_rows() {
    let bright = |[b, g, r]: Colour| {
        let [b, g, r] = [b, g, r].map(u32::from);
        ((114 * b + 587 * g + 299 * r) / 1000) as u8
    };
    for size in SIZES {
        let list = Drawn::new(size, &[8, 7, 6, 5, 4, 3]).marked(&[1], Some(2));
        let list = list.with_thumb(213, 600);
        let copy = list.copy();
        let recoloured = |list: &Drawn| {
            let mut image = list.copy();
            for pixel in image.bgra.chunks_exact_mut(4) {
                if pixel[..3] == GOLD {
                    pixel[..3].fill(bright(GOLD));
                }
            }
            image
        };
        let answers = |now: &Image| {
            let rows = PanelReader.same_rows(list.size, &copy, now);
            assert_eq!(rows, PanelReader.same_rows(list.size, now, &copy));
            (PanelReader.same_list(list.size, &copy, now), rows)
        };
        assert_eq!(answers(&copy), (true, true), "{size:?}");
        let lit = list.with_mouse_on(2);
        assert_eq!(answers(&lit.copy()), (true, true), "{size:?}");
        for now in [recoloured(&list), recoloured(&lit)] {
            assert_eq!(answers(&now), (false, true), "{size:?}");
            let read = PanelReader.read_list(list.size, &now, &mut |_| Ok(vec![]));
            let Ok(ListRead::List(read)) = read else {
                panic!("{size:?}: {read:?}");
            };
            assert!(marks(&read).iter().all(|row| !row.contains('g')));
        }

        // Another place, another reward, another scrollbar: other rows.
        let step = (1440 / size.1 as i32).max(1);
        for now in [
            list.scrolled(step).copy(),
            with_another_letter(&list),
            list.with_thumb(219, 606).copy(),
        ] {
            assert_eq!(answers(&now), (false, false), "{size:?}");
        }
    }
}

#[test]
fn without_rows_there_is_no_list_and_no_ocr() {
    let empty = Drawn::new((1920, 1080), &[]);
    let mut never = |_: &Image| -> Result<Vec<PixelLine>, BackendError> { panic!("OCR") };
    let read = PanelReader.read_list(empty.size, &empty.copy(), &mut never);
    assert_eq!(read, Ok(ListRead::NoList));
    assert!(PanelReader.same_list(empty.size, &empty.copy(), &empty.copy()));

    // Light all over, as sand or snow is: no row has its ends there.
    let mut light = empty.copy();
    light.bgra.fill(180);
    let read = PanelReader.read_list(empty.size, &light, &mut never);
    assert_eq!(read, Ok(ListRead::NoList));
    assert!(!PanelReader.same_list(empty.size, &empty.copy(), &light));
}

/// Behind a black bar of another width than expected the rows would stand
/// beside their places: no row then, rather than one whose label is off.
#[test]
fn rows_out_of_place_are_no_list() {
    let drawn = Drawn::new((3440, 1417), &[8, 5, 3]);
    let (client, area) = (drawn.paint(), drawn.area());
    let found = |dx: i32| {
        let moved = PixelRect::new(area.left + dx, area.top, area.right + dx, area.bottom);
        let read = PanelReader.read_list(drawn.size, &cut(&client, moved), &mut |i| Ok(strokes(i)));
        read != Ok(ListRead::NoList)
    };
    assert!(found(0));
    assert!(!found(-20) && !found(20));
}

#[test]
fn a_copy_of_another_size_is_no_answer() {
    let drawn = Drawn::new((1920, 1080), &[3; 4]);
    let copy = drawn.copy();
    let other = ClientSize {
        width: 2560,
        height: 1440,
    };
    let mut ocr = |i: &Image| Ok(strokes(i));
    assert_eq!(
        PanelReader.read_list(other, &copy, &mut ocr),
        Ok(ListRead::NoList)
    );
    assert!(!PanelReader.panel_open(other, &copy));
    assert!(!PanelReader.same_list(drawn.size, &copy, &cut(&copy, PixelRect::new(0, 0, 9, 9))));
    let unplaced = ClientSize {
        width: 1280,
        height: 1024,
    };
    assert_eq!(PanelReader.areas(unplaced), None);
    assert_eq!(
        PanelReader.read_list(unplaced, &copy, &mut ocr),
        Ok(ListRead::NoList)
    );
}

#[test]
fn what_the_ocr_gives_goes_to_its_row() {
    let drawn = Drawn::new((2560, 1440), &[3, 7]);
    let area = drawn.area();
    let at = |left: i32, top: i32, text: &str| {
        let (left, top) = (left - area.left, top - area.top);
        PixelLine::new(text, PixelRect::new(left, top, left + 60, top + 24))
    };
    // Out of order, in two parts, and with a mark that belongs to no name.
    let mut ocr = |_: &Image| {
        Ok(vec![
            at(640, 280, "Alloy"),
            at(500, 218, " 2x  Runic Alloy "),
            at(560, 279, "lx Swift"),
            at(755, 230, "(4"),
            at(300, 520, "below"),
        ])
    };
    let read = PanelReader.read_list(drawn.size, &drawn.copy(), &mut ocr);
    let Ok(ListRead::List(list)) = read else {
        panic!("{read:?}");
    };
    // The high row's name stands below its runes, 54 px down.
    let texts: Vec<_> = list.rows.iter().map(|r| r.text.as_deref()).collect();
    assert_eq!(texts, [Some("2x Runic Alloy"), None]);

    let error = BackendError::new("RecognizeAsync failed: a test");
    let read = PanelReader.read_list(drawn.size, &drawn.copy(), &mut |_| Err(error.clone()));
    assert_eq!(read, Err(error));
}
