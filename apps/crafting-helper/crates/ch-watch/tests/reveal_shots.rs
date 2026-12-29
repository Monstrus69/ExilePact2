//! The owner's screenshots of the reveal window (the Well of Souls), read as
//! the app reads the game: decoded with `qt-capture`'s decoder, the window
//! found by the locator, its words and options read by Windows' own OCR
//! (en-US), and each option matched to the item that waited for the reveal,
//! and to no item at all.
//!
//! As with the tooltip shots (`tests/shots.rs`), the images stay on the
//! owner's machine: these tests read them from the folder `CH_TOOLTIP_SHOTS`
//! names and are `#[ignore]`d. Run them with
//!
//! ```text
//! CH_TOOLTIP_SHOTS="$USERPROFILE/crafting-helper-shots" cargo test -p ch-watch --test reveal_shots -- --include-ignored
//! ```
//!
//! `tests/reveal_shots.txt` lists the shots, the measured places and the
//! modifiers expected. Nothing here prints a line's text: the messages carry
//! file names, places, modifier ids and counts.

#![cfg(windows)]

mod common;

use std::path::PathBuf;

use ch_engine::ch_data;
use ch_engine::ch_item::{Item, ItemClass};
use ch_watch::{
    read_without_item, tiers_without_item, why_unread_without_item, LooseRead, OptionBox,
    OptionRead, ReadCalls, Reader, RevealPool, RevealRead, RevealWindow, SetTiers, TierOf,
    TooltipRead, UnreadOption,
};
use common::fill;
use qt_capture::WindowsBackend;
use qt_screen::{
    fuzzy_score, normalize, BackendError, Image, OverlayState, PixelLine, PixelRect, ScreenBackend,
    WindowHandle,
};

const EXPECTED: &str = include_str!("reveal_shots.txt");
/// The twenty-one shots without a reveal window.
const TOOLTIP_SHOTS: &str = include_str!("shots.txt");

// ---------------------------------------------------------------------------
// The list.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Options,
    Lit,
    Closed,
}

struct Expected {
    id: String,
    tier: u32,
    text: PixelRect,
}

struct Shot {
    file: String,
    state: State,
    /// The game's client inside the image.
    client: PixelRect,
    panel: PixelRect,
    item: String,
    options: Vec<Expected>,
}

fn rect(words: &[&str]) -> PixelRect {
    let n: Vec<i32> = words
        .iter()
        .map(|w| w.parse().expect("tests/reveal_shots.txt: a number"))
        .collect();
    PixelRect::new(n[0], n[1], n[2], n[3])
}

fn all_shots() -> Vec<Shot> {
    let mut shots: Vec<Shot> = Vec::new();
    for line in EXPECTED.lines().map(str::trim) {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.first() {
            Some(&"shot") => {
                let state = match words[2] {
                    "options" => State::Options,
                    "lit" => State::Lit,
                    "closed" => State::Closed,
                    other => panic!("tests/reveal_shots.txt: unknown state {other}"),
                };
                let closed = state == State::Closed;
                assert_eq!(words.len(), if closed { 7 } else { 12 }, "{line}");
                shots.push(Shot {
                    file: words[1].to_string(),
                    state,
                    client: rect(&words[3..7]),
                    panel: if closed {
                        PixelRect::new(0, 0, 0, 0)
                    } else {
                        rect(&words[7..11])
                    },
                    item: words.get(11).unwrap_or(&"").to_string(),
                    options: Vec::new(),
                });
            }
            Some(&"option") => {
                assert_eq!(words.len(), 7, "{line}");
                let shot = shots.last_mut().expect("a shot before its options");
                shot.options.push(Expected {
                    id: words[1].to_string(),
                    tier: words[2].parse().expect("a tier"),
                    text: rect(&words[3..7]),
                });
            }
            _ => {}
        }
    }
    shots
}

/// The shots with options on offer.
fn reveals() -> Vec<Shot> {
    let shots: Vec<Shot> = all_shots()
        .into_iter()
        .filter(|s| s.state != State::Closed)
        .collect();
    assert_eq!(shots.len(), 7);
    assert!(shots.iter().all(|s| s.options.len() == 3));
    shots
}

fn shot(file: &str) -> Shot {
    all_shots()
        .into_iter()
        .find(|s| s.file.starts_with(file))
        .unwrap_or_else(|| panic!("tests/reveal_shots.txt lists no {file}"))
}

fn folder() -> PathBuf {
    let dir = std::env::var_os("CH_TOOLTIP_SHOTS")
        .expect("set CH_TOOLTIP_SHOTS to the folder of the owner's screenshots");
    PathBuf::from(dir)
}

fn client_image(file: &str, client: PixelRect) -> Image {
    let image = qt_capture::decode_jpeg_file(&folder().join(file))
        .unwrap_or_else(|e| panic!("{file}: {}", e.message));
    let (w, h) = (client.width() as u32, client.height() as u32);
    assert!(
        client.right as u32 <= image.width && client.bottom as u32 <= image.height,
        "{file}: the client lies outside the image"
    );
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    for y in client.top..client.bottom {
        let start = (y as usize * image.width as usize + client.left as usize) * 4;
        bgra.extend_from_slice(&image.bgra[start..start + w as usize * 4]);
    }
    Image {
        width: w,
        height: h,
        bgra,
    }
}

impl Shot {
    fn image(&self) -> Image {
        client_image(&self.file, self.client)
    }

    /// The item that waited for this reveal.
    fn item(&self) -> Item {
        if self.item.ends_with(".txt") {
            let path = folder().join(&self.item);
            let text =
                std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", self.item));
            return ch_engine::ch_item::parse(&text)
                .unwrap_or_else(|e| panic!("{}: the copy does not parse: {e:?}", self.item));
        }
        let parts: Vec<&str> = self.item.split('/').collect();
        let class = match parts[0] {
            "gloves" => "Gloves",
            "helmets" => "Helmets",
            other => panic!("tests/reveal_shots.txt: no item of class {other}"),
        };
        let side = match parts[2] {
            "prefix" => "Prefix",
            "suffix" => "Suffix",
            other => panic!("tests/reveal_shots.txt: unknown side {other}"),
        };
        common::parse(&format!(
            "Item Class: {class}\nRarity: Rare\nGale Snare\n{}\n--------\nItem Level: 81\n--------\n\
             {{ Unrevealed Desecrated {side} Modifier }}\n",
            parts[1].replace('_', " ")
        ))
    }

    fn pool(&self) -> RevealPool {
        RevealPool::of(&self.item())
            .unwrap_or_else(|| panic!("{}: the item waits for no reveal", self.file))
    }

    /// Each option's words without its numbers: from the transcription
    /// beside the shot, else from the data's text of the modifier.
    fn words(&self) -> Vec<Vec<String>> {
        let only_words = |text: &str| -> Vec<String> {
            let letters: String = text
                .chars()
                .map(|c| if c.is_alphabetic() { c } else { ' ' })
                .collect();
            normalize(&letters).split(' ').map(str::to_string).collect()
        };
        let path = folder().join(self.file.replace(".png", ".txt"));
        match std::fs::read_to_string(path) {
            Ok(text) => text
                .replace("\r\n", "\n")
                .split("\n\n")
                .filter(|block| !block.trim().is_empty())
                .map(only_words)
                .collect(),
            Err(_) => self
                .options
                .iter()
                .map(|o| {
                    let of_id = ItemClass::ALL
                        .iter()
                        .filter_map(ch_data::class_data)
                        .find_map(|d| d.find_mod(&o.id))
                        .unwrap_or_else(|| panic!("no modifier {}", o.id));
                    only_words(&of_id.lines.join(" "))
                })
                .collect(),
        }
    }
}

// ---------------------------------------------------------------------------
// The read.

/// What OCR loses of the lines it reads in the panel, top to bottom.
#[derive(Clone, Copy)]
enum Loses {
    Line(usize),
    /// This word of this line; the line's box stays as wide.
    Word(usize, usize),
}

/// The read calls over one image, and Windows' OCR.
struct ShotCalls {
    image: Image,
    overlay: Option<PixelRect>,
    ocr: WindowsBackend,
    loses: Option<Loses>,
    /// How many words OCR read in each of the panel's lines, before any loss.
    words: Vec<usize>,
}

impl ShotCalls {
    fn new(image: Image) -> ShotCalls {
        ShotCalls {
            image,
            overlay: None,
            ocr: WindowsBackend::new(None),
            loses: None,
            words: Vec::new(),
        }
    }

    fn look(&mut self, badges: &[PixelRect], text: bool) -> RevealRead {
        let client = PixelRect::new(0, 0, self.image.width as i32, self.image.height as i32);
        Reader::new()
            .look(self, WindowHandle(0), client, badges, text, true)
            .unwrap_or_else(|e| panic!("{}", e.message))
    }

    /// The options of a look that must find them.
    fn options(&mut self, badges: &[PixelRect], what: &str) -> RevealWindow {
        match self.look(badges, true) {
            RevealRead::Options(window) => window,
            other => panic!("{what}: {}", kind(&other)),
        }
    }
}

impl ReadCalls for ShotCalls {
    fn capture(&mut self, _: WindowHandle, _: PixelRect) -> Result<Image, BackendError> {
        Ok(self.image.clone())
    }

    fn overlay(&mut self) -> Result<Option<OverlayState>, BackendError> {
        Ok(self.overlay.map(|rect| OverlayState {
            rect,
            visible: true,
        }))
    }

    fn ocr(&mut self, image: &Image) -> Result<Vec<PixelLine>, BackendError> {
        let mut lines = ScreenBackend::ocr(&mut self.ocr, image)?;
        // The panel is by far the highest of the crops a look reads.
        if image.height * 9 > self.image.height {
            lines.sort_by_key(|l| l.bbox.top);
            let words = |l: &PixelLine| l.text.split_whitespace().count();
            self.words = lines.iter().map(words).collect();
            match self.loses {
                Some(Loses::Line(at)) => drop(lines.remove(at)),
                Some(Loses::Word(at, word)) => {
                    let mut rest: Vec<&str> = lines[at].text.split_whitespace().collect();
                    rest.remove(word);
                    lines[at].text = rest.join(" ");
                }
                None => {}
            }
        }
        Ok(lines)
    }
}

fn kind(read: &RevealRead) -> String {
    match read {
        RevealRead::NoWindow { gave_up, .. } | RevealRead::NotThere { gave_up } => {
            format!("no window ({gave_up})")
        }
        RevealRead::There => "there, no text".to_string(),
        RevealRead::Covered => "covered".to_string(),
        RevealRead::Black => "black".to_string(),
        RevealRead::Options(w) => format!(
            "{} options{}",
            w.set.options.len(),
            if w.set.complete { "" } else { ", incomplete" }
        ),
    }
}

/// An option read as one modifier at one tier, by id; else what it is.
fn offered(pool: &RevealPool, option: &OptionBox) -> String {
    match pool.read(option) {
        OptionRead::Settled(o) => format!("{} T{}", o.mod_id, o.tier),
        OptionRead::Span(offers) => format!("{} offers", offers.len()),
        OptionRead::NoFit => "no fit".to_string(),
        OptionRead::Unread => {
            let why = pool.why_unread(option).expect("a reason");
            format!("unread ({})", why.as_str())
        }
    }
}

fn offers(pool: &RevealPool, window: &RevealWindow) -> Vec<String> {
    (window.set.options.iter())
        .map(|o| offered(pool, o))
        .collect()
}

fn expected(shot: &Shot) -> Vec<String> {
    (shot.options.iter())
        .map(|o| format!("{} T{}", o.id, o.tier))
        .collect()
}

fn text_box(option: &OptionBox) -> PixelRect {
    let first = option.lines.first().expect("a line").bbox;
    option.lines.iter().fold(first, |a, l| {
        PixelRect::new(
            a.left.min(l.bbox.left),
            a.top.min(l.bbox.top),
            a.right.max(l.bbox.right),
            a.bottom.max(l.bbox.bottom),
        )
    })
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

fn within(outer: PixelRect, inner: PixelRect) -> bool {
    outer.left <= inner.left
        && outer.top <= inner.top
        && outer.right >= inner.right
        && outer.bottom >= inner.bottom
}

// ---------------------------------------------------------------------------
// The tests.

/// The positive control: OCR of the whole shot, no locator, reads most of
/// the words of every option, underlined and lit ones too. If it does not,
/// no locator can help. A word counts only when it is read within the
/// option's own text as measured: the rest of the screen has a `to` or a
/// `Life` of its own.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn ocr_reads_the_options_control() {
    let mut backend = WindowsBackend::new(None);
    let mut short = Vec::new();
    for shot in reveals() {
        let lines = ScreenBackend::ocr(&mut backend, &shot.image())
            .unwrap_or_else(|e| panic!("{}: {}", shot.file, e.message));
        let options = shot.words();
        assert_eq!(options.len(), shot.options.len(), "{}", shot.file);
        for (n, words) in options.iter().enumerate() {
            let at = shot.options[n].text;
            let own = PixelRect::new(at.left - 6, at.top - 6, at.right + 6, at.bottom + 10);
            let text: Vec<&str> = lines
                .iter()
                .filter(|l| within(own, l.bbox))
                .map(|l| l.text.as_str())
                .collect();
            let text = normalize(&text.join(" "));
            // Each word read is found once.
            let mut read: Vec<&str> = text.split(' ').collect();
            let mut found = 0;
            for word in words {
                if let Some(k) = read.iter().position(|r| fuzzy_score(word, r) >= 0.8) {
                    read.remove(k);
                    found += 1;
                }
            }
            println!(
                "{}: option {}: {found} of {} words",
                shot.file,
                n + 1,
                words.len()
            );
            if found * 2 <= words.len() {
                short.push(format!("{} option {}", shot.file, n + 1));
            }
        }
    }
    assert!(short.is_empty(), "OCR read no more than half of: {short:?}");
}

/// The window is found where it was measured, with one row for each option,
/// whatever its light, at both sizes and at both of its places; and a look
/// that asks for no text says it is there.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn reveal_window_found_in_every_reveal_shot() {
    for shot in reveals() {
        let mut calls = ShotCalls::new(shot.image());
        let window = calls.options(&[], &shot.file);
        println!("{}: panel {:?}", shot.file, window.panel);
        assert!(window.set.complete, "{}", shot.file);
        assert!(
            near(window.panel, shot.panel, 1),
            "{}: found {:?}, measured {:?}",
            shot.file,
            window.panel,
            shot.panel
        );
        assert_eq!(window.set.options.len(), 3, "{}", shot.file);
        let mut above = window.panel.top;
        for ((option, row), want) in window
            .set
            .options
            .iter()
            .zip(&window.rows)
            .zip(&shot.options)
        {
            let row = row.unwrap_or_else(|| panic!("{}: a row not measured", shot.file));
            assert_eq!(option.rect, row, "{}", shot.file);
            assert!(
                row.top >= above && within(window.panel, row),
                "{}",
                shot.file
            );
            above = row.bottom;
            let text = text_box(option);
            assert!(
                near(text, want.text, 2) && within(row, text),
                "{}: text at {text:?}, measured {:?}",
                shot.file,
                want.text
            );
        }
        // The title, the close button and the button below lie outside the
        // panel, in the client.
        assert_eq!(window.keep_clear.len(), 3);
        for clear in &window.keep_clear {
            assert!(!clear.intersects(&window.panel), "{}", shot.file);
        }
        assert_eq!(calls.look(&[], false), RevealRead::There, "{}", shot.file);
    }
}

/// None of the twenty-one tooltip shots reads as a reveal window, nor does the
/// window before its reveal; and each such look brings the tooltips of the
/// same copy as a read without the look does.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn no_reveal_window_in_the_other_shots() {
    let mut others: Vec<(String, PixelRect)> = TOOLTIP_SHOTS
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            (words[0].to_string(), rect(&words[2..6]))
        })
        .collect();
    assert_eq!(others.len(), 21);
    let closed = all_shots().into_iter().filter(|s| s.state == State::Closed);
    others.extend(closed.map(|s| (s.file, s.client)));
    assert_eq!(others.len(), 22);
    let mut tooltips_seen = 0;
    for (file, client) in others {
        let mut calls = ShotCalls::new(client_image(&file, client));
        for text in [true, false] {
            let look = calls.look(&[], text);
            println!("{file}: {}", kind(&look));
            let RevealRead::NoWindow { tooltips, .. } = look else {
                panic!("{file}: {}", kind(&look));
            };
            if text {
                let area = PixelRect::new(0, 0, client.width(), client.height());
                let alone = Reader::new()
                    .read(&mut calls, WindowHandle(0), area)
                    .unwrap_or_else(|e| panic!("{file}: {}", e.message));
                assert!(tooltips == alone, "{file}: other tooltips");
                tooltips_seen += usize::from(matches!(tooltips, TooltipRead::Boxes(_)));
            }
        }
    }
    assert!(tooltips_seen >= 19, "{tooltips_seen}");
}

#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn every_option_reads_to_its_modifier_and_tier() {
    for shot in reveals() {
        let window = ShotCalls::new(shot.image()).options(&[], &shot.file);
        assert_eq!(
            offers(&shot.pool(), &window),
            expected(&shot),
            "{}",
            shot.file
        );
    }
}

/// The options alone, with the item never asked: each gives its one tier but
/// for the belt's (20's reveal), where boots could offer the same three and
/// two of them could be either's. The tier its item says is always among them.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn every_reveal_shot_gives_its_tiers_without_an_item() {
    for shot in reveals() {
        let answers: [&[(u32, u32)]; 3] = match &shot.file[..2] {
            "19" => [&[(1, 1)], &[(3, 9)], &[(3, 4)]],
            "21" | "22" | "24" => [&[(1, 1)], &[(2, 8), (3, 9)], &[(7, 8), (8, 9)]],
            "23" | "26" => [&[(7, 7)], &[(8, 8)], &[(2, 6)]],
            "27" => [&[(4, 6)], &[(3, 6)], &[(3, 7)]],
            _ => panic!("{}: no tiers listed", shot.file),
        };
        let window = ShotCalls::new(shot.image()).options(&[], &shot.file);
        let mut reads: Vec<LooseRead> = Vec::new();
        for (option, want) in window.set.options.iter().zip(&shot.options) {
            let read = read_without_item(option);
            let named = |tier| {
                let mut fits = read.fits().iter();
                fits.any(|f| f.mod_id == want.id && f.tier == tier)
            };
            assert!(
                named(want.tier),
                "{}: {} T{} not read ({:?})",
                shot.file,
                want.id,
                want.tier,
                why_unread_without_item(option)
            );
            reads.push(read);
        }
        let want = answers.map(|option| {
            let tiers = option.iter().map(|&(tier, of)| TierOf { tier, of });
            tiers.collect::<Vec<_>>()
        });
        let got = tiers_without_item(&reads);
        println!("{}: {got:?}", shot.file);
        assert_eq!(got, SetTiers::Tiers(want.to_vec()), "{}", shot.file);
        for (want, tiers) in shot.options.iter().zip(&want) {
            assert!(tiers.iter().any(|t| t.tier == want.tier), "{}", shot.file);
        }
    }
}

/// A hovered row (22) and a clicked, green one (24) read as the same rows
/// unlit (21) do, at the same places; and the green row of the first
/// screenshot reads as its modifier.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn a_highlighted_option_reads_like_the_others() {
    let read = |file: &str| {
        let shot = shot(file);
        let window = ShotCalls::new(shot.image()).options(&[], &shot.file);
        (offers(&shot.pool(), &window), window)
    };
    let (unlit, plain) = read("21-");
    for file in ["22-", "24-"] {
        let (offers, window) = read(file);
        assert_eq!(offers, unlit, "{file}");
        assert_eq!(window.rows, plain.rows, "{file}");
        assert_eq!(window.set.complete, plain.set.complete, "{file}");
    }
    assert_eq!(read("19-").0, expected(&shot("19-")));
    // 23 is 26 with its first row hovered.
    assert_eq!(read("23-").0, read("26-").0);
}

/// A row that shows no text, and a panel whose end is not in the copy, never
/// give a complete set; and a line that OCR loses leaves its option unread,
/// never another modifier.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn an_image_missing_an_option_is_not_complete() {
    for shot in reveals() {
        let pool = shot.pool();
        let whole = ShotCalls::new(shot.image()).options(&[], &shot.file);
        let rows: Vec<PixelRect> = whole.rows.iter().map(|r| r.expect("a row")).collect();
        for (gone, row) in rows.iter().enumerate() {
            // The option's text painted over with the row's ground, taken
            // from the same rows of pixels at the panel's left.
            let mut image = shot.image();
            let text = text_box(&whole.set.options[gone]);
            for y in text.top - 4..text.bottom + 8 {
                let ground = ((y * image.width as i32 + row.left + 40) * 4) as usize;
                let ground = [0, 1, 2].map(|c| image.bgra[ground + c]);
                let line = PixelRect::new(text.left - 6, y, text.right + 6, y + 1);
                fill(&mut image, line, ground);
            }
            let window = ShotCalls::new(image).options(&[], &shot.file);
            assert!(!window.set.complete, "{} without {gone}", shot.file);
            let mut rest = expected(&shot);
            rest.remove(gone);
            assert_eq!(offers(&pool, &window), rest, "{} without {gone}", shot.file);

            // The copy ends inside this row, or something stands over all
            // below it.
            let mut image = shot.image();
            let below = PixelRect::new(
                0,
                row.top + row.height() / 2,
                image.width as i32,
                image.height as i32,
            );
            fill(&mut image, below, [70, 90, 60]);
            match ShotCalls::new(image).look(&[], true) {
                RevealRead::NoWindow { .. } => {}
                RevealRead::Options(w) if !w.set.complete => {}
                other => panic!("{} cut in row {gone}: {}", shot.file, kind(&other)),
            }
        }
        // Each line OCR reads, lost in turn.
        let lines: Vec<usize> = (whole.set.options.iter().enumerate())
            .flat_map(|(n, o)| o.lines.iter().map(move |_| n))
            .collect();
        for (at, option) in lines.iter().enumerate() {
            let mut calls = ShotCalls::new(shot.image());
            calls.loses = Some(Loses::Line(at));
            let window = calls.options(&[], &shot.file);
            let mut want = expected(&shot);
            want[*option] = format!("unread ({})", UnreadOption::NoText.as_str());
            assert_eq!(offers(&pool, &window), want, "{} line {at}", shot.file);
        }
    }
}

/// Each word OCR reads, lost in turn with the line's box as wide as before,
/// leaves its option unread, at both sizes and in a green row too: never
/// another modifier, and never this one at a guess.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn a_word_lost_inside_a_line_leaves_its_option_unread() {
    for file in ["19-", "24-", "26-"] {
        let shot = shot(file);
        let pool = shot.pool();
        let mut calls = ShotCalls::new(shot.image());
        let whole = calls.options(&[], &shot.file);
        assert_eq!(offers(&pool, &whole), expected(&shot), "{file}");
        let words = calls.words.clone();
        let options: Vec<usize> = (whole.set.options.iter().enumerate())
            .flat_map(|(n, o)| o.lines.iter().map(move |_| n))
            .collect();
        assert_eq!(words.len(), options.len(), "{file}");
        println!("{file}: {} words lost in turn", words.iter().sum::<usize>());
        for (line, option) in options.iter().enumerate() {
            assert!(words[line] >= 3, "{file} line {line}");
            for word in 0..words[line] {
                calls.loses = Some(Loses::Word(line, word));
                let mut want = expected(&shot);
                want[*option] = format!("unread ({})", UnreadOption::NoText.as_str());
                let window = calls.options(&[], &shot.file);
                assert_eq!(offers(&pool, &window), want, "{file} line {line}: {word}");
            }
        }
    }
}

/// A badge as the app draws one: a dark ground, a light edge and light words.
fn draw_badge(image: &mut Image, at: PixelRect) {
    fill(image, at, [205, 214, 222]);
    let ground = PixelRect::new(at.left + 2, at.top + 2, at.right - 2, at.bottom - 2);
    fill(image, ground, [24, 20, 18]);
    let mut y = at.top + 8;
    while y + 12 < at.bottom {
        let mut x = at.left + 10;
        while x + 6 < at.right - 8 {
            fill(image, PixelRect::new(x, y, x + 5, y + 11), [225, 232, 238]);
            x += 9;
        }
        y += 18;
    }
}

/// The app's badges, drawn where it puts them (in the rows at their right or
/// left end, or beside the panel) and passed to the look, change nothing it
/// reads; not passed, they would. One that covers part of a line ends the
/// line's box at its edge.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn badges_drawn_in_place_change_no_read() {
    let mut in_rows = 0;
    for shot in reveals() {
        let whole = ShotCalls::new(shot.image()).options(&[], &shot.file);
        let rows: Vec<PixelRect> = whole.rows.iter().map(|r| r.expect("a row")).collect();
        for (width, height) in [(92, 28), (92, 64), (136, 46), (136, 64)] {
            let (row, panel) = (rows[0], whole.panel);
            for (left, in_row) in [
                (row.right - 4 - width, true),
                (row.left + 4, true),
                (panel.right + 2, false),
                (panel.left - 2 - width, false),
            ] {
                let badges: Vec<PixelRect> = rows
                    .iter()
                    .map(|r| {
                        let top = (r.top + r.bottom) / 2 - height / 2;
                        PixelRect::new(left, top, left + width, top + height)
                    })
                    .collect();
                let too_near = |b: &PixelRect| {
                    let grown = PixelRect::new(b.left - 8, b.top - 8, b.right + 8, b.bottom + 8);
                    whole
                        .set
                        .options
                        .iter()
                        .any(|o| grown.intersects(&text_box(o)))
                };
                if badges.iter().any(too_near) {
                    continue;
                }
                in_rows += usize::from(in_row);
                let mut image = shot.image();
                for badge in &badges {
                    draw_badge(&mut image, *badge);
                }
                let mut calls = ShotCalls::new(image);
                let what = format!("{} badges {width}x{height} at {left}", shot.file);
                assert!(
                    calls.options(&badges, &what) == whole,
                    "{what}: another read"
                );
                assert_eq!(calls.look(&badges, false), RevealRead::There, "{what}");
                if in_row {
                    let ignored = calls.look(&[], true);
                    assert!(ignored != RevealRead::Options(whole.clone()), "{what}");
                }
            }
        }
        // Over an option's end, its beginning, and a word in it.
        for (n, option) in whole.set.options.iter().enumerate() {
            let (text, row) = (text_box(option), rows[n]);
            let third = text.width() / 3;
            let end = PixelRect::new(
                text.right - third,
                row.top + 20,
                row.right - 4,
                row.bottom - 20,
            );
            let start = PixelRect::new(
                row.left + 4,
                row.top + 20,
                text.left + third,
                row.bottom - 20,
            );
            for (badge, at_end) in [(end, true), (start, false)] {
                let mut image = shot.image();
                draw_badge(&mut image, badge);
                let window = ShotCalls::new(image).options(&[badge], &shot.file);
                let what = format!("{} option {n} under a badge", shot.file);
                assert_eq!(window.set.options.len(), 3, "{what}");
                for line in &window.set.options[n].lines {
                    if at_end {
                        assert_eq!(line.bbox.right, badge.left, "{what}");
                    } else {
                        assert_eq!(line.bbox.left, badge.right, "{what}");
                    }
                }
                let others = |w: &RevealWindow| -> Vec<OptionBox> {
                    let mut options = w.set.options.clone();
                    options.remove(n);
                    options
                };
                assert!(
                    others(&window) == others(&whole),
                    "{what}: the others changed"
                );
            }
        }
    }
    assert!(in_rows >= 12, "only {in_rows} sets of badges in the rows");
}

/// The app's guide overlay over a part of the panel: the options are covered
/// and nothing is read; over the title alone, the button says which window it
/// is.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn the_overlay_over_the_options_covers_them() {
    let shot = shot("21-");
    let panel = shot.panel;
    let over = |rect: PixelRect| {
        let mut image = shot.image();
        fill(&mut image, rect, [30, 26, 24]);
        let mut calls = ShotCalls::new(image);
        calls.overlay = Some(rect);
        calls.look(&[], true)
    };
    let corner = PixelRect::new(
        panel.right - 200,
        panel.bottom - 60,
        panel.right + 276,
        panel.bottom + 106,
    );
    assert_eq!(over(corner), RevealRead::Covered);
    let top = PixelRect::new(
        panel.left + 60,
        panel.top - 120,
        panel.left + 536,
        panel.top + 46,
    );
    assert_eq!(over(top), RevealRead::Covered);
    let title = PixelRect::new(
        panel.left + 110,
        panel.top - 460,
        panel.left + 586,
        panel.top - 294,
    );
    let RevealRead::Options(window) = over(title) else {
        panic!("not found with its title covered");
    };
    assert!(window.set.complete);
}
