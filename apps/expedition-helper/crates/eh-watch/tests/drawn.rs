//! The reader over lists drawn for the test, at sizes and scroll positions the
//! owner's screenshots do not have. Greys as bright as the game's and boxes
//! where it has them; no picture of the game. These run everywhere; what the
//! game itself draws is `tests/shots.rs`'s.

use eh_watch::{
    BackendError, ClientSize, Image, List, ListRead, ListReader, OddRow, PanelReader, PixelLine,
    PixelRect, Unseen,
};

const SIZES: [(u32, u32); 6] = [
    (2560, 1440),
    (1920, 1080),
    (3440, 1440),
    (3440, 1417),
    (3840, 2160),
    (1280, 720),
];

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
}

struct Canvas {
    image: Image,
    left: i32,
    scale: f64,
}

impl Canvas {
    /// A box that is not empty covers a pixel at least, as the game's thin
    /// lines do at any size.
    fn fill(&mut self, [left, top, right, bottom]: [i32; 4], grey: u8) {
        let len = |n: i32| (f64::from(n) * self.scale).round() as i32;
        let end = |from: i32, to: i32| match to > from {
            true => len(to).max(len(from) + 1),
            false => len(from),
        };
        for y in len(top)..end(top, bottom) {
            for x in self.left + len(left)..self.left + end(left, right) {
                let at = (y as usize * self.image.width as usize + x as usize) * 4;
                self.image.bgra[at..at + 3].fill(grey);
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
        canvas.fill([66, 190, 780, 930], 104);
        for (k, (top, bottom)) in self.rows().into_iter().enumerate() {
            let mut fill = |[l, t, r, b]: [i32; 4], grey: u8| {
                canvas.fill([l, t.clamp(198, 918), r, b.clamp(198, 918)], grey);
            };
            let lit = self.mouse_on == Some(k);
            if lit {
                fill([66, top - 2, 725, bottom + 2], 185);
            }
            fill([68, top, 723, bottom], if lit { 180 } else { 160 });
            for rune in 0..self.runes[k] {
                let left = 76 + 54 * rune;
                let (right, first, last) = (left + 45, top + 3, top + 48);
                fill([left, first, right, last], 195);
                fill([left + 12, top + 15, left + 32, top + 19], 20);
                fill([left, first, right, first + 1], 50);
                fill([left, last - 1, right, last], 50);
                fill([left, first, left + 1, last], 50);
                fill([right - 1, first, right, last], 50);
            }
            // The reward: strokes of letters, the first ones a quantity.
            let line = if self.runes[k] > 5 { bottom - 52 } else { top };
            for letter in 0..12 {
                let left = 710 - 14 * letter;
                fill([left, line + 14, left + 4, line + 38], 15);
            }
            fill([68, bottom, 723, bottom + 2], if lit { 185 } else { 60 });
        }
        if let Some(Thumb(top, bottom)) = self.thumb {
            canvas.fill([736, 208, 749, 909], 134);
            canvas.fill([739, 210, 746, 907], 104);
            canvas.fill([739, top, 746, bottom], 66);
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
        let mut now = list.copy();
        let area = list.area();
        let left = PanelReader.areas(list.size).unwrap().list.left - list.px(52);
        let (top, _) = list.rows()[4];
        for y in list.px(top + 14)..list.px(top + 38) {
            for x in list.px(717 - 14 * 12)..list.px(721 - 14 * 12) {
                let line = (y - area.top) * area.width();
                let at = (line + left + x - area.left) as usize * 4;
                now.bgra[at..at + 3].fill(15);
            }
        }
        assert!(
            !PanelReader.same_list(list.size, &list.copy(), &now),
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
