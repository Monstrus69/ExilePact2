//! The locator and the reader, over synthetic images: a noisy scene with a
//! tooltip drawn on it as the owner's screenshots show one, and fake read
//! calls that count what the reader asks for. No image file is read or
//! written; `tests/shots.rs` reads the screenshots themselves.

mod common;

use ch_engine::ch_item::Rarity;
use ch_watch::{locate, ReadCounts, Reader, TooltipRead};
use common::{draw_tooltip, fill, header_bottom, noisy_scene, plain_image, FakeCalls, PANEL};
use qt_screen::{OverlayState, PixelLine, PixelRect, WindowHandle};

const GAME: WindowHandle = WindowHandle(0x1234);

fn near(a: i32, b: i32, slack: i32) -> bool {
    (a - b).abs() <= slack
}

fn assert_box_near(found: PixelRect, drawn: PixelRect) {
    assert!(
        near(found.left, drawn.left, 3)
            && near(found.top, drawn.top, 3)
            && near(found.right, drawn.right, 3)
            && near(found.bottom, drawn.bottom, 3),
        "found {found:?}, drawn {drawn:?}"
    );
}

#[test]
fn locator_finds_a_synthetic_tooltip() {
    let mut image = noisy_scene(1280, 720, 7);
    let rare = PixelRect::new(420, 140, 780, 470);
    draw_tooltip(&mut image, rare, &Rarity::Rare, 8, 0);
    let found = locate(&image);
    assert_eq!(found.len(), 1, "{found:?}");
    let tip = &found[0];
    assert_box_near(tip.rect, rare);
    assert_eq!(tip.rarity, Some(Rarity::Rare));
    assert!(!tip.touches_edge);
    assert_eq!(
        tip.header_bottom,
        header_bottom(&Rarity::Rare, rare.top, 720),
        "{tip:?}"
    );

    // A magic tooltip and a normal one side by side: two boxes, each with
    // its own colour.
    let mut image = noisy_scene(1280, 720, 11);
    let magic = PixelRect::new(100, 200, 400, 420);
    let normal = PixelRect::new(700, 260, 980, 460);
    draw_tooltip(&mut image, magic, &Rarity::Magic, 6, 0);
    draw_tooltip(&mut image, normal, &Rarity::Normal, 5, 0);
    let mut found = locate(&image);
    found.sort_by_key(|f| f.rect.left);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_box_near(found[0].rect, magic);
    assert_eq!(found[0].rarity, Some(Rarity::Magic));
    assert_box_near(found[1].rect, normal);
    assert_eq!(found[1].rarity, Some(Rarity::Normal));

    // One flush against the copy's top and left edges, as in the shots, is
    // whole. One whose body runs off the bottom is found and marked cut.
    let mut image = noisy_scene(1280, 720, 13);
    let flush = PixelRect::new(0, 0, 330, 260);
    let cut = PixelRect::new(700, 450, 1000, 760);
    draw_tooltip(&mut image, flush, &Rarity::Rare, 8, 0);
    draw_tooltip(&mut image, cut, &Rarity::Magic, 20, 0);
    let found = locate(&image);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_box_near(found[0].rect, flush);
    assert!(!found[0].touches_edge);
    assert_eq!(found[1].rect.bottom, 720, "{found:?}");
    assert!(found[1].touches_edge);
}

/// A copy `w` x `h` with a rare tooltip at `rect` and, below it, a scene as
/// dark as the tooltip's own body down to the copy's bottom.
fn over_a_dark_scene(w: u32, h: u32, rect: PixelRect) -> qt_screen::Image {
    let mut image = noisy_scene(w, h, 17);
    draw_tooltip(&mut image, rect, &Rarity::Rare, 8, 0);
    let below = PixelRect::new(rect.left, rect.bottom, rect.right, h as i32);
    fill(&mut image, below, PANEL);
    image
}

/// Whether the reader calls the one tooltip of `image` cut, when OCR reads
/// two name lines and body lines whose bottoms end `above` the copy's bottom.
fn is_cut(image: &qt_screen::Image, above: &[i32]) -> bool {
    let found = locate(image);
    assert_eq!(found.len(), 1, "{found:?}");
    let tip = found[0].rect;
    // To the locator it always looks cut.
    assert!(found[0].touches_edge && tip.bottom == image.height as i32);
    let middle = tip.width() / 2;
    let line = |text: &str, top: i32| {
        PixelLine::new(
            text,
            PixelRect::new(middle - 60, top, middle + 60, top + 10),
        )
    };
    let mut calls = FakeCalls::new(image.clone());
    calls.ocr_lines = vec![line("Doom Loop", 8), line("Amethyst Ring", 21)];
    calls.ocr_lines.extend(
        above
            .iter()
            .map(|a| line("+95 to maximum Mana", tip.height() - a - 10)),
    );
    let client = PixelRect::new(0, 0, image.width as i32, image.height as i32);
    match Reader::new().read(&mut calls, GAME, client).unwrap() {
        TooltipRead::Boxes(boxes) => {
            assert_eq!(boxes[0].lines.len(), above.len());
            boxes[0].touches_edge
        }
        other => panic!("{other:?}"),
    }
}

/// Where a tooltip's lines end above the copy's bottom, down to its last one at
/// `last`: 12 pixels apart in a copy 720 high, the widest gap the owner's shots
/// have between two read lines (24 at 1440).
fn lines_to(last: i32) -> Vec<i32> {
    let mut above: Vec<i32> = (last..=480).step_by(22).collect();
    above.reverse();
    above
}

#[test]
fn a_tooltip_over_a_dark_scene_is_not_cut() {
    // The dark inventory below it runs the box to the bottom (the owner's
    // helmet, 2026-12-27), but its last line ends far above.
    let image = over_a_dark_scene(1280, 720, PixelRect::new(420, 140, 780, 430));
    assert!(!is_cut(&image, &lines_to(300)));
    // The distance scales with the copy: more than 60 of 720, 70 of 840.
    assert!(!is_cut(&image, &lines_to(61)));
    assert!(is_cut(&image, &lines_to(60)));
    let higher = over_a_dark_scene(1280, 840, PixelRect::new(420, 140, 780, 430));
    assert!(!is_cut(&higher, &lines_to(71)));
    assert!(is_cut(&higher, &lines_to(70)));
    // The scene's own text below it, the gold count 160 further down (320 at
    // 1440) or something right at the edge, says nothing against that.
    for scene in [130, 20, 4] {
        let with_scene = [lines_to(300), vec![scene]].concat();
        assert!(!is_cut(&image, &with_scene), "{scene}");
    }
    // Nor when the tooltip's last line is near the edge, by the same distance.
    assert!(!is_cut(&image, &[lines_to(75), vec![4]].concat()));
    assert!(is_cut(&image, &[lines_to(74), vec![4]].concat()));
}

#[test]
fn a_tooltip_whose_lines_reach_the_bottom_edge_stays_cut() {
    // One that does run off the bottom: its lines go on to the edge, or end
    // at a gap as wide as a tooltip has (66 of 1440).
    let mut image = noisy_scene(1280, 720, 13);
    let rect = PixelRect::new(700, 150, 1000, 760);
    draw_tooltip(&mut image, rect, &Rarity::Rare, 40, 0);
    assert!(is_cut(&image, &lines_to(4)));
    assert!(is_cut(&image, &lines_to(33)));
    // With such a gap inside it, where a row was not read.
    assert!(is_cut(&image, &[lines_to(80), vec![37, 15]].concat()));
    // Whole over a dark scene, with text of the scene below it near the
    // bottom and no far gap: not told apart, so still cut.
    let dark = over_a_dark_scene(1280, 720, PixelRect::new(420, 140, 780, 430));
    assert!(is_cut(&dark, &[lines_to(90), vec![54, 20]].concat()));
    // Nothing read below the name lines says nothing of where it ends.
    assert!(is_cut(&dark, &[]));
}

#[test]
fn locator_finds_nothing_on_a_plain_scene() {
    assert!(locate(&noisy_scene(1280, 720, 3)).is_empty());
    assert!(locate(&plain_image(640, 360, [90, 90, 90])).is_empty());
    assert!(locate(&plain_image(640, 360, [0, 0, 0])).is_empty());
    // A dark area of the scene with no header band is not a tooltip.
    let mut image = noisy_scene(1280, 720, 5);
    fill(&mut image, PixelRect::new(300, 200, 800, 520), PANEL);
    assert!(locate(&image).is_empty());
    // Nor is a lone coloured strip.
    let mut image = noisy_scene(1280, 720, 9);
    fill(&mut image, PixelRect::new(300, 200, 800, 240), [20, 45, 60]);
    assert!(locate(&image).is_empty());
}

/// A client rect offset on the screen, and a scene the size of it with a
/// rare tooltip at `TIP` (client pixels).
const CLIENT: PixelRect = PixelRect::new(100, 50, 1380, 770);
const TIP: PixelRect = PixelRect::new(420, 140, 780, 470);

fn scene(wide: i32) -> qt_screen::Image {
    let mut image = noisy_scene(1280, 720, 21);
    draw_tooltip(&mut image, TIP, &Rarity::Rare, 8, wide);
    image
}

/// What the fake OCR reads of the crop: two name lines in the header band,
/// one modifier line below it (crop pixels).
fn ocr_lines() -> Vec<PixelLine> {
    vec![
        PixelLine::new("Doom Loop", PixelRect::new(120, 10, 240, 22)),
        PixelLine::new("Amethyst Ring", PixelRect::new(110, 28, 250, 40)),
        PixelLine::new("+95 to maximum Mana", PixelRect::new(80, 80, 280, 92)),
    ]
}

#[test]
fn reader_reports_a_box_under_the_overlay_as_covered() {
    let mut calls = FakeCalls::new(scene(0));
    calls.ocr_lines = ocr_lines();
    // The overlay, in screen pixels, over the tooltip's top-right corner.
    let over_tip = PixelRect::new(
        CLIENT.left + TIP.right - 40,
        CLIENT.top + TIP.top - 30,
        CLIENT.left + TIP.right + 200,
        CLIENT.top + TIP.top + 30,
    );
    calls.overlay = Some(OverlayState {
        rect: over_tip,
        visible: true,
    });
    let mut reader = Reader::new();
    let read = reader.read(&mut calls, GAME, CLIENT).unwrap();
    assert_eq!(read, TooltipRead::Covered);
    assert_eq!(calls.ocr_calls, 0, "a covered box is never read in part");
    assert_eq!(calls.areas, [CLIENT]);

    // Hidden, the same overlay covers nothing.
    calls.overlay = Some(OverlayState {
        rect: over_tip,
        visible: false,
    });
    let read = reader.read(&mut calls, GAME, CLIENT).unwrap();
    let TooltipRead::Boxes(boxes) = read else {
        panic!("{read:?}");
    };
    assert_eq!(boxes.len(), 1);
    let tip = &boxes[0];
    assert!(near(tip.rect.left, TIP.left, 3) && near(tip.rect.top, TIP.top, 3));
    assert_eq!(tip.rarity, Some(Rarity::Rare));
    let names: Vec<&str> = tip.name_lines.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(names, ["Doom Loop", "Amethyst Ring"]);
    assert_eq!(tip.lines.len(), 1);
    assert_eq!(tip.copy_height, 720);
    // Boxes are in client pixels.
    assert_eq!(tip.lines[0].bbox.left, tip.rect.left + 80);
    assert_eq!(tip.lines[0].bbox.top, tip.rect.top + 80);

    // Shown elsewhere, it covers nothing either.
    calls.overlay = Some(OverlayState {
        rect: PixelRect::new(CLIENT.left, CLIENT.top, CLIENT.left + 200, CLIENT.top + 60),
        visible: true,
    });
    assert!(matches!(
        reader.read(&mut calls, GAME, CLIENT).unwrap(),
        TooltipRead::Boxes(_)
    ));
}

#[test]
fn a_failed_ocr_call_is_not_counted_as_a_read() {
    let mut calls = FakeCalls::new(scene(0));
    calls.ocr_lines = ocr_lines();
    calls.ocr_fails = true;
    let mut reader = Reader::new();
    for _ in 0..3 {
        assert!(reader.read(&mut calls, GAME, CLIENT).is_err());
    }
    assert_eq!(calls.ocr_calls, 3, "each failed crop is tried again");
    assert_eq!(
        reader.take_counts(),
        ReadCounts {
            copies: 3,
            tooltips: 3,
            ocr_reads: 0,
        }
    );

    // The OCR works again: that read is counted.
    calls.ocr_fails = false;
    assert!(matches!(
        reader.read(&mut calls, GAME, CLIENT).unwrap(),
        TooltipRead::Boxes(_)
    ));
    assert_eq!(reader.take_counts().ocr_reads, 1);
}

#[test]
fn an_unchanged_crop_is_ocr_read_once() {
    let mut calls = FakeCalls::new(scene(0));
    calls.ocr_lines = ocr_lines();
    let mut reader = Reader::new();
    let first = reader.read(&mut calls, GAME, CLIENT).unwrap();
    let second = reader.read(&mut calls, GAME, CLIENT).unwrap();
    assert_eq!(calls.ocr_calls, 1);
    assert_eq!(first, second);
    assert!(matches!(first, TooltipRead::Boxes(_)));
    assert_eq!(
        reader.take_counts(),
        ReadCounts {
            copies: 2,
            tooltips: 2,
            ocr_reads: 1,
        }
    );
    assert_eq!(reader.take_counts(), ReadCounts::default());

    // The tooltip's text changes: read again.
    calls.image = scene(12);
    reader.read(&mut calls, GAME, CLIENT).unwrap();
    assert_eq!(calls.ocr_calls, 2);

    // No tooltip, then a black copy: nothing to OCR.
    calls.image = noisy_scene(1280, 720, 21);
    assert_eq!(
        reader.read(&mut calls, GAME, CLIENT).unwrap(),
        TooltipRead::NoTooltip
    );
    calls.image = plain_image(1280, 720, [0, 0, 0]);
    assert_eq!(
        reader.read(&mut calls, GAME, CLIENT).unwrap(),
        TooltipRead::Black
    );
    assert_eq!(calls.ocr_calls, 2);
    // After a read with no tooltip, the same crop is read afresh.
    calls.image = scene(12);
    reader.read(&mut calls, GAME, CLIENT).unwrap();
    assert_eq!(calls.ocr_calls, 3);
}
