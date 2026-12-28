//! The owner's tooltip screenshots, read as the app reads the game: decoded
//! with `qt-capture`'s decoder, the tooltips found by the locator, and their
//! crops read by Windows' own OCR (en-US), the backend the app uses.
//!
//! The images and their item copies stay on the owner's machine, never in a
//! repository: these tests read them from the folder `CH_TOOLTIP_SHOTS`
//! names and are `#[ignore]`d, so the default run needs no image. Run them
//! with
//!
//! ```text
//! CH_TOOLTIP_SHOTS="$USERPROFILE/crafting-helper-shots" cargo test -p ch-watch --test shots -- --include-ignored
//! ```
//!
//! `tests/shots.txt` lists the shots, their kinds and the hand-measured
//! tooltip boxes. Nothing here prints or keeps a line's text: the messages
//! carry file names, counts and read kinds.

#![cfg(windows)]

mod common;

use std::path::PathBuf;

use ch_engine::ch_data::Kind as Side;
use ch_engine::ch_item::{Item, ModKind};
use ch_watch::{
    classify, classify_step, classify_step_detailed, item_key, locate, MostChange, ReadCalls,
    ReadKind, Reader, RefusalDetail, StepChange, TooltipBox, TooltipRead, Unreadable,
    UnrevealedChange,
};
use qt_capture::WindowsBackend;
use qt_screen::{
    fuzzy_score, normalize, BackendError, Image, OverlayState, PixelLine, PixelRect, ScreenBackend,
    WindowHandle,
};

const EXPECTED: &str = include_str!("shots.txt");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Plain,
    Alt,
    Empty,
    Currency,
}

struct Shot {
    file: String,
    kind: Kind,
    /// The client inside the image, pixels.
    client: PixelRect,
    /// Each tooltip's box, fractions of the client.
    boxes: Vec<[f64; 4]>,
}

impl Shot {
    /// The item copy's file: the image's name with `.txt`.
    fn copy_file(&self) -> String {
        format!("{}.txt", self.file.trim_end_matches(".png"))
    }

    /// An equipment shot: a hovered piece of gear, plain or Alt held.
    fn is_equipment(&self) -> bool {
        matches!(self.kind, Kind::Plain | Kind::Alt)
    }

    /// The hand-measured boxes in client pixels.
    fn measured(&self) -> Vec<PixelRect> {
        let (w, h) = (self.client.width() as f64, self.client.height() as f64);
        self.boxes
            .iter()
            .map(|b| {
                PixelRect::new(
                    (b[0] * w).round() as i32,
                    (b[1] * h).round() as i32,
                    (b[2] * w).round() as i32,
                    (b[3] * h).round() as i32,
                )
            })
            .collect()
    }
}

fn shots() -> Vec<Shot> {
    EXPECTED
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let kind = match words[1] {
                "plain" => Kind::Plain,
                "alt" => Kind::Alt,
                "empty" => Kind::Empty,
                "currency" => Kind::Currency,
                other => panic!("tests/shots.txt: unknown kind {other}"),
            };
            let n: Vec<f64> = words[2..]
                .iter()
                .map(|w| w.parse().expect("tests/shots.txt: a number"))
                .collect();
            assert!(n.len() >= 4 && (n.len() - 4).is_multiple_of(4), "{line}");
            Shot {
                file: words[0].to_string(),
                kind,
                client: PixelRect::new(n[0] as i32, n[1] as i32, n[2] as i32, n[3] as i32),
                boxes: n[4..].chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect(),
            }
        })
        .collect()
}

/// The folder `CH_TOOLTIP_SHOTS` names. These tests run only when asked
/// for, so an unset folder is a failure, never a skip.
fn folder() -> PathBuf {
    let dir = std::env::var_os("CH_TOOLTIP_SHOTS")
        .expect("set CH_TOOLTIP_SHOTS to the folder of the owner's tooltip screenshots");
    PathBuf::from(dir)
}

/// The shot's client, decoded.
fn client_image(shot: &Shot) -> Image {
    let path = folder().join(&shot.file);
    let image = qt_capture::decode_jpeg_file(&path)
        .unwrap_or_else(|e| panic!("{}: {}", shot.file, e.message));
    crop(&image, shot.client)
}

fn crop(image: &Image, rect: PixelRect) -> Image {
    assert!(
        rect.right as u32 <= image.width && rect.bottom as u32 <= image.height,
        "the client {rect:?} lies outside the {}x{} image",
        image.width,
        image.height
    );
    let (w, h) = (rect.width() as u32, rect.height() as u32);
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    for y in rect.top..rect.bottom {
        let start = (y as usize * image.width as usize + rect.left as usize) * 4;
        bgra.extend_from_slice(&image.bgra[start..start + w as usize * 4]);
    }
    Image {
        width: w,
        height: h,
        bgra,
    }
}

/// The item the shot's copy describes.
fn copy_item(shot: &Shot) -> Item {
    let path = folder().join(shot.copy_file());
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", shot.copy_file()));
    ch_engine::ch_item::parse(&text)
        .unwrap_or_else(|e| panic!("{}: the copy does not parse: {e:?}", shot.copy_file()))
}

/// The read calls over one shot: its client as the copy, no overlay, and
/// Windows' OCR.
struct ShotCalls {
    image: Image,
    ocr: WindowsBackend,
}

impl ReadCalls for ShotCalls {
    fn capture(&mut self, _window: WindowHandle, _area: PixelRect) -> Result<Image, BackendError> {
        Ok(self.image.clone())
    }

    fn overlay(&mut self) -> Result<Option<OverlayState>, BackendError> {
        Ok(None)
    }

    fn ocr(&mut self, image: &Image) -> Result<Vec<PixelLine>, BackendError> {
        ScreenBackend::ocr(&mut self.ocr, image)
    }
}

/// One shot read as the watch reads the game.
fn read(shot: &Shot) -> TooltipRead {
    read_image(client_image(shot), &shot.file)
}

fn read_image(image: Image, file: &str) -> TooltipRead {
    let client = PixelRect::new(0, 0, image.width as i32, image.height as i32);
    let mut calls = ShotCalls {
        image,
        ocr: WindowsBackend::new(None),
    };
    Reader::new()
        .read(&mut calls, WindowHandle(0), client)
        .unwrap_or_else(|e| panic!("{file}: {}", e.message))
}

/// A line's words with its numbers, signs and ranges taken out.
fn words(line: &str) -> String {
    let stripped = common::strip_ranges(line);
    let letters: String = stripped
        .chars()
        .map(|c| if c.is_ascii_digit() { ' ' } else { c })
        .collect();
    normalize(&letters)
}

fn alike(a: &str, b: &str) -> bool {
    !a.is_empty() && fuzzy_score(a, b).min(fuzzy_score(b, a)) >= 0.85
}

#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn shots_folder_holds_the_set() {
    let dir = folder();
    let mut missing = Vec::new();
    for shot in shots() {
        if !dir.join(&shot.file).is_file() {
            missing.push(shot.file.clone());
        }
        if shot.kind != Kind::Empty && !dir.join(shot.copy_file()).is_file() {
            missing.push(shot.copy_file());
        }
    }
    assert!(
        missing.is_empty(),
        "missing from {}: {missing:?}",
        dir.display()
    );
    assert_eq!(shots().len(), 21);
}

/// The positive control: OCR of each whole equipment shot, no locator,
/// reads at least half of its copy's explicit modifier lines. If it does
/// not, nothing the locator or the matcher does with OCR can be trusted.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn whole_image_ocr_reads_the_copied_mod_lines() {
    let mut backend = WindowsBackend::new(None);
    let mut short = Vec::new();
    for shot in shots().iter().filter(|s| s.is_equipment()) {
        let item = copy_item(shot);
        let want: Vec<String> = item
            .modifiers
            .iter()
            .filter(|m| matches!(m.kind, ModKind::Prefix | ModKind::Suffix) && !m.unrevealed)
            .flat_map(|m| m.lines.iter().map(|l| words(&l.text)))
            .collect();
        let lines = ScreenBackend::ocr(&mut backend, &client_image(shot))
            .unwrap_or_else(|e| panic!("{}: {}", shot.file, e.message));
        let read: Vec<String> = lines.iter().map(|l| words(&l.text)).collect();
        let found = want
            .iter()
            .filter(|w| read.iter().any(|r| alike(w, r)))
            .count();
        println!("{}: {found} of {} modifier lines", shot.file, want.len());
        if found * 2 < want.len() {
            short.push(format!("{} ({found} of {})", shot.file, want.len()));
        }
    }
    assert!(short.is_empty(), "OCR read under half of: {short:?}");
}

#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn shot_tooltip_boxes_match_the_measured_ones() {
    let mut wrong = Vec::new();
    for shot in shots() {
        let image = client_image(&shot);
        let found = locate(&image);
        let measured = shot.measured();
        // An edge within a hundredth of the client; the bottom may run on
        // below a tooltip over a dark scene, never stop short of it.
        let (sx, sy) = (shot.client.width() / 100, shot.client.height() / 100);
        let near = |a: i32, b: i32, slack: i32| (a - b).abs() <= slack;
        let matches = |f: &PixelRect, m: &PixelRect| {
            near(f.left, m.left, sx)
                && near(f.top, m.top, sy)
                && near(f.right, m.right, sx)
                && f.bottom >= m.bottom - sy
        };
        let all_found = measured
            .iter()
            .all(|m| found.iter().any(|f| matches(&f.rect, m)));
        if found.len() != measured.len() || !all_found {
            let got: Vec<PixelRect> = found.iter().map(|f| f.rect).collect();
            wrong.push(format!(
                "{}: found {got:?}, measured {measured:?}",
                shot.file
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The equipment shots that do not read as their copy with nothing told of the
/// step, and why: an Alt form with values lost, a modifier the data lacks, and
/// the items whose modifier is unrevealed.
const REFUSED: [(&str, Unreadable); 5] = [
    (
        "04-rare-gloves-rune-stash-alt.png",
        Unreadable::UnaccountedLine,
    ),
    (
        "07-rare-quarterstaff-plain.png",
        Unreadable::UnknownModifier,
    ),
    (
        "09-rare-gloves-desecrated-plain.png",
        Unreadable::NotEstablished,
    ),
    (
        "09-rare-gloves-desecrated-alt.png",
        Unreadable::NotEstablished,
    ),
    (
        "30-rare-helmet-unrevealed-plain.png",
        Unreadable::NotEstablished,
    ),
];

/// The target: every shot's read equals its copy (rarity, base, and the
/// explicit ids and tiers `ch_data::join` gives the copy) or is unreadable,
/// never a different item; and at least three quarters of the plain-form
/// equipment shots equal it. Which ones do not, and why, is [`REFUSED`].
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn shots_read_the_copied_mods_or_say_unreadable() {
    let mut wrong = Vec::new();
    let (mut plain, mut plain_equal) = (0, 0);
    for shot in shots().iter().filter(|s| s.is_equipment()) {
        let kind = classify(&read(shot), &copy_item(shot));
        println!("{}: {}", shot.file, describe(&kind));
        let refused = REFUSED.iter().find(|(file, _)| *file == shot.file);
        let want = refused.map_or(ReadKind::Unchanged, |(_, why)| ReadKind::Unreadable(*why));
        if kind != want {
            wrong.push(format!("{}: not {}", shot.file, describe(&want)));
        }
        match kind {
            ReadKind::Unchanged => {
                if shot.kind == Kind::Plain {
                    plain_equal += 1;
                }
            }
            ReadKind::Unreadable(_) => {}
            other => wrong.push(format!("{}: {}", shot.file, describe(&other))),
        }
        if shot.kind == Kind::Plain {
            plain += 1;
        }
    }
    println!("plain-form equipment shots equal to their copy: {plain_equal} of {plain}");
    assert!(wrong.is_empty(), "not read as expected: {wrong:?}");
    assert!(
        plain_equal * 4 >= plain * 3,
        "only {plain_equal} of {plain} plain-form equipment shots read as their copy"
    );
}

/// The rare belt Live 1 hovered (2026-10-29), which the watch called
/// unreadable (a line not accounted for): its plain tooltip, with the app's
/// overlay drawn at the top centre of the shot, reads as its own copy.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn the_belt_shot_reads_unchanged() {
    let all = shots();
    let shot = all
        .iter()
        .find(|s| s.file == "13-belt-plain.png")
        .expect("tests/shots.txt lists 13-belt-plain.png");
    let kind = classify(&read(shot), &copy_item(shot));
    // Compared without `assert_eq!`, whose message would print a changed
    // read's item text.
    assert!(
        kind == ReadKind::Unchanged,
        "{}: {}",
        shot.file,
        describe(&kind)
    );
}

/// The listed shot of this file, its read and its copy.
fn read_with_copy(file: &str) -> (TooltipRead, Item) {
    let all = shots();
    let shot = all
        .iter()
        .find(|s| s.file == file)
        .unwrap_or_else(|| panic!("tests/shots.txt lists no {file}"));
    (read(shot), copy_item(shot))
}

/// `read` against `item` at a step that does this with an unrevealed
/// modifier.
fn at_step(read: &TooltipRead, item: &Item, unrevealed: UnrevealedChange) -> ReadKind {
    let step = StepChange {
        unrevealed,
        ..StepChange::default()
    };
    classify_step(read, item, step)
}

/// The kind is a change to an item with `copy`'s key. Without `assert_eq!`,
/// whose message would print the read item's text.
fn assert_changed_to(kind: &ReadKind, copy: &Item, what: &str) {
    let key = item_key(copy);
    assert!(key.is_some(), "{what}: the copy has no key");
    let same = matches!(kind, ReadKind::Changed(item) if item_key(item) == key);
    assert!(same, "{what}: {}", describe(kind));
}

fn assert_kind(kind: &ReadKind, want: &ReadKind, what: &str) {
    assert!(kind == want, "{what}: {}", describe(kind));
}

/// The owner's helmet after its reveal (2026-12-27), which the watch refused
/// as cut: its tooltip lies whole over the dark inventory, and OCR reads the
/// class line short. It reads as its own copy, and as the reveal's change on
/// the item that waited for it.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn the_revealed_helmet_shot_reads_as_its_copy() {
    let (read, copy) = read_with_copy("28-rare-helmet-revealed-plain.png");
    assert_kind(&classify(&read, &copy), &ReadKind::Unchanged, "the copy");

    let mut waiting = copy.clone();
    let mut desecrated = waiting.modifiers.iter_mut().filter(|m| m.desecrated);
    let revealed = desecrated.next().expect("the desecrated prefix");
    assert!(revealed.kind == ModKind::Prefix && desecrated.next().is_none());
    revealed.unrevealed = true;
    revealed.affix_name = None;
    revealed.tier = None;
    revealed.lines.clear();
    let after = at_step(&read, &waiting, UnrevealedChange::Reveals);
    assert_changed_to(&after, &copy, "after the reveal");
    // At any other step the waiting item is not read.
    assert_kind(
        &classify(&read, &waiting),
        &ReadKind::Unreadable(Unreadable::NotEstablished),
        "no reveal",
    );
}

/// The gloves with an unrevealed prefix (2026-10-29), whose own line OCR
/// reads nothing of: against the gloves before the bone they read as the
/// change to their copy, and at the reveal as unchanged.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn the_unrevealed_gloves_shot_reads_after_the_bone() {
    let (read, copy) = read_with_copy("09-rare-gloves-desecrated-plain.png");
    let mut before = copy.clone();
    before.modifiers.retain(|m| !m.unrevealed);
    assert_eq!(before.modifiers.len() + 1, copy.modifiers.len());
    let refused = ReadKind::Unreadable(Unreadable::NotEstablished);
    let bone =
        |read: &TooltipRead, item: &Item, omen| at_step(read, item, UnrevealedChange::Leaves(omen));
    assert_changed_to(&bone(&read, &before, Some(Side::Prefix)), &copy, "omen");
    // Their three suffixes leave room on the prefixes alone: no omen is
    // needed to tell the side, and one that names the suffixes is not
    // believed.
    assert_eq!(before.suffix_count(), 3);
    assert_changed_to(&bone(&read, &before, None), &copy, "one side with room");
    assert_kind(&bone(&read, &before, Some(Side::Suffix)), &refused, "full");
    assert_kind(&classify(&read, &before), &refused, "no bone");
    let reveal = at_step(&read, &copy, UnrevealedChange::Reveals);
    assert_kind(&reveal, &ReadKind::Unchanged, "at the reveal");

    // The same read and gloves without one suffix: both sides have room, so
    // only the omen tells the side.
    let at = before
        .modifiers
        .iter()
        .rposition(|m| m.kind == ModKind::Suffix)
        .expect("a suffix");
    let line = words(&before.modifiers.remove(at).lines[0].text);
    let mut copy = copy;
    copy.modifiers.remove(at);
    let TooltipRead::Boxes(mut boxes) = read else {
        panic!("no tooltip");
    };
    assert_eq!(boxes.len(), 1);
    let lines = boxes[0].lines.len();
    boxes[0].lines.retain(|l| !alike(&line, &words(&l.text)));
    assert_eq!(boxes[0].lines.len() + 1, lines);
    let read = TooltipRead::Boxes(boxes);
    assert_changed_to(
        &bone(&read, &before, Some(Side::Prefix)),
        &copy,
        "both, omen",
    );
    assert_kind(&bone(&read, &before, None), &refused, "both, no omen");
}

/// The copies of Live 3's helmet (2026-12-27; the watch refused its hovers now
/// and then): `before` of shot 29, `waiting` of 30, `after` of 31 and 32.
struct Helmet {
    before: Item,
    waiting: Item,
    after: Item,
}

impl Helmet {
    fn new() -> Helmet {
        let all = shots();
        let copy = |number: &str| {
            let shot = all.iter().find(|s| s.file.starts_with(number));
            copy_item(shot.unwrap_or_else(|| panic!("tests/shots.txt lists no shot {number}")))
        };
        let helmet = Helmet {
            before: copy("29"),
            waiting: copy("30"),
            after: copy("32"),
        };
        assert_eq!(item_key(&copy("31")), item_key(&helmet.after));
        assert_eq!(
            helmet.before.modifiers.len() + 1,
            helmet.waiting.modifiers.len()
        );
        helmet
    }

    /// What is wrong with this read of the helmet shot `number` at the step it
    /// was hovered at, if anything.
    fn wrong(&self, number: &str, read: &TooltipRead) -> Option<String> {
        let bone = UnrevealedChange::Leaves(Some(Side::Prefix));
        let reveals = UnrevealedChange::Reveals;
        // The item before the step, the step, and the copy the read changes
        // it to; none when it is unchanged.
        let nothing = UnrevealedChange::Nothing;
        let (before, waiting, after) = (&self.before, &self.waiting, &self.after);
        let steps = match number {
            "29" => [(before, nothing, None), (before, bone, None)],
            "30" => [(before, bone, Some(waiting)), (waiting, reveals, None)],
            _ => [(waiting, reveals, Some(after)), (after, nothing, None)],
        };
        steps.into_iter().find_map(|(item, step, to)| {
            let kind = at_step(read, item, step);
            let right = match (&kind, to) {
                (ReadKind::Changed(read), Some(copy)) => item_key(read) == item_key(copy),
                (ReadKind::Unchanged, None) => true,
                _ => false,
            };
            (!right).then(|| format!("{number}, {step:?}: {}", describe(&kind)))
        })
    }
}

#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn the_live_3_helmet_shots_read_at_their_steps() {
    let helmet = Helmet::new();
    for number in ["29", "30", "31", "32"] {
        let all = shots();
        let shot = all.iter().find(|s| s.file.starts_with(number)).unwrap();
        assert_eq!(helmet.wrong(number, &read(shot)), None);
    }
}

/// The line under an unrevealed modifier.
const NOTE: &str = "Take this item to the Well of Souls to reveal the Desecrated Modifier";

/// How many of a box's lines are the tooltip's own: up to the last one that is
/// alike a line of the item's copy or a longer piece of one (a description is
/// wrapped), or the note under an unrevealed modifier.
fn own_lines(tip: &TooltipBox, shot: &Shot) -> usize {
    let copy = std::fs::read_to_string(folder().join(shot.copy_file())).expect("the copy");
    let own: Vec<String> = copy.lines().chain([NOTE]).map(words).collect();
    let last = tip.lines.iter().rposition(|l| {
        let line = words(&l.text);
        let piece = |o: &String| line.len() >= 8 && fuzzy_score(&line, o) >= 0.85;
        own.iter().any(|o| alike(o, &line) || piece(o))
    });
    last.expect("a line of the item") + 1
}

/// The steps of a craft, by what they add and remove, whether their currency is
/// an essence or an alloy, and what they do with an unrevealed modifier.
fn steps() -> Vec<StepChange> {
    let bounds = [(1, 0), (0, 1), (1, 1), (0, 0)];
    let most = bounds.map(|(adds, removes)| Some(MostChange { adds, removes }));
    let mut steps = vec![StepChange::default()];
    for most in most {
        steps.extend([false, true].map(|essence| StepChange {
            most,
            essence,
            ..StepChange::default()
        }));
    }
    let sides = [None, Some(Side::Prefix), Some(Side::Suffix)];
    steps.extend(sides.map(|side| StepChange {
        unrevealed: UnrevealedChange::Leaves(side),
        ..StepChange::default()
    }));
    steps
}

/// The owner's helmet at Live 4's first step (2026-12-28), which the watch
/// refused as reading more than one way: its Rarity is worded alike as a prefix
/// and as a suffix. It reads as its own copy at every kind of step.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn the_live_4_helmet_reads_before_the_bone() {
    let (read, copy) = read_with_copy("33-rare-helmet-rarity-before-plain.png");
    for step in steps() {
        let kind = classify_step(&read, &copy, step);
        assert_kind(&kind, &ReadKind::Unchanged, &format!("{step:?}"));
    }
    // The control: with the copy's last modifier gone from the item, the same
    // tooltip is not it.
    let mut other = copy.clone();
    other.modifiers.pop();
    let kind = classify(&read, &other);
    assert_changed_to(&kind, &copy, "an item with one modifier less");
}

/// The Alt form shows more and OCR loses more of it: the percentages of the
/// gloves' lines. Such a line is refused at every step, held or not: what it
/// said is not known.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn the_alt_form_loses_its_percentages() {
    let (read, copy) = read_with_copy("04-rare-gloves-rune-stash-alt.png");
    for step in steps() {
        let (kind, detail) = classify_step_detailed(&read, &copy, step);
        let refused = ReadKind::Unreadable(Unreadable::UnaccountedLine);
        assert_kind(&kind, &refused, &format!("{step:?}"));
        let Some(RefusalDetail::Line {
            words,
            numbers,
            alt,
            ..
        }) = detail
        else {
            panic!("{step:?}: no line named");
        };
        assert!(
            words > 0 && numbers == 0 && alt,
            "{words} words, {numbers} numbers"
        );
    }
}

/// The box of a read that shows the shot's item.
fn own_box<'r>(read: &'r TooltipRead, shot: &Shot) -> &'r TooltipBox {
    let TooltipRead::Boxes(boxes) = read else {
        panic!("{}: no tooltip", shot.file);
    };
    let name = words(&copy_item(shot).name_lines[0].text);
    let named = |b: &&TooltipBox| b.name_lines.iter().any(|l| alike(&name, &words(&l.text)));
    let own = boxes.iter().find(named);
    own.unwrap_or_else(|| panic!("{}: no box of the item", shot.file))
}

/// What the matcher tells the scene's text by, on every shot, in pixels at
/// 1440: two lines of one tooltip are at most 24 apart, but for where OCR reads
/// nothing of a line between them, and the scene's text begins far below.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn a_tooltips_lines_stand_as_close_as_measured() {
    // The row of glyphs of an unrevealed modifier: over the note, and among the
    // prefixes with Alt held.
    let unread = [
        ("09-rare-gloves-desecrated-plain.png", 66),
        ("09-rare-gloves-desecrated-alt.png", 52),
        ("30-rare-helmet-unrevealed-plain.png", 66),
    ];
    let mut wrong = Vec::new();
    for shot in shots().iter().filter(|s| s.is_equipment()) {
        let read = read(shot);
        let tip = own_box(&read, shot);
        let gaps: Vec<i32> = (1..tip.lines.len())
            .map(|n| tip.gap_above(n).round() as i32)
            .collect();
        let (inside, below) = gaps.split_at(own_lines(tip, shot) - 1);
        println!("{}: {inside:?}, then {below:?}", shot.file);
        let mut inside = inside.to_vec();
        if let Some((_, gap)) = unread.iter().find(|(file, _)| *file == shot.file) {
            let at = inside.iter().position(|g| (g - gap).abs() <= 1);
            inside.remove(at.unwrap_or_else(|| panic!("{}: no gap of {gap}", shot.file)));
        }
        if inside.iter().any(|g| *g > 24) || below.first().is_some_and(|g| *g < 90) {
            wrong.push(format!("{}: {inside:?}, then {below:?}", shot.file));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// `image` with everything from row `top` down made brighter and darker in
/// slow waves, as a panel's animated ground may: at most by six tenths, one
/// wave 60 to 460 pixels long. `seed` picks the wave.
fn waves_below(image: &Image, top: i32, seed: u64) -> Image {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = |below: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below) as f64
    };
    let length = 60.0 + next(400);
    let start = next(628) / 100.0;
    let depth = next(61) / 100.0;
    let mut out = image.clone();
    let width = image.width as usize;
    for y in top as usize..image.height as usize {
        for x in 0..width {
            let turn = (x + 2 * y) as f64 / length * std::f64::consts::TAU + start;
            let light = 1.0 + depth * turn.sin();
            let at = (y * width + x) * 4;
            for c in &mut out.bgra[at..at + 3] {
                *c = (f64::from(*c) * light).clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// Live 3's flicker (2026-12-27): the same hover read and refused in turn while
/// the ground below the tooltip moved. Each helmet shot whose box runs on over
/// the inventory reads the same however the scene below its last line shines.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn the_live_3_helmet_reads_whatever_shines_below_it() {
    // Among these waves are ones that make OCR read the inventory's gold count
    // and ones that make it read a word in the helmet's icon.
    const SEEDS: std::ops::RangeInclusive<u64> = 41..=60;
    let (helmet, all) = (&Helmet::new(), &shots());
    // How many frames showed the scene's text far below the tooltip, and near.
    let shining = |number: &str| {
        let shot = all.iter().find(|s| s.file.starts_with(number)).unwrap();
        // The columns around the tooltip alone, at the client's full height:
        // the same tooltip in a smaller copy.
        let tip = shot.measured()[0];
        let client = client_image(shot);
        let columns = PixelRect::new(tip.left - 100, 0, tip.right + 100, client.height as i32);
        let image = crop(&client, columns);
        let still = read_image(image.clone(), &shot.file);
        assert_eq!(helmet.wrong(number, &still), None, "untouched");
        let still = own_box(&still, shot);
        let own = own_lines(still, shot);
        let last = still.lines[..own].iter().map(|l| l.bbox.bottom).max();
        let (mut far, mut near) = (0, 0);
        for seed in SEEDS {
            let read = read_image(waves_below(&image, last.unwrap() + 1, seed), &shot.file);
            assert_eq!(helmet.wrong(number, &read), None, "seed {seed}");
            // The control: the same lines, with nothing said of where they
            // stand, are refused when the scene's text is among them.
            let mut flat = own_box(&read, shot).clone();
            let gap = (own < flat.lines.len()).then(|| flat.gap_above(own));
            flat.copy_height = 0;
            let refused = helmet.wrong(number, &TooltipRead::Boxes(vec![flat]));
            match gap.filter(|_| refused.is_some()) {
                Some(gap) if gap > 120.0 => far += 1,
                Some(_) => near += 1,
                None => {}
            }
        }
        (far, near)
    };
    let counts = std::thread::scope(|threads| {
        ["29", "30", "32"]
            .map(|number| threads.spawn(move || shining(number)))
            .map(|run| run.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
    });
    println!("frames with the scene's text, far and near, of 29, 30, 32: {counts:?}");
    assert!(counts.iter().all(|(far, _)| *far > 0), "{counts:?}");
    assert!(counts.iter().any(|(_, near)| *near > 0), "{counts:?}");
}

/// The shot with no tooltip finds none; the currency shot is another item
/// to the equipment the guide would be watching.
#[test]
#[ignore = "reads the owner's screenshots: set CH_TOOLTIP_SHOTS"]
fn shots_without_a_tooltip_find_none() {
    let all = shots();
    let amulet = all
        .iter()
        .find(|s| s.kind == Kind::Plain)
        .map(copy_item)
        .expect("a plain shot");
    for shot in &all {
        match shot.kind {
            Kind::Empty => {
                assert!(locate(&client_image(shot)).is_empty(), "{}", shot.file);
                assert_eq!(read(shot), TooltipRead::NoTooltip, "{}", shot.file);
            }
            Kind::Currency => {
                let kind = classify(&read(shot), &amulet);
                assert_eq!(kind, ReadKind::AnotherItem, "{}", shot.file);
            }
            Kind::Plain | Kind::Alt => {}
        }
    }
}

/// A read kind in words, with an unreadable read's reason: never a line's
/// text.
fn describe(kind: &ReadKind) -> String {
    match kind {
        ReadKind::Unreadable(why) => format!("unreadable ({})", why.as_str()),
        other => other.state().to_string(),
    }
}
