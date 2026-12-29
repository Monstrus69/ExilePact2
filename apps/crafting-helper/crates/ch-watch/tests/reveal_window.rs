//! The look for the reveal window (the Well of Souls), over synthetic
//! images: a noisy scene with the window drawn on it as the owner's
//! screenshots show it, and fake read calls that answer for each crop and
//! count what is asked. No image file is read; `tests/reveal_shots.rs` reads
//! the screenshots themselves.

mod common;

use ch_engine::ch_item::Rarity;
use ch_watch::{
    ReadCalls, Reader, RevealPool, RevealRead, RevealWindow, TooltipRead, UnreadOption,
};
use common::{draw_tooltip, fill, noisy_scene, plain_image};
use qt_screen::{BackendError, Image, OverlayState, PixelLine, PixelRect, WindowHandle};

const GAME: WindowHandle = WindowHandle(0x1234);

/// A drawn window: where its frame starts, how high the client is, and each
/// row's lines of text (each its words' width at 1440, all together).
#[derive(Clone)]
struct Drawn {
    left: i32,
    top: i32,
    height: u32,
    rows: Vec<Vec<i32>>,
    /// The row lit green.
    lit: Option<usize>,
    /// The height of a row, 108 as measured unless a test says otherwise.
    row: f64,
    /// How many words each line has: `option 0 line 0` has four.
    words: i32,
}

const GREY: [u8; 3] = [130, 165, 160];
const GREEN: [u8; 3] = [80, 220, 170];

impl Drawn {
    fn new(left: i32, top: i32, height: u32) -> Drawn {
        Drawn {
            left,
            top,
            height,
            rows: vec![vec![430], vec![386], vec![264, 180]],
            lit: None,
            row: 108.0,
            words: 4,
        }
    }

    fn px(&self, at_1440: f64) -> i32 {
        (at_1440 * f64::from(self.height) / 1440.0).round() as i32
    }

    fn inside(&self) -> PixelRect {
        let (left, top) = (self.left + self.px(7.0), self.top + self.px(7.0));
        PixelRect::new(
            left,
            top,
            left + self.px(685.0),
            top + 2 + self.px(self.row * self.rows.len() as f64),
        )
    }

    fn frame(&self) -> PixelRect {
        let (inside, band) = (self.inside(), self.px(7.0));
        PixelRect::new(
            self.left,
            self.top,
            inside.right + band,
            inside.bottom + band,
        )
    }

    fn row_rect(&self, n: usize) -> PixelRect {
        let inside = self.inside();
        PixelRect::new(
            inside.left,
            inside.top + 1 + self.px(self.row * n as f64),
            inside.right,
            inside.top + 1 + self.px(self.row * (n + 1) as f64),
        )
    }

    /// The box of row `n`'s line `k`: 18 pixels high at 1440, 29 from line to
    /// line, centred both ways. The 29 is the measured 22 at 1080 scaled up:
    /// no option of two lines was seen at 1440.
    fn line(&self, n: usize, k: usize) -> PixelRect {
        let row = self.row_rect(n);
        let width = self.px(f64::from(self.rows[n][k]));
        let left = (row.left + row.right - width) / 2;
        let first = self.row / 2.0 - 9.0 - 14.5 * (self.rows[n].len() - 1) as f64;
        let top = row.top + self.px(first + 29.0 * k as f64);
        PixelRect::new(left, top, left + width, top + self.px(18.0))
    }

    fn draw(&self, image: &mut Image) {
        let (frame, inside, one) = (self.frame(), self.inside(), 1);
        let dark = |r: PixelRect| PixelRect::new(r.left - 2, r.top - 2, r.right + 2, r.bottom + 2);
        fill(image, dark(frame), [6, 7, 7]);
        fill(image, frame, [26, 30, 30]);
        fill(image, inside, [4, 4, 4]);
        for n in 0..self.rows.len() {
            let row = self.row_rect(n);
            let lit = self.lit == Some(n);
            let ground = if lit { [16, 34, 26] } else { [14, 14, 13] };
            fill(image, row, [8, 8, 8]);
            // Darker along the frame's sides too, lit or not.
            let middle = PixelRect::new(
                row.left + 2,
                row.top + self.px(4.0),
                row.right - 2,
                row.bottom - self.px(7.0),
            );
            fill(image, middle, ground);
            if lit {
                // The flecks along a lit row's edges.
                for y in [row.top + self.px(5.0), row.bottom - self.px(8.0)] {
                    let flecks = PixelRect::new(
                        row.left + self.px(190.0),
                        y,
                        row.right - self.px(190.0),
                        y + self.px(4.0).max(one),
                    );
                    fill(image, flecks, [40, 130, 120]);
                }
            }
            for k in 0..self.rows[n].len() {
                let colour = if lit { GREEN } else { GREY };
                self.write(image, self.line(n, k), colour);
            }
        }
    }

    /// The box of word `w` of `line`: words of one width, the gaps between
    /// them as narrow as the narrowest measured (7 at 1440, 5 at 1080).
    fn word(&self, line: PixelRect, w: i32) -> PixelRect {
        let gap = self.px(7.0);
        let start = |w: i32| line.left + w * (line.width() + gap) / self.words;
        PixelRect::new(start(w), line.top, start(w + 1) - gap, line.bottom)
    }

    /// Each word as strokes with the widest gaps measured between letters (5
    /// at 1440, 4 at 1080), the last one ending the word, and a line under
    /// the first word.
    fn write(&self, image: &mut Image, line: PixelRect, colour: [u8; 3]) {
        let gap = self.px(5.0);
        for word in (0..self.words).map(|w| self.word(line, w)) {
            let mut stroke = |x: i32| {
                let at = PixelRect::new(x, line.top, x + 3, line.bottom);
                fill(image, at, colour);
            };
            (word.left..word.right - 3)
                .step_by(3 + gap as usize)
                .for_each(&mut stroke);
            stroke(word.right - 3);
        }
        let y = line.bottom + self.px(3.0);
        let under = PixelRect::new(line.left, y, line.left + self.px(80.0), y + self.px(2.0));
        fill(image, under, colour);
    }

    fn scene(&self, width: u32) -> Image {
        let mut image = noisy_scene(width, self.height, 5);
        self.draw(&mut image);
        image
    }
}

/// The calls, faked: which crop OCR is given is told by its size.
struct Calls {
    image: Image,
    overlay: Option<OverlayState>,
    /// What OCR reads in the title's strip and in the button.
    title: &'static str,
    button: &'static str,
    /// The panel's lines, their boxes in the client's pixels.
    lines: Vec<PixelLine>,
    inside: PixelRect,
    copies: usize,
    /// OCR calls: title, button, panel, anything else.
    asked: [usize; 4],
}

impl Calls {
    fn new(drawn: &Drawn, image: Image) -> Calls {
        let mut lines = Vec::new();
        for (n, row) in drawn.rows.iter().enumerate() {
            for k in 0..row.len() {
                lines.push(PixelLine::new(
                    format!("option {n} line {k}"),
                    drawn.line(n, k),
                ));
            }
        }
        Calls {
            image,
            overlay: None,
            // The plate's ornament read as letters, as on the screenshots.
            title: "48k, THE WELL OF SOULS",
            button: "CONFIRM",
            lines,
            inside: drawn.inside(),
            copies: 0,
            asked: [0; 4],
        }
    }

    fn client(&self) -> PixelRect {
        // The client away from the screen's corner, to tell the two apart.
        PixelRect::new(
            300,
            40,
            300 + self.image.width as i32,
            40 + self.image.height as i32,
        )
    }

    fn look(&mut self, badges: &[PixelRect], text: bool) -> RevealRead {
        self.look_with(&mut Reader::new(), badges, text)
    }

    fn look_with(&mut self, reader: &mut Reader, badges: &[PixelRect], text: bool) -> RevealRead {
        let client = self.client();
        reader
            .look(self, GAME, client, badges, text, true)
            .expect("the fake calls do not fail")
    }

    /// The same, asked for no tooltips.
    fn look_for_window(&mut self, reader: &mut Reader, text: bool) -> RevealRead {
        let client = self.client();
        reader
            .look(self, GAME, client, &[], text, false)
            .expect("the fake calls do not fail")
    }
}

impl ReadCalls for Calls {
    fn capture(&mut self, _: WindowHandle, _: PixelRect) -> Result<Image, BackendError> {
        self.copies += 1;
        Ok(self.image.clone())
    }

    fn overlay(&mut self) -> Result<Option<OverlayState>, BackendError> {
        Ok(self.overlay)
    }

    fn ocr(&mut self, image: &Image) -> Result<Vec<PixelLine>, BackendError> {
        let px = |v: f64| (v * f64::from(self.image.height) / 1440.0).round() as i32;
        let is = |w: i32, h: i32| {
            (image.width as i32 - w).abs() <= 3 && (image.height as i32 - h).abs() <= 3
        };
        let alone = |text: &str| {
            let some = PixelRect::new(8, 8, 20, 20);
            vec![PixelLine::new(text, some)]
        };
        Ok(if is(px(300.0), px(60.0)) {
            self.asked[0] += 1;
            alone(self.title)
        } else if is(px(227.0), px(53.0)) {
            self.asked[1] += 1;
            alone(self.button)
        } else if is(self.inside.width(), self.inside.height()) {
            self.asked[2] += 1;
            let i = self.inside;
            self.lines
                .iter()
                .map(|l| {
                    let b = l.bbox;
                    let moved = PixelRect::new(
                        b.left - i.left,
                        b.top - i.top,
                        b.right - i.left,
                        b.bottom - i.top,
                    );
                    PixelLine::new(l.text.clone(), moved)
                })
                .collect()
        } else {
            self.asked[3] += 1;
            Vec::new()
        })
    }
}

fn found(read: RevealRead) -> RevealWindow {
    match read {
        RevealRead::Options(window) => window,
        other => panic!("no options: {other:?}"),
    }
}

fn gave_up(read: RevealRead) -> &'static str {
    match read {
        RevealRead::NoWindow { gave_up, .. } => gave_up,
        other => panic!("a window: {other:?}"),
    }
}

fn near(a: PixelRect, b: PixelRect, slack: i32) -> bool {
    [
        (a.left, b.left),
        (a.top, b.top),
        (a.right, b.right),
        (a.bottom, b.bottom),
    ]
    .iter()
    .all(|(a, b)| (a - b).abs() <= slack)
}

fn texts(window: &RevealWindow) -> Vec<Vec<&str>> {
    (window.set.options.iter())
        .map(|o| o.lines.iter().map(|l| l.text.as_str()).collect())
        .collect()
}

// ---------------------------------------------------------------------------

/// Wherever the window stands and whatever the client's height, the panel,
/// each option's row and each line's place are found, and the set is
/// complete. The window is drawn with the locator's own assumption, lengths
/// that go with the client's height, so the sizes that are not 16:9 say
/// nothing of how the game draws it there: no screenshot of one was measured.
#[test]
fn the_window_is_found_with_a_row_for_each_option() {
    for (width, height, left, top) in [
        (2560, 1440, 487, 647),
        (1920, 1080, 1100, 485),
        (1280, 720, 30, 330),
        (3440, 1440, 2600, 700),
        (1600, 900, 304, 404),
        (2560, 1600, 540, 719),
    ] {
        for lit in [None, Some(0), Some(2)] {
            let mut drawn = Drawn::new(left, top, height);
            drawn.lit = lit;
            let mut calls = Calls::new(&drawn, drawn.scene(width));
            let what = format!("{width}x{height} at {left},{top}, lit {lit:?}");
            println!("{what}");
            let window = found(calls.look(&[], true));
            assert!(window.set.complete, "{what}");
            assert!(
                near(window.panel, drawn.frame(), 1),
                "{what}: {:?}",
                window.panel
            );
            assert_eq!(
                texts(&window),
                [
                    vec!["option 0 line 0"],
                    vec!["option 1 line 0"],
                    vec!["option 2 line 0", "option 2 line 1"]
                ],
                "{what}"
            );
            for (n, option) in window.set.options.iter().enumerate() {
                assert_eq!(window.rows[n], Some(option.rect), "{what}");
                assert!(near(option.rect, drawn.row_rect(n), 1), "{what}");
                for (k, line) in option.lines.iter().enumerate() {
                    assert!(near(line.bbox, drawn.line(n, k), 1), "{what}");
                }
            }
            // The title and the close button above, the button below.
            let clear = &window.keep_clear;
            assert_eq!(clear.len(), 3);
            assert!(clear[0].bottom < window.panel.top && clear[1].left >= clear[0].right);
            assert!(clear[2].top > window.panel.bottom - calls.image.height as i32 / 100);
        }
    }
}

/// The number of rows comes from the panel, whatever it is.
#[test]
fn the_rows_are_counted_from_the_panel() {
    for count in [1, 2, 4, 5] {
        let mut drawn = Drawn::new(500, 400, 1440);
        drawn.rows = vec![vec![300]; count];
        let window = found(Calls::new(&drawn, drawn.scene(2560)).look(&[], true));
        assert_eq!(window.set.options.len(), count);
        assert!(window.set.complete, "{count} rows");
    }
}

/// One copy serves both looks: without the window the tooltips of the same
/// copy come back, with how far the look got.
#[test]
fn without_the_window_the_same_copy_gives_the_tooltips() {
    let drawn = Drawn::new(487, 647, 1440);
    let mut image = noisy_scene(1280, 720, 7);
    let tip = PixelRect::new(420, 140, 780, 470);
    draw_tooltip(&mut image, tip, &Rarity::Rare, 8, 0);
    let mut calls = Calls::new(&drawn, image);
    let RevealRead::NoWindow { gave_up, tooltips } = calls.look(&[], true) else {
        panic!("a reveal window in a tooltip's scene");
    };
    assert!(gave_up.starts_with("no panel"), "{gave_up}");
    assert!(matches!(tooltips, TooltipRead::Boxes(b) if b.len() == 1));
    assert_eq!(calls.copies, 1);
    // The panel's words were never asked for, the tooltip's were.
    assert_eq!(calls.asked, [0, 0, 0, 1]);

    let mut black = Calls::new(&drawn, plain_image(1280, 720, [0, 0, 0]));
    assert_eq!(black.look(&[], true), RevealRead::Black);
}

/// A look asked for no tooltips says that the window is not there and nothing
/// of a tooltip that is: none is located, counted or read, and it is not "no
/// tooltip". Where the window is, it reads as any look does.
#[test]
fn a_look_without_tooltips_reads_none() {
    let drawn = Drawn::new(487, 647, 1440);
    let mut image = noisy_scene(1280, 720, 7);
    let tip = PixelRect::new(420, 140, 780, 470);
    draw_tooltip(&mut image, tip, &Rarity::Rare, 8, 0);
    let mut calls = Calls::new(&drawn, image);
    for text in [true, false] {
        let mut reader = Reader::new();
        let read = calls.look_for_window(&mut reader, text);
        let RevealRead::NotThere { gave_up } = read else {
            panic!("not asked for: {read:?}");
        };
        assert!(gave_up.starts_with("no panel"), "{gave_up}");
        let counts = reader.take_counts();
        assert_eq!(
            (counts.copies, counts.tooltips, counts.ocr_reads),
            (1, 0, 0)
        );
    }
    assert_eq!(calls.asked, [0; 4]);

    // Control: the same copy has a tooltip, for a look that asks. The next
    // look that does not ask forgets what was read of it.
    let mut reader = Reader::new();
    for asked in [1, 2] {
        let read = calls.look_with(&mut reader, &[], true);
        assert!(matches!(
            read,
            RevealRead::NoWindow {
                tooltips: TooltipRead::Boxes(_),
                ..
            }
        ));
        assert_eq!(calls.asked, [0, 0, 0, asked]);
        assert_eq!(reader.take_counts().tooltips, 1);
        calls.look_for_window(&mut reader, true);
    }

    // A frame like the panel's in another window: its title and its button
    // are read to tell, and nothing else.
    let mut calls = Calls::new(&drawn, drawn.scene(2560));
    (calls.title, calls.button) = ("SOMETHING ELSE", "REVEAL");
    assert_eq!(
        calls.look_for_window(&mut Reader::new(), true),
        RevealRead::NotThere {
            gave_up: "no title or button"
        }
    );
    assert_eq!(calls.asked, [1, 1, 0, 0]);

    // The window itself.
    let mut calls = Calls::new(&drawn, drawn.scene(2560));
    for text in [true, false] {
        let read = calls.look_for_window(&mut Reader::new(), text);
        assert_eq!(read, calls.look(&[], text));
        assert_eq!(matches!(read, RevealRead::Options(_)), text);
    }
    let mut black = Calls::new(&drawn, plain_image(1280, 720, [0, 0, 0]));
    let read = black.look_for_window(&mut Reader::new(), true);
    assert_eq!(read, RevealRead::Black);
}

/// How far a look got is one of four fixed words.
#[test]
fn a_look_says_where_it_gave_up() {
    let drawn = Drawn::new(487, 647, 1440);
    let look = |change: &dyn Fn(&mut Image)| {
        let mut image = drawn.scene(2560);
        change(&mut image);
        gave_up(Calls::new(&drawn, image).look(&[], true))
    };
    let frame = drawn.frame();
    let ground = [90, 90, 90];
    let whole = PixelRect::new(0, 0, 2560, 1440);
    assert_eq!(look(&|i| fill(i, whole, ground)), "no panel top");
    let right = PixelRect::new(frame.right - 12, frame.top + 12, 2560, 1440);
    assert_eq!(look(&|i| fill(i, right, ground)), "no panel sides");
    let below = PixelRect::new(0, frame.bottom - 12, 2560, 1440);
    assert_eq!(look(&|i| fill(i, below, ground)), "no panel bottom");

    // The same panel in a window of another name, or before its reveal.
    let mut calls = Calls::new(&drawn, drawn.scene(2560));
    (calls.title, calls.button) = ("SOMETHING ELSE", "REVEAL");
    assert_eq!(gave_up(calls.look(&[], true)), "no title or button");
    // Its title or its button is enough: the overlay may hide the title.
    calls.button = "CONFIRM";
    assert!(found(calls.look(&[], true)).set.complete);
    (calls.title, calls.button) = ("The Well of Souls", "");
    assert!(found(calls.look(&[], true)).set.complete);
}

/// Without the text only the place is asked: no OCR runs. An unchanged panel
/// is not read again either.
#[test]
fn ocr_runs_only_when_asked_and_on_a_changed_panel() {
    let drawn = Drawn::new(487, 647, 1440);
    let mut calls = Calls::new(&drawn, drawn.scene(2560));
    let mut reader = Reader::new();
    assert_eq!(calls.look_with(&mut reader, &[], false), RevealRead::There);
    assert_eq!(calls.asked, [0; 4]);

    let first = calls.look_with(&mut reader, &[], true);
    assert_eq!(calls.asked, [1, 0, 1, 0]);
    // The scene moves behind the window, a look without the text between.
    let scene = PixelRect::new(0, 0, 400, 1440);
    fill(&mut calls.image, scene, [12, 90, 40]);
    calls.look_with(&mut reader, &[], false);
    assert_eq!(calls.look_with(&mut reader, &[], true), first);
    assert_eq!(calls.asked[2], 1);
    // Another row lit is another picture.
    let mut lit = drawn.clone();
    lit.lit = Some(1);
    lit.draw(&mut calls.image);
    assert_eq!(calls.look_with(&mut reader, &[], true), first);
    assert_eq!(calls.asked[2], 2);

    let counts = reader.take_counts();
    assert_eq!((counts.copies, counts.tooltips), (5, 0));
    assert_eq!(counts.ocr_reads, calls.asked.iter().sum::<usize>() as u64);
}

/// Nothing read of the panel is kept once the window is gone, and nothing of
/// it is ever printed.
#[test]
fn a_look_keeps_and_prints_no_text() {
    let drawn = Drawn::new(487, 647, 1440);
    let mut calls = Calls::new(&drawn, drawn.scene(2560));
    let mut reader = Reader::new();
    let read = calls.look_with(&mut reader, &[], true);
    assert!(!format!("{read:?}{reader:?}").contains("option 0"));
    assert!(format!("{reader:?}").contains("kept panel: true"));
    calls.image = noisy_scene(2560, 1440, 9);
    calls.look_with(&mut reader, &[], true);
    assert!(format!("{reader:?}").contains("kept panel: false"));
}

/// The guide overlay on any part of the panel's inside covers the options,
/// text asked for or not; hidden, or beside the panel, it does not.
#[test]
fn an_overlay_over_the_panel_covers_the_options() {
    let drawn = Drawn::new(487, 647, 1440);
    let (frame, inside) = (drawn.frame(), drawn.inside());
    let look = |on: PixelRect, visible: bool, text: bool| {
        let mut calls = Calls::new(&drawn, drawn.scene(2560));
        if visible {
            fill(&mut calls.image, on, [40, 36, 34]);
        }
        let c = calls.client();
        calls.overlay = Some(OverlayState {
            rect: PixelRect::new(
                on.left + c.left,
                on.top + c.top,
                on.right + c.left,
                on.bottom + c.top,
            ),
            visible,
        });
        let read = calls.look(&[], text);
        (read, calls.asked)
    };
    let corner = PixelRect::new(inside.right - 5, inside.bottom - 5, 1700, 1200);
    let most_of_the_top = PixelRect::new(frame.left + 60, 500, frame.left + 536, 680);
    for on in [corner, most_of_the_top] {
        for text in [true, false] {
            assert_eq!(
                look(on, true, text),
                (RevealRead::Covered, [0; 4]),
                "{on:?}"
            );
        }
        assert!(found(look(on, false, true).0).set.complete);
    }
    let beside = PixelRect::new(frame.right + 4, frame.top, 1700, 900);
    let title = PixelRect::new(frame.left + 60, 180, frame.left + 536, 346);
    for on in [beside, title] {
        assert!(found(look(on, true, true).0).set.complete, "{on:?}");
    }
}

/// A row with no text makes the set incomplete, and is no option; with no
/// text in any there is a window and nothing to read.
#[test]
fn a_row_without_text_is_no_option_and_the_set_not_complete() {
    let mut drawn = Drawn::new(487, 647, 1440);
    drawn.rows[1] = Vec::new();
    let window = found(Calls::new(&drawn, drawn.scene(2560)).look(&[], true));
    assert_eq!(window.set.options.len(), 2);
    assert!(!window.set.complete);
    drawn.rows = vec![Vec::new(); 3];
    let mut calls = Calls::new(&drawn, drawn.scene(2560));
    assert_eq!(calls.look(&[], true), RevealRead::There);
}

/// A panel that is not whole rows of the measured height still gives its
/// options, by the gaps between their lines, but never as a complete set.
#[test]
fn rows_of_another_height_are_not_complete() {
    for row in [81.0, 96.0, 162.0] {
        let mut drawn = Drawn::new(487, 500, 1440);
        drawn.row = row;
        let window = found(Calls::new(&drawn, drawn.scene(2560)).look(&[], true));
        assert!(!window.set.complete, "{row}");
        assert_eq!(window.rows, [None, None, None], "{row}");
        assert_eq!(
            texts(&window)[2],
            ["option 2 line 0", "option 2 line 1"],
            "{row}"
        );
    }
    // Two rows as high as three: the panel's height alone would pass.
    let mut two = Drawn::new(487, 500, 1440);
    two.row = 162.0;
    two.rows.pop();
    let window = found(Calls::new(&two, two.scene(2560)).look(&[], true));
    assert_eq!(window.set.options.len(), 2);
    assert!(!window.set.complete);
}

/// An option any of whose lines OCR did not read whole has no lines at all;
/// one read in pieces has them joined.
#[test]
fn a_line_read_in_part_leaves_its_option_without_text() {
    let drawn = Drawn::new(487, 647, 1440);
    let look = |change: &dyn Fn(&mut Vec<PixelLine>)| {
        let mut calls = Calls::new(&drawn, drawn.scene(2560));
        change(&mut calls.lines);
        let window = found(calls.look(&[], true));
        // Every option was found, whatever was read of it.
        assert!(window.set.complete);
        let lines: Vec<usize> = window.set.options.iter().map(|o| o.lines.len()).collect();
        (lines, window)
    };
    // The two-line option's second line lost, then its first.
    assert_eq!(look(&|l| drop(l.remove(3))).0, [1, 1, 0]);
    assert_eq!(look(&|l| drop(l.remove(2))).0, [1, 1, 0]);
    // The first word lost, then the last.
    assert_eq!(look(&|l| l[0].bbox.left += 40).0, [0, 1, 2]);
    assert_eq!(look(&|l| l[1].bbox.right -= 30).0, [1, 0, 2]);
    // Split where nothing is missing, and where a word is.
    let split = |gap: i32| {
        move |l: &mut Vec<PixelLine>| {
            let mut rest = l[0].clone();
            let middle = (rest.bbox.left + rest.bbox.right) / 2;
            rest.text = "the rest".to_string();
            rest.bbox.left = middle + gap;
            l[0].bbox.right = middle;
            l[0].text = "option 0".to_string();
            l.push(rest);
        }
    };
    let (lines, window) = look(&split(4));
    assert_eq!(lines, [1, 1, 2]);
    assert_eq!(texts(&window)[0], ["option 0 the rest"]);
    assert_eq!(look(&split(60)).0, [0, 1, 2]);
}

/// A word OCR loses inside a line leaves the line's box as wide as it was:
/// the words in the ink tell, so the option has no text. Words run together
/// or taken apart are not told from a lost one, and are not read either.
#[test]
fn a_word_lost_inside_a_line_leaves_its_option_without_text() {
    // Just wide enough for the window: only the height sets the lengths.
    for (width, height, lit) in [(1240, 1440, Some(0)), (1100, 1080, Some(2))] {
        let mut drawn = Drawn::new(487, 647 * height as i32 / 1440, height);
        drawn.lit = lit;
        let scene = drawn.scene(width);
        // The first and the last of the four lines read as `text`, then the
        // two between them: how many lines each option has.
        let look = |lines: [usize; 2], text: &str| -> Vec<usize> {
            let mut calls = Calls::new(&drawn, scene.clone());
            for line in lines {
                calls.lines[line].text = text.to_string();
            }
            let window = found(calls.look(&[], true));
            assert!(window.set.complete);
            (window.set.options.iter().map(|o| o.lines.len())).collect()
        };
        // Four words, whatever stands beside them.
        for text in ["to maximum Fire Resistance", "+ 12% to - Fire Resistance ."] {
            assert_eq!(look([0, 3], text), [1, 1, 2], "{text}");
        }
        for text in [
            // The second lost, the third, the first and the last.
            "to Fire Resistance",
            "to maximum Resistance",
            "maximum Fire Resistance",
            "to maximum Fire",
            // Read as something that is no word.
            "to -- Fire Resistance",
            // Run together, and taken apart.
            "tomaximum Fire Resistance",
            "to maxi mum Fire Resistance",
        ] {
            assert_eq!(look([0, 3], text), [0, 1, 0], "{height}: {text}");
            assert_eq!(look([1, 2], text), [1, 0, 0], "{height}: {text}");
        }
    }
}

/// What such a loss would do: on a wand, `+3 to Level of all Fire Spell
/// Skills` (tier 2) without its `Fire` is another modifier's whole text at
/// its tier 1. With the words of the ink counted it is unread; drawn with as
/// many words as it reads, the same text is that other modifier.
#[test]
fn a_lost_word_never_gives_another_modifiers_tier() {
    let item = common::parse(
        "Item Class: Wands\nRarity: Rare\nGale Song\nBone Wand\n--------\n\
         Item Level: 82\n--------\n{ Unrevealed Desecrated Prefix Modifier }\n",
    );
    let pool = RevealPool::of(&item).expect("a wand that waits for a reveal");
    let look = |words: i32, text: &str| {
        let mut drawn = Drawn::new(487, 647, 1440);
        drawn.words = words;
        drawn.rows = vec![vec![430]];
        let mut calls = Calls::new(&drawn, drawn.scene(2560));
        calls.lines[0].text = text.to_string();
        let window = found(calls.look(&[], true));
        let option = &window.set.options[0];
        let offers: Vec<String> = (pool.read(option).offers().iter())
            .map(|o| format!("{} T{}", o.mod_id, o.tier))
            .collect();
        (offers, pool.why_unread(option))
    };
    let fire = "prefix-to-level-of-all-fire-spell-skills T2".to_string();
    let any = "prefix-to-level-of-all-spell-skills T1".to_string();
    let whole = "+3 to Level of all Fire Spell Skills";
    let short = "+3 to Level of all Spell Skills";
    assert_eq!(look(8, whole), (vec![fire], None));
    assert_eq!(look(7, short), (vec![any], None));
    assert_eq!(look(8, short), (vec![], Some(UnreadOption::NoText)));
    // Another word taken apart as well: as many words as the ink has, but
    // not as many as either modifier's text.
    for split in [
        "+3 to Level of all Sp ell Skills",
        "+3 to Lev el of all Spell Skills",
        "+ 3 to Level of all Spell Ski lls",
    ] {
        let (offers, why) = look(8, split);
        assert!(offers.is_empty(), "{split}: {offers:?}");
        assert_eq!(why, Some(UnreadOption::NotWordForWord), "{split}");
    }
}

/// The app's own badges are ignored, in a row and beside the panel, over the
/// frame too; a line one of them cuts ends at its edge, and one it only
/// stands beside does not.
#[test]
fn a_badge_is_ignored_and_ends_the_line_it_cuts() {
    let drawn = Drawn::new(487, 647, 1440);
    let mut calls = Calls::new(&drawn, drawn.scene(2560));
    let whole = found(calls.look(&[], true));
    let with = |badges: &[PixelRect]| {
        let mut calls = Calls::new(&drawn, drawn.scene(2560));
        for b in badges {
            fill(&mut calls.image, *b, [230, 235, 240]);
        }
        found(calls.look(badges, true))
    };
    let level = |left: i32, right: i32| -> Vec<PixelRect> {
        (0..3)
            .map(|n| {
                let row = drawn.row_rect(n);
                PixelRect::new(left, row.top + 22, right, row.bottom - 22)
            })
            .collect()
    };
    let (frame, inside) = (drawn.frame(), drawn.inside());
    for badges in [
        level(inside.right - 96, inside.right - 4),
        level(inside.left + 4, inside.left + 96),
        level(frame.right + 2, frame.right + 100),
        // Eight pixels from the longest line, and two.
        level(drawn.line(0, 0).right + 8, inside.right - 4),
        level(drawn.line(0, 0).right + 2, inside.right - 4),
        // Over the frame's side as well.
        level(inside.right - 60, frame.right + 40),
    ] {
        assert!(with(&badges) == whole, "{badges:?}");
    }
    // Over the last fifty pixels of the first line; and from the gap before
    // a word that it hides whole. OCR's words are then not counted: the app
    // reads again without the badge.
    let line = drawn.line(0, 0);
    let gap = drawn.word(line, 3).left - 4;
    for left in [line.right - 50, line.right - 49, line.right - 48, gap] {
        let window = with(&[PixelRect::new(
            left,
            line.top - 20,
            inside.right,
            line.bottom + 20,
        )]);
        assert_eq!(window.set.options[0].lines[0].bbox.right, left);
        assert_eq!(window.set.options[1..], whole.set.options[1..]);
    }
    let right = line.left + 50;
    let window = with(&[PixelRect::new(
        inside.left,
        line.top - 20,
        right,
        line.bottom + 20,
    )]);
    assert_eq!(window.set.options[0].lines[0].bbox.left, right);
}

/// Nothing is found in a client too small to hold the window, or in a copy
/// with too few pixels.
#[test]
fn a_small_or_short_copy_finds_no_window() {
    let drawn = Drawn::new(487, 647, 1440);
    for image in [
        noisy_scene(300, 200, 3),
        noisy_scene(40, 1440, 3),
        Image {
            width: 640,
            height: 360,
            bgra: vec![200; 100],
        },
    ] {
        let read = Calls::new(&drawn, image).look(&[], true);
        assert!(
            matches!(read, RevealRead::NoWindow { .. } | RevealRead::Black),
            "{read:?}"
        );
    }
}
