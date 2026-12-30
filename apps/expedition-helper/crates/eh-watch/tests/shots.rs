//! The owner's screenshots of 2026-12-28 to 2026-12-30, read as the app reads the game: cut
//! to the areas the reader asks for, with Windows' own OCR (en-US), and each
//! row's text matched to its reward.
//!
//! The images stay on the owner's machine: these tests read them from the
//! folder `EH_SHOTS` names and are `#[ignore]`d. Run them with
//!
//! ```text
//! EH_SHOTS="$USERPROFILE/expedition-helper-shots" cargo test -p eh-watch -- --include-ignored
//! ```
//!
//! `tests/shots.txt` lists the shots with the measured places and the
//! transcribed rows. Every test fails when a listed shot is missing from the
//! folder or a PNG there is not listed. Two later pictures are in the folder's
//! `later`, and their tests hold their rows. The messages name files, places and
//! rewards of the app's own data, never what the OCR read.

#![cfg(windows)]

mod common;

use std::collections::BTreeSet;
use std::path::PathBuf;

use common::{shots, RowAt, Shot, State};
use eh_core::memory::Entry;
use eh_core::runes::{self, RowSeen, Seen, Tile};
use eh_core::{
    read_or_why, read_row, End, Memory, PassedOn, Rewards, Runes, Stretch, Unnamed, WhyUnnamed,
    WhyUnread,
};
use eh_watch::{
    measured, ClientSize, Image, List, ListRead, ListReader, Look, Mark, PanelReader, PixelRect,
    TileAt, Unseen,
};
use qt_capture::WindowsBackend;
use qt_screen::ScreenBackend;

/// How far a box may be off the measured one, in pixels.
const OFF: i32 = 2;

// ---------------------------------------------------------------------------
// The folder.

/// The folder, once it holds the listed shots and no other PNG.
fn folder() -> PathBuf {
    let dir = PathBuf::from(
        std::env::var_os("EH_SHOTS")
            .expect("set EH_SHOTS to the folder of the owner's screenshots"),
    );
    let files = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("EH_SHOTS: {e}"));
    let there: BTreeSet<String> = files
        .map(|f| f.expect("a file of the folder").file_name())
        .map(|f| f.to_string_lossy().into_owned())
        .filter(|f| f.to_ascii_lowercase().ends_with(".png"))
        .collect();
    let listed: BTreeSet<String> = shots().into_iter().map(|s| s.file).collect();
    assert_eq!(there, listed, "the folder's PNGs and tests/shots.txt");
    dir
}

/// The listed shots with their images.
fn images(wanted: impl Fn(&Shot) -> bool) -> Vec<(Shot, Image)> {
    let dir = folder();
    let shots = shots().into_iter().filter(wanted);
    shots
        .map(|shot| {
            let image = qt_capture::decode_jpeg_file(&dir.join(&shot.file))
                .unwrap_or_else(|e| panic!("{}: {}", shot.file, e.message));
            let size = ClientSize {
                width: image.width,
                height: image.height,
            };
            assert_eq!(size, shot.size, "{}", shot.file);
            (shot, image)
        })
        .collect()
}

fn open_shots() -> Vec<(Shot, Image)> {
    let shots = images(|s| s.state == State::Open);
    assert_eq!(shots.len(), 14);
    shots
}

fn one(file: &str) -> (Shot, Image) {
    images(|s| s.file == file).remove(0)
}

// ---------------------------------------------------------------------------
// The looks.

/// What the app copies of a client.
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

fn size_of(image: &Image) -> ClientSize {
    ClientSize {
        width: image.width,
        height: image.height,
    }
}

fn list_copy(image: &Image) -> Image {
    let areas = PanelReader.areas(size_of(image)).expect("a size it places");
    cut(image, areas.list)
}

fn is_open(image: &Image) -> bool {
    let size = size_of(image);
    let areas = PanelReader.areas(size).expect("a size it places");
    PanelReader.panel_open(size, &cut(image, areas.small))
}

fn read(image: &Image, ocr: &mut WindowsBackend) -> ListRead {
    let mut calls = 0;
    let read = PanelReader.read_list(size_of(image), &list_copy(image), &mut |copy| {
        calls += 1;
        ScreenBackend::ocr(ocr, copy)
    });
    assert!(calls <= 1, "one OCR call a read, not {calls}");
    read.unwrap_or_else(|e| panic!("{}", e.message))
}

fn list(shot: &Shot, image: &Image, ocr: &mut WindowsBackend) -> List {
    match read(image, ocr) {
        ListRead::List(list) => list,
        ListRead::NoList => panic!("{}: no list found", shot.file),
    }
}

/// A row's text as the app's own words for what it gives.
fn words(text: Option<&str>) -> String {
    let row = text.and_then(|t| read_row(Rewards::shipped(), t));
    row.map_or("unread".to_string(), |r| r.words())
}

/// Whether a row's text reads to its transcription.
fn reads_as(text: Option<&str>, at: &RowAt) -> bool {
    words(text) == at.text.as_deref().expect("a whole row's name")
}

fn near(a: PixelRect, b: PixelRect, off: i32) -> bool {
    [
        (a.left, b.left),
        (a.top, b.top),
        (a.right, b.right),
        (a.bottom, b.bottom),
    ]
    .iter()
    .all(|(a, b)| (a - b).abs() <= off)
}

/// The positive control of every test that wants no list: the same reader and
/// the same OCR read the rows of a shot that has one.
fn control(ocr: &mut WindowsBackend) {
    let (shot, image) = one("few-rows.png");
    assert!(is_open(&image), "the control: the small check");
    let list = list(&shot, &image, ocr);
    let read: Vec<String> = list.rows.iter().map(|r| words(r.text.as_deref())).collect();
    assert_eq!(read, transcribed(&shot.rows), "the control: its rows");
}

fn transcribed(rows: &[RowAt]) -> Vec<String> {
    let text = |r: &RowAt| r.text.clone().unwrap_or_default();
    rows.iter().map(text).collect()
}

// ---------------------------------------------------------------------------
// The tests.

/// The operator's transcriptions beside the shots say the same as the list
/// file; only of the eighth row do they judge its missing border otherwise.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn the_list_file_says_what_the_operator_transcribed() {
    let dir = folder();
    for shot in shots() {
        let file = shot.file.replace(".png", ".txt");
        let text = std::fs::read_to_string(dir.join(&file));
        let text = text.unwrap_or_else(|e| panic!("{file}: {e}"));
        // The first line is the layout's name.
        let lines = text.lines().skip(1).map(str::trim);
        let theirs: Vec<(String, bool)> = lines
            .filter(|l| !l.is_empty())
            .map(|l| match l.strip_suffix(" cut") {
                Some(name) => (name.to_string(), false),
                None => (l.to_string(), true),
            })
            .collect();
        assert_eq!(theirs.len(), shot.rows.len(), "{file}");
        for (k, ((text, whole), row)) in theirs.iter().zip(&shot.rows).enumerate() {
            if let Some(ours) = &row.text {
                assert_eq!(ours, text, "{file}: row {}", k + 1);
            }
            let border_only = row.whole && !whole && k == 7;
            assert!(row.whole == *whole || border_only, "{file}: row {}", k + 1);
        }
    }
}

/// The positive control: OCR of the whole panel, with no reader of ours, reads
/// the name of every whole row inside the row's measured box. If it does not,
/// finding the rows cannot help.
///
/// It is given the panel alone and not the client, because the app's own labels
/// stand beside it in the later shots: the OCR takes such a label and the row's
/// name for one line, and that line reads as no name.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn ocr_reads_the_rows_control() {
    let mut ocr = WindowsBackend::new(None);
    let mut read = 0;
    for (shot, image) in open_shots() {
        let panel = shot.panel.unwrap();
        let lines = ScreenBackend::ocr(&mut ocr, &cut(&image, panel))
            .unwrap_or_else(|e| panic!("{}: {}", shot.file, e.message));
        for row in shot.rows.iter().filter(|r| r.whole) {
            let inside = |b: PixelRect| {
                let x = (b.left + b.right) / 2 + panel.left;
                let y = (b.top + b.bottom) / 2 + panel.top;
                (row.rect.left..row.rect.right).contains(&x)
                    && (row.rect.top..row.rect.bottom).contains(&y)
            };
            let found = lines
                .iter()
                .filter(|l| inside(l.bbox))
                .any(|l| reads_as(Some(&l.text), row));
            assert!(found, "{}: {:?}", shot.file, row);
            read += 1;
        }
    }
    println!("{read} whole rows read");
    assert_eq!(read, 59 + 49);
}

#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn the_small_check_tells_open_from_closed_in_every_shot() {
    let mut open = 0;
    for (shot, image) in images(|_| true) {
        assert_eq!(is_open(&image), shot.state == State::Open, "{}", shot.file);
        open += usize::from(shot.state == State::Open);
    }
    assert_eq!(open, 14);
}

/// The check knows its place: a panel that is not where the layout puts it
/// reads as closed. So a black bar other than expected hides the labels and
/// never moves them.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn a_panel_out_of_place_reads_as_closed() {
    for (shot, image) in open_shots() {
        let small = PanelReader.areas(shot.size).unwrap().small;
        let open_at = |dx: i32| {
            let moved = PixelRect::new(small.left + dx, small.top, small.right + dx, small.bottom);
            PanelReader.panel_open(shot.size, &cut(&image, moved))
        };
        assert!(open_at(0), "{}", shot.file);
        for dx in (-40..=-8).chain(8..=40) {
            assert!(!open_at(dx), "{}: {dx} px off", shot.file);
        }
    }
}

#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn the_list_is_found_in_every_open_shot() {
    let mut ocr = WindowsBackend::new(None);
    for (shot, image) in open_shots() {
        let file = &shot.file;
        let list = list(&shot, &image, &mut ocr);
        assert!(
            near(list.panel, shot.panel.unwrap(), OFF),
            "{file}: {list:?}"
        );
        assert!(near(list.list, shot.list.unwrap(), OFF), "{file}: {list:?}");
        assert_eq!(list.rows.len(), shot.rows.len(), "{file}: {list:?}");
        for (row, at) in list.rows.iter().zip(&shot.rows) {
            assert!(near(row.rect, at.rect, OFF), "{file}: {row:?} for {at:?}");
        }
        // Told outright in every shot: the scrollbar or its absence, and where
        // the outermost row stands.
        let hidden = |yes: bool| if yes { Unseen::Yes } else { Unseen::No };
        let expected = (hidden(shot.hidden.0), hidden(shot.hidden.1));
        assert_eq!((list.above, list.below), expected, "{file}");
    }
}

/// With the Tome, the small check is what says that it is no list for this
/// app: its rows are the same, and the reader would read them.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn no_list_in_the_other_shots() {
    let mut ocr = WindowsBackend::new(None);
    control(&mut ocr);
    let others = images(|s| s.state != State::Open);
    assert_eq!(others.len(), 7);
    for (shot, image) in others {
        assert!(!is_open(&image), "{}: the small check", shot.file);
        match shot.state {
            State::Tome => {
                let list = list(&shot, &image, &mut ocr);
                assert_eq!(list.rows.len(), shot.rows.len(), "{}", shot.file);
            }
            _ => assert_eq!(read(&image, &mut ocr), ListRead::NoList, "{}", shot.file),
        }
    }
}

#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn every_whole_row_reads_to_its_transcription() {
    let mut ocr = WindowsBackend::new(None);
    let mut rows = 0;
    for (shot, image) in images(|s| s.state != State::Other) {
        let list = list(&shot, &image, &mut ocr);
        for (row, at) in list.rows.iter().zip(&shot.rows).filter(|(_, at)| at.whole) {
            assert!(row.whole, "{}: {at:?}", shot.file);
            let text = row.text.as_deref();
            assert!(
                reads_as(text, at),
                "{}: {} for {at:?}",
                shot.file,
                words(text)
            );
            rows += 1;
        }
    }
    // Fourteen lists and the Tome, whose names have the longest of them.
    assert_eq!(rows, 59 + 49 + 6);
}

/// A row whose runes or text are cut is told by its box. Its text is not read,
/// also where the whole name shows.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn a_cut_row_is_not_a_whole_row() {
    let mut ocr = WindowsBackend::new(None);
    let mut cut = 0;
    for (shot, image) in images(|s| s.state != State::Other) {
        let list = list(&shot, &image, &mut ocr);
        for (row, at) in list.rows.iter().zip(&shot.rows) {
            assert_eq!(row.whole, at.whole, "{}: {at:?}", shot.file);
            if !at.whole {
                assert_eq!(row.text, None, "{}: {at:?}", shot.file);
                cut += 1;
            }
        }
    }
    assert_eq!(cut, 9);
}

/// Two shots of one list, taken seconds apart: the second has the mouse on a
/// row, its border lit and its tooltip open.
const HOVERED: [(&str, &str); 2] = [
    ("many-rows-bottom.png", "hovered.png"),
    ("gems-top.png", "gems-hovered.png"),
];

#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn a_row_under_the_mouse_is_not_another_list() {
    let size = one("hovered.png").0.size;
    for (rest, hovered) in HOVERED {
        let [rest, hovered] = [rest, hovered].map(|file| list_copy(&one(file).1));
        assert_ne!(rest, hovered);
        assert!(PanelReader.same_list(size, &rest, &hovered));
        assert!(PanelReader.same_list(size, &hovered, &rest));
    }

    // Every other pair of one size is of two lists, or of one scrolled.
    let copies: Vec<(Shot, Image)> = open_shots()
        .into_iter()
        .filter(|(shot, _)| shot.size == size && HOVERED.iter().all(|h| h.1 != shot.file))
        .map(|(shot, image)| (shot, list_copy(&image)))
        .collect();
    assert_eq!(copies.len(), 10);
    for (a, before) in &copies {
        for (b, now) in &copies {
            let same = PanelReader.same_list(size, before, now);
            assert_eq!(same, a.file == b.file, "{} and {}", a.file, b.file);
        }
    }
}

/// The long list at every scroll position, put together from the three shots of
/// it: a row is whole when it lacks no more than its border, and a row cut in
/// its middle is never taken for a low one.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn at_every_scroll_position_only_whole_rows_are_whole() {
    const VIEW: (i32, i32) = (198, 918);
    // How far each shot is scrolled: the same row stands 179 px higher in the
    // second than in the first, and 208 px higher again in the third.
    let shots = [
        ("many-rows-top.png", 0),
        ("many-rows-middle.png", 179),
        ("many-rows-bottom.png", 387),
    ]
    .map(|(file, scrolled)| (one(file), scrolled));
    // Each row whole in one of them, from the list's start.
    let mut rows: Vec<(i32, i32)> = Vec::new();
    for ((shot, _), scrolled) in &shots {
        for row in shot.rows.iter().filter(|r| r.whole) {
            let (top, bottom) = (row.rect.top + scrolled, row.rect.bottom + scrolled);
            // The eighth of the first shot lacks its border; it is in the others.
            if row.rect.bottom < VIEW.1 && !rows.iter().any(|r| (r.0 - top).abs() <= 2) {
                rows.push((top, bottom));
            }
        }
    }
    rows.sort_unstable();
    assert_eq!(rows.len(), 14);

    let size = shots[0].0 .0.size;
    let line = |y: i32| -> &[u8] {
        // From a shot in which it is well inside the view.
        let ((_, image), scrolled) = shots
            .iter()
            .min_by_key(|(_, scrolled)| (y - scrolled - (VIEW.0 + VIEW.1) / 2).abs())
            .unwrap();
        let at = (y - scrolled) as usize * image.width as usize * 4;
        &image.bgra[at..at + image.width as usize * 4]
    };
    let mut cut_rows = 0;
    for scrolled in 0..=387 {
        let mut image = shots[0].0 .1.clone();
        for y in VIEW.0..VIEW.1 {
            let at = y as usize * image.width as usize * 4;
            let line = line(y + scrolled);
            image.bgra[at..at + line.len()].copy_from_slice(line);
        }
        let read = PanelReader.read_list(size, &list_copy(&image), &mut |_| Ok(Vec::new()));
        let Ok(ListRead::List(list)) = read else {
            panic!("scrolled by {scrolled}: {read:?}");
        };
        let mut expected = Vec::new();
        for (top, bottom) in &rows {
            let (top, bottom) = (top - scrolled, bottom - scrolled);
            let shows = (top.max(VIEW.0), bottom.min(VIEW.1));
            let missing = (bottom - top) - (shows.1 - shows.0);
            // A line or two of a row may be all shadow.
            if shows.1 - shows.0 > 2 {
                expected.push((shows, missing));
            }
        }
        let found: Vec<_> = list.rows.iter().filter(|r| r.rect.height() > 2).collect();
        assert_eq!(
            found.len(),
            expected.len(),
            "scrolled by {scrolled}: {list:?}"
        );
        for (row, ((top, bottom), missing)) in found.iter().zip(&expected) {
            assert!(
                (row.rect.top - top).abs() <= OFF && (row.rect.bottom - bottom).abs() <= OFF,
                "scrolled by {scrolled}: {row:?} for {top} to {bottom}"
            );
            // Four lines are its border; one either way is the measuring.
            if !(4..=5).contains(missing) {
                assert_eq!(row.whole, *missing < 4, "scrolled by {scrolled}: {row:?}");
            }
            cut_rows += usize::from(!row.whole);
        }
    }
    assert!(cut_rows > 300, "{cut_rows}");
}

/// In every shot, and in the long list at every scroll position between two of
/// them, a row that counts as cut is one the view's edge cuts: none is told as
/// a row of another height.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn no_row_of_the_shots_has_another_height() {
    let read = |what: &str, image: &Image| {
        let no_text = &mut |_: &Image| Ok(Vec::new());
        let read = PanelReader.read_list(size_of(image), &list_copy(image), no_text);
        let Ok(ListRead::List(list)) = read else {
            panic!("{what}: {read:?}");
        };
        assert_eq!(list.odd, [], "{what}: {list:?}");
        list.rows.iter().filter(|r| !r.whole).count()
    };
    let mut cut = 0;
    for (shot, image) in images(|s| s.state != State::Other) {
        cut += read(&shot.file, &image);
        for height in [720u32, 900, 1200, 2160] {
            let width = (f64::from(image.width * height) / f64::from(image.height)).round();
            let image = qt_capture::pixels::resize(&image, width as u32, height);
            read(&format!("{} at {height}", shot.file), &image);
        }
    }
    assert_eq!(cut, 9, "the control: the shots' cut rows");

    // The second shot is the first, scrolled by 179.
    let [top, middle] = ["many-rows-top.png", "many-rows-middle.png"].map(|file| one(file).1);
    let bytes = top.width as usize * 4;
    let mut cut = 0;
    for scrolled in 0..=179 {
        let mut image = top.clone();
        for y in 198..918 {
            // From the shot that has it further from the view's edges.
            let (from, y_there) = match y + scrolled < 558 + 90 {
                true => (&top, y + scrolled),
                false => (&middle, y + scrolled - 179),
            };
            let line = &from.bgra[y_there * bytes..][..bytes];
            image.bgra[y * bytes..][..bytes].copy_from_slice(line);
        }
        cut += read(&format!("scrolled by {scrolled}"), &image);
    }
    assert!(cut > 150, "the control: {cut} cut rows");
}

/// The three scroll positions of the long list, read and remembered as the app
/// does it: fourteen rows in order, both ends seen, and the seven of the short
/// list among them.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn the_long_list_is_put_together_from_its_scroll_positions() {
    let mut ocr = WindowsBackend::new(None);
    let mut memory = Memory::default();
    let end = |unseen: Unseen| match unseen {
        Unseen::No => End::Reached,
        Unseen::Yes => End::MoreRows,
        Unseen::Unknown => End::Unknown,
    };
    let mut firsts = Vec::new();
    for file in [
        "many-rows-top.png",
        "many-rows-middle.png",
        "many-rows-bottom.png",
    ] {
        assert_ne!(memory.rest(), End::Reached, "before {file}");
        let (shot, image) = one(file);
        let list = list(&shot, &image, &mut ocr);
        let whole = list.rows.iter().filter(|r| r.whole);
        let read = |r: &eh_watch::Row| Entry {
            read: read_row(Rewards::shipped(), r.text.as_deref().unwrap_or_default()),
            runes: None,
        };
        let read = Stretch {
            rows: whole.map(read).collect(),
            above: end(list.above),
            below: end(list.below),
        };
        // The rewards alone: no row has a rune, and none is refused one.
        firsts.push(memory.see(read, &Unnamed::default()));
    }
    assert_eq!(firsts, [0, 2, 4]);
    assert_eq!(memory.rest(), End::Reached);
    let words: Vec<String> = memory
        .rows()
        .iter()
        .map(|r| r.read.unwrap().words())
        .collect();
    assert_eq!(words.len(), 14);
    assert_eq!(words[..8], transcribed(&one("many-rows-top.png").0.rows));
    assert_eq!(words[7..], transcribed(&one("few-rows.png").0.rows));
}

/// Heights the game was not seen at. The shots are resampled, which is not how
/// the game draws its text at those sizes: this shows that the layout's lengths
/// hold, and no more. Below 1080 the OCR loses a `1x` now and then, and the app
/// says that such a row did not read; so only the boxes are asked for there.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn resampled_shots_are_read_at_other_heights() {
    let mut ocr = WindowsBackend::new(None);
    let shots = images(|s| s.state != State::Other && s.size.height == 1440);
    assert_eq!(shots.len(), 13);
    for height in [720u32, 900, 1200, 2160] {
        let scale = f64::from(height) / 1440.0;
        let px = |n: i32| (f64::from(n) * scale).round() as i32;
        for (shot, image) in &shots {
            let what = format!("{} at {height}", shot.file);
            let width = (f64::from(image.width) * scale).round() as u32;
            let image = qt_capture::pixels::resize(image, width, height);
            assert_eq!(is_open(&image), shot.state == State::Open, "{what}");
            let list = list(shot, &image, &mut ocr);
            assert_eq!(list.rows.len(), shot.rows.len(), "{what}");
            for (row, at) in list.rows.iter().zip(&shot.rows) {
                let r = at.rect;
                let expected = PixelRect::new(px(r.left), px(r.top), px(r.right), px(r.bottom));
                assert!(
                    near(row.rect, expected, OFF),
                    "{what}: {row:?} for {expected:?}"
                );
                assert_eq!(row.whole, at.whole, "{what}: {row:?}");
                if at.whole && height > 1080 {
                    let text = row.text.as_deref();
                    assert!(reads_as(text, at), "{what}: {} for {at:?}", words(text));
                }
            }
        }
    }
}

/// The lowest and the highest of some scores.
#[derive(Clone, Copy)]
struct Range(f64, f64);

impl Range {
    const NONE: Range = Range(f64::INFINITY, f64::NEG_INFINITY);

    fn add(&mut self, score: f64) {
        *self = Range(self.0.min(score), self.1.max(score));
    }
}

/// What the tiles of some shots were judged by.
struct Scores {
    /// Of the slots with a tile the weaker side, of the others the stronger.
    edge: Range,
    no_edge: Range,
    /// The same of the marked and of the other slots: gold, then blue.
    marked: [Range; 2],
    unmarked: [Range; 2],
    /// The pairs that count as alike, and as different.
    alike: Range,
    different: Range,
    alike_pairs: usize,
    tiles: usize,
    unsure_marks: usize,
    unsure_looks: usize,
}

impl Scores {
    fn new() -> Scores {
        let none = Range::NONE;
        Scores {
            edge: none,
            no_edge: none,
            marked: [none; 2],
            unmarked: [none; 2],
            alike: none,
            different: none,
            alike_pairs: 0,
            tiles: 0,
            unsure_marks: 0,
            unsure_looks: 0,
        }
    }

    fn print(&self, what: &str) {
        let marks = ["gold", "blue"].iter().enumerate().map(|(k, name)| {
            let (yes, no) = (self.marked[k].0, self.unmarked[k].1);
            format!("{name} {yes:.2} and more, without {no:.2} and less")
        });
        println!(
            "{what}: {} tiles, edge {:.2} and more, without {:.2} and less; {}; \
             {} pairs alike, {:.3} and more, different {:.3} and less; unsure: {} marks, {} pairs",
            self.tiles,
            self.edge.0,
            self.no_edge.1,
            marks.collect::<Vec<_>>().join("; "),
            self.alike_pairs,
            self.alike.0,
            self.different.1,
            self.unsure_marks,
            self.unsure_looks,
        );
    }
}

/// Reads a shot's tiles and holds them to the list file: their number, no mark
/// where there is none, none called missing where there is one, and the fixed
/// rune, the same in every row, never called another one. What is unsure is
/// counted.
fn check_marks(what: &str, shot: &Shot, image: &Image, scores: &mut Scores) {
    let copy = list_copy(image);
    let read = PanelReader.read_list(size_of(image), &copy, &mut |_| Ok(Vec::new()));
    let Ok(ListRead::List(list)) = read else {
        panic!("{what}: {read:?}");
    };
    let measured = measured(size_of(image), &copy).expect("a size it places");
    assert_eq!(list.rows.len(), shot.rows.len(), "{what}");
    for ((row, at), slots) in list.rows.iter().zip(&shot.rows).zip(&measured.slots) {
        let marks = shot.marks(at);
        assert_eq!(row.tiles.len(), marks.len(), "{what}: {at:?}");
        assert_eq!(slots.is_empty(), !at.whole, "{what}: {at:?}");
        scores.tiles += marks.len();
        for (slot, shares) in slots.iter().enumerate() {
            let weaker = |s: [f64; 2]| s[0].min(s[1]);
            let stronger = |s: [f64; 2]| s[0].max(s[1]);
            match slot < marks.len() {
                true => scores.edge.add(weaker(shares.edge)),
                false => scores.no_edge.add(stronger(shares.edge)),
            }
            let there = marks.get(slot).copied().unwrap_or_default();
            for (k, (share, there)) in [(shares.gold, there.0), (shares.blue, there.1)]
                .into_iter()
                .enumerate()
            {
                match there {
                    true => scores.marked[k].add(weaker(share)),
                    false => scores.unmarked[k].add(stronger(share)),
                }
            }
        }
        for (slot, (tile, there)) in row.tiles.iter().zip(marks).enumerate() {
            for (seen, there) in [(tile.gold, there.0), (tile.blue, there.1)] {
                let what = format!("{what}: {at:?}, slot {}: {tile:?}", slot + 1);
                match there {
                    true => assert_ne!(seen, Mark::No, "{what}"),
                    false => assert_eq!(seen, Mark::No, "{what}"),
                }
                scores.unsure_marks += usize::from(seen == Mark::Unsure);
            }
        }
    }
    for (a, b, score) in &measured.pairs {
        let score = score.expect("a glyph on every tile");
        match list.looks.between(*a, *b) {
            Look::Alike => {
                scores.alike.add(score);
                scores.alike_pairs += 1;
            }
            Look::Different => scores.different.add(score),
            Look::Unsure => scores.unsure_looks += 1,
        }
    }
    let Some(tile) = shot.fixed else { return };
    let whole = (0..shot.rows.len()).filter(|row| shot.rows[*row].whole);
    let fixed: Vec<TileAt> = whole.map(|row| TileAt { row, tile }).collect();
    for pair in fixed.windows(2) {
        let look = list.looks.between(pair[0], pair[1]);
        assert_ne!(look, Look::Different, "{what}: {pair:?}");
    }
}

/// Every tile of every whole row, at the sizes the game was seen at: nothing is
/// unsure there, neither a mark nor whether two runes look alike.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn every_mark_in_the_shots_is_where_the_list_file_says() {
    let mut scores = Scores::new();
    for (shot, image) in images(|s| s.state != State::Other) {
        check_marks(&shot.file, &shot, &image, &mut scores);
    }
    scores.print("as taken");
    assert_eq!(scores.tiles, 546);
    assert_eq!((scores.unsure_marks, scores.unsure_looks), (0, 0));
}

/// At heights the game was not seen at, with resampled shots: a mark may become
/// unsure as it fades, and none appears. That is what is left of it when the
/// picture gets small, and no measurement of the game.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn resampled_marks_fade_and_never_appear() {
    let shots = images(|s| s.state != State::Other && s.size.height == 1440);
    for height in [720u32, 900, 1200, 2160] {
        let mut scores = Scores::new();
        let mut copies = Vec::new();
        for (shot, image) in &shots {
            let width = (f64::from(image.width * height) / f64::from(image.height)).round();
            let image = qt_capture::pixels::resize(image, width as u32, height);
            let what = format!("{} at {height}", shot.file);
            check_marks(&what, shot, &image, &mut scores);
            copies.push((shot.file.as_str(), size_of(&image), list_copy(&image)));
        }
        scores.print(&format!("resampled to {height}"));
        assert_eq!(scores.unsure_marks > 0, height == 720, "at {height}");
        // The mouse on a row changes no mark at any of them.
        let copy = |file: &str| copies.iter().find(|c| c.0 == file).unwrap();
        for (rest, hovered) in HOVERED {
            let ((_, size, rest), (_, _, hovered)) = (copy(rest), copy(hovered));
            assert!(PanelReader.same_list(*size, rest, hovered), "at {height}");
        }
    }
}

/// What the rows of a list pass on, by the app's own table and what the reader
/// says of this picture, as the app puts the two together.
fn passed_on(list: &List, rows: &[RowSeen<'_>]) -> PassedOn<'static> {
    let at = |at: runes::TileAt| TileAt {
        row: at.row,
        tile: at.tile,
    };
    Runes::shipped().passed_on(rows, |a, b| match list.looks.between(at(a), at(b)) {
        Look::Alike => Some(true),
        Look::Different => Some(false),
        Look::Unsure => None,
    })
}

fn seen(mark: Mark) -> Seen {
    match mark {
        Mark::Yes => Seen::Yes,
        Mark::No => Seen::No,
        Mark::Unsure => Seen::Unsure,
    }
}

/// The rows of a read as the rules take them.
fn rows_seen(list: &List) -> Vec<RowSeen<'static>> {
    let tile = |t: &eh_watch::Tile| Tile {
        carried: seen(t.gold),
        fixed: seen(t.blue),
    };
    let row = |r: &eh_watch::Row| RowSeen {
        read: r
            .text
            .as_deref()
            .and_then(|t| read_row(Rewards::shipped(), t)),
        tiles: r.tiles.iter().map(tile).collect(),
    };
    list.rows.iter().map(row).collect()
}

/// The whole path over the real pictures, the reader, the app's table and the
/// glyphs: every rune in a gold frame is named in every row that reads, and no
/// two tiles of a picture speak against the table, carried or not.
///
/// This shows that the table's names fit the glyphs. That the game calls a glyph
/// so it does not show.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn the_table_agrees_with_every_glyph_in_the_shots() {
    let mut ocr = WindowsBackend::new(None);
    let (mut rows_named, mut carried, mut tiles, mut unread) = (0, 0, 0, 0);
    let (mut swapped, mut hidden, mut unread_control) = (0, 0, 0);
    for (shot, image) in open_shots() {
        let file = &shot.file;
        let list = list(&shot, &image, &mut ocr);
        let rows = rows_seen(&list);
        let answers = passed_on(&list, &rows);
        assert!(answers.fixed.is_ok(), "{file}: {:?}", answers.fixed);
        for ((answer, row), at) in answers.rows.iter().zip(&rows).zip(&shot.rows) {
            if !at.whole {
                assert!(answer.is_err(), "{file}: {at:?}");
                continue;
            }
            if row.read.is_none() {
                assert_eq!(answer, &Err(WhyUnnamed::RowUnread), "{file}: {at:?}");
                unread += 1;
                continue;
            }
            let named = answer.as_ref();
            let named = named.unwrap_or_else(|why| panic!("{file}: {at:?}: {why:?}"));
            let gold = shot.marks(at).into_iter().filter(|(gold, _)| *gold);
            let fixed: Vec<bool> = named.iter().map(|c| c.fixed).collect();
            let expected: Vec<bool> = gold.map(|(_, blue)| blue).collect();
            assert_eq!(fixed, expected, "{file}: {at:?}");
            rows_named += 1;
            carried += named.len();
        }

        // The control: a row whose text is lost counts as unread.
        let mut lost = rows.clone();
        let whole = shot.rows.iter().position(|at| at.whole).unwrap();
        lost[whole].read = None;
        let said = &passed_on(&list, &lost).rows[whole];
        unread_control += usize::from(said == &Err(WhyUnnamed::RowUnread));

        // The same with a gold frame on every tile, so that each one's name is
        // held against all the others.
        let mut all = rows.clone();
        for tile in all.iter_mut().flat_map(|row| &mut row.tiles) {
            tile.carried = Seen::Yes;
        }
        let mut names: Vec<Vec<&str>> = Vec::new();
        for (answer, row) in passed_on(&list, &all).rows.iter().zip(&all) {
            names.push(vec![]);
            if row.read.is_some() {
                let named = answer.as_ref();
                let named = named.unwrap_or_else(|why| panic!("{file}: {why:?}"));
                assert_eq!(named.len(), row.tiles.len(), "{file}");
                tiles += named.len();
                names.pop();
                names.push(named.iter().map(|c| c.rune.name.as_str()).collect());
            }
        }

        // The control: with the names of two rows changed for each other the
        // glyphs speak against them, wherever a rune that this moves shows in a
        // third row. Where it does not, no glyph can tell.
        for b in 1..names.len() {
            for a in 0..b {
                let (one, other) = (&names[a], &names[b]);
                if one.is_empty() || one.len() != other.len() {
                    continue;
                }
                let moved = one.iter().zip(other).filter(|(x, y)| x != y);
                let moved: Vec<&str> = moved.flat_map(|(x, y)| [*x, *y]).collect();
                let third = (0..names.len()).filter(|k| ![a, b].contains(k));
                let told = third.flat_map(|k| &names[k]).any(|n| moved.contains(n));
                let mut wrong = all.clone();
                (wrong[a].read, wrong[b].read) = (all[b].read, all[a].read);
                let seen = passed_on(&list, &wrong).rows;
                let seen = seen.contains(&Err(WhyUnnamed::Glyph));
                assert!(seen || !told, "{file}: rows {} and {}", a + 1, b + 1);
                swapped += usize::from(seen);
                hidden += usize::from(!seen);
            }
        }
    }
    println!(
        "{rows_named} rows named with {carried} carried runes, {tiles} tiles agree, {unread} rows \
         do not read; two rows changed for each other: seen {swapped} times, not seen {hidden}"
    );
    assert_eq!((rows_named, unread), (108, 0));
    assert_eq!(unread_control, 14, "one in each shot");
    assert_eq!(carried, 109, "every gold frame");
    assert!(tiles > 450, "{tiles}");
    assert!(swapped > 100, "{swapped}");
}

/// The list in which the owner found on 2026-12-30 that a row can lack its
/// quantity: its last one is `Uncut Skill Gem` alone, while the second has the
/// `1x` before the gem of a level. The picture is in a folder of its own beside
/// the listed shots, as the documents' figures are of those; so its rows, their
/// tiles and the runes of their gold frames, slots 2 and 3, stand here.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn the_row_without_a_quantity_reads_in_the_session_shot() {
    const ROWS: [(&str, usize, &[&str]); 5] = [
        (
            "3x Greater Orb of Transmutation",
            5,
            &["Fire (fixed)", "Cold"],
        ),
        (
            "1x Uncut Skill Gem (Level 19)",
            5,
            &["Fire (fixed)", "Electrocuting"],
        ),
        ("1x Ward Rune", 2, &["Fire (fixed)"]),
        ("1x Mind Rune", 2, &["Fire (fixed)"]),
        ("Uncut Skill Gem", 2, &["Fire (fixed)"]),
    ];
    let file = folder().join("later").join("uncut-gem.png");
    let image = qt_capture::decode_jpeg_file(&file).unwrap_or_else(|e| panic!("{}", e.message));
    assert_eq!((image.width, image.height), (2560, 1440));
    assert!(is_open(&image), "the small check");
    let mut ocr = WindowsBackend::new(None);
    let ListRead::List(list) = read(&image, &mut ocr) else {
        panic!("no list found");
    };
    assert_eq!((list.above, list.below), (Unseen::No, Unseen::No));
    assert!(list.rows.iter().all(|r| r.whole), "{:?}", list.odd);

    // The reward and its quantity, or the lack of one.
    let rewards: Vec<String> = list.rows.iter().map(|r| words(r.text.as_deref())).collect();
    assert_eq!(rewards, ROWS.map(|r| r.0));

    // Each mark where the picture has it, and the runes by their names.
    let rows = rows_seen(&list);
    let answers = passed_on(&list, &rows);
    assert_eq!(answers.fixed.map(|r| r.name.as_str()), Ok("Fire"));
    for ((row, answer), (reward, tiles, runes)) in list.rows.iter().zip(&answers.rows).zip(ROWS) {
        assert_eq!(row.tiles.len(), tiles, "{reward}");
        for (slot, tile) in row.tiles.iter().enumerate() {
            let mark = |there| if there { Mark::Yes } else { Mark::No };
            let there = (mark([1, 2].contains(&slot)), mark(slot == 1));
            assert_eq!((tile.gold, tile.blue), there, "{reward}: slot {}", slot + 1);
        }
        let named = answer.as_ref();
        let named = named.unwrap_or_else(|why| panic!("{reward}: {why:?}"));
        let name = |c: &eh_core::runes::Carried<'_>| match c.fixed {
            true => format!("{} (fixed)", c.rune.name),
            false => c.rune.name.clone(),
        };
        let named: Vec<String> = named.iter().map(name).collect();
        assert_eq!(named, runes, "{reward}");
    }
}

/// The list in which the owner found on 2026-12-30 that a long reward beside
/// five runes did not read: the game writes it in smaller letters, up to 3 px from
/// the last tile, and the reader cut its first letter off. Also in the folder of
/// its own.
///
/// What the OCR makes of a cut letter goes by its height in the picture, so the
/// rewards are read again a little higher in it, and at a height of 1080. That
/// one is resampled, which is not how the game draws at that size.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn the_rows_beside_the_last_tile_read_in_the_session_shot() {
    // Each row's reward, its tiles and the rune in its gold frame.
    const ROWS: [(&str, usize, &str); 11] = [
        ("1x Thaumaturgic Flux (Level 19)", 5, "Earth"),
        ("Skill Level 20: Verisium Manifestations", 5, "Lightning"),
        ("Skill Level 20: Powered by Verisium", 5, "Earth"),
        ("Skill Level 20: Remnants of Kalguur", 5, "Tempest"),
        ("Skill Level 20: Grim Pillars", 5, "Earth"),
        ("Skill Level 20: Bitter Dead", 5, "Prismatic"),
        ("Verisium Pile", 3, "Sky"),
        ("Support: Scouring Flame", 3, "Fire"),
        ("Support: Runeforged Blades", 3, "Electrocuting"),
        ("Skill: Verisium Manifestations", 3, "Rage"),
        ("Skill: Powered by Verisium", 3, "Earth"),
    ];
    let file = folder().join("later").join("gem-level-unread.png");
    let image = qt_capture::decode_jpeg_file(&file).unwrap_or_else(|e| panic!("{}", e.message));
    assert_eq!((image.width, image.height), (2560, 1440));
    assert!(is_open(&image), "the small check");
    let mut ocr = WindowsBackend::new(None);
    // The list with the area cut so many pixels lower, its rewards checked.
    let mut read_at = |image: &Image, lower: i32| -> List {
        let what = format!("at {}, cut {lower} px lower", image.height);
        let size = size_of(image);
        let area = PanelReader.areas(size).expect("a size it places").list;
        let area = PixelRect::new(area.left, area.top + lower, area.right, area.bottom + lower);
        let mut ocr = |copy: &Image| ScreenBackend::ocr(&mut ocr, copy);
        let read = PanelReader.read_list(size, &cut(image, area), &mut ocr);
        let Ok(ListRead::List(list)) = read else {
            panic!("{what}: no list found");
        };
        assert_eq!(list.rows.len(), ROWS.len() + 1, "{what}");
        for (k, (row, (reward, ..))) in list.rows.iter().zip(ROWS).enumerate() {
            assert!(row.whole, "{what}: row {}", k + 1);
            let read = row.text.as_deref().ok_or(WhyUnread::NoText);
            let read = read.and_then(|t| read_or_why(Rewards::shipped(), t));
            let read = read.map(|r| r.words());
            assert_eq!(read.as_deref(), Ok(reward), "{what}: row {}", k + 1);
        }
        let last = &list.rows[ROWS.len()];
        assert!(!last.whole && last.text.is_none(), "{what}: the cut row");
        list
    };
    let list = read_at(&image, 0);
    for lower in 1..=3 {
        read_at(&image, lower);
    }
    read_at(&qt_capture::pixels::resize(&image, 1920, 1080), 0);

    // Each mark where the picture has it, and the runes by their names.
    assert_eq!((list.above, list.below), (Unseen::No, Unseen::Yes));
    let rows = rows_seen(&list);
    let answers = passed_on(&list, &rows);
    assert_eq!(answers.fixed.map(|r| r.name.as_str()), Ok("Ward"));
    for ((row, answer), (reward, tiles, rune)) in list.rows.iter().zip(&answers.rows).zip(ROWS) {
        assert_eq!(row.tiles.len(), tiles, "{reward}");
        for (slot, tile) in row.tiles.iter().enumerate() {
            let mark = |there| if there { Mark::Yes } else { Mark::No };
            let there = (mark(slot == 1), mark(slot == 2));
            assert_eq!((tile.gold, tile.blue), there, "{reward}: slot {}", slot + 1);
        }
        let named = answer.as_ref();
        let named = named.unwrap_or_else(|why| panic!("{reward}: {why:?}"));
        let named: Vec<(&str, bool)> = named
            .iter()
            .map(|c| (c.rune.name.as_str(), c.fixed))
            .collect();
        assert_eq!(named, [(rune, false)], "{reward}");
    }
}

/// The least a list can change by: a scroll of one pixel, and one digit.
#[test]
#[ignore = "reads the owner's screenshots: set EH_SHOTS"]
fn a_small_change_is_another_list() {
    for (shot, image) in open_shots() {
        let area = PanelReader.areas(shot.size).unwrap().list;
        let down = PixelRect::new(area.left, area.top + 1, area.right, area.bottom + 1);
        let (before, now) = (cut(&image, area), cut(&image, down));
        assert!(
            !PanelReader.same_list(shot.size, &before, &now),
            "{}",
            shot.file
        );
    }
    // The 2 of `2x Runic Alloy` put over the 1 of `1x Adaptive Alloy`.
    let (shot, image) = one("few-rows.png");
    let mut other = image.clone();
    for y in 0..32 {
        for x in 0..19 {
            let at = |x: usize, y: usize| (y * image.width as usize + x) * 4;
            let (from, to) = (at(553 + x, 590 + y), at(522 + x, 527 + y));
            other.bgra[to..to + 4].copy_from_slice(&image.bgra[from..from + 4]);
        }
    }
    let (before, now) = (list_copy(&image), list_copy(&other));
    assert!(!PanelReader.same_list(shot.size, &before, &now));
}
