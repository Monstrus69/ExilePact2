//! The watch on a scripted reader, a screen that counts its copies and a clock
//! the test moves: what a look costs, when labels come and go, and what the
//! status line says of it.

mod common;

use std::time::{Duration, Instant};

use common::{client, failing, list, lock, prices_on, until, Game, CLIENT, HOUR, LIST, NOW, PANEL};
use eh_app::eh_watch::scripted::SAMPLE_AREAS;
use eh_app::eh_watch::{ListRead, OddRow, PixelRect, Unseen};
use eh_app::view::BLACK_COPIES;
use eh_app::watch::{LOOK_EVERY, MINUTE_EVERY, NO_LOOK_FOR, POINTER_EVERY};
use eh_app::WATCH_STOP_DEADLINE;
use serde_json::json;

const WHOLE: (Unseen, Unseen) = (Unseen::No, Unseen::No);
const THREE: [&str; 3] = ["lx Swift Alloy", "10x Divine Orb", "2x Runic Alloy"];
const THREE_LABELS: [&str; 3] = ["9 Exalted", "Best / 10 Divine", "45 Exalted, few trades"];

const NOT_IN_FRONT: &str = "Waiting for Path of Exile 2 to be in front.";
const FIRST_LOOK: &str = "Looking at the game.";
const READY: &str = "Ready: no list seen. Open one at an Expedition Remnant.";
const READING: &str = "Reading the list.";
const NO_ROWS: &str =
    "! Can't read the list: something like it is open, but no rows were found in it.";
const UNSETTLED: &str =
    "! Can't read the list: 5 seconds of reads, no two alike. Open it again for another try.";

/// The line for a client of this size, when the reader has no place for it.
fn unplaced(size: &str) -> String {
    format!(
        "! Can't look for the list: its place is not known for a game window of {size}. Try \
         another size."
    )
}

fn seconds(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// A place on the screen, from one in the client.
fn at(x: i32, y: i32) -> (i32, i32) {
    (CLIENT.left + x, CLIENT.top + y)
}

// ---------------------------------------------------------------------------
// What a look costs.

#[test]
fn nothing_is_copied_with_another_window_in_front() {
    let mut game = Game::new();
    game.settle(&THREE, WHOLE);
    assert!(game.up());
    assert_ne!(game.spent(), (0, 0, 0), "the control: copies are counted");

    game.world().front = Ok(None);
    game.look();
    assert!(!game.up(), "the labels go with the game");
    assert_eq!(game.status(), NOT_IN_FRONT);
    game.run(seconds(120));
    assert_eq!(game.spent(), (0, 0, 0));

    // Back in front, the list has to be seen anew.
    game.world().front = Ok(Some(client(CLIENT)));
    game.look();
    assert!(!game.up());
    game.look();
    assert_eq!(game.labels(), THREE_LABELS);
}

#[test]
fn nothing_is_copied_with_the_switch_off() {
    let mut game = Game::new();
    game.settle(&THREE, WHOLE);
    assert!(game.up());
    assert_ne!(game.spent(), (0, 0, 0), "the control: copies are counted");

    game.rig.set(json!({ "enabled": false }));
    assert!(!game.up(), "at once, without a look");
    assert_eq!(game.status(), "Off: the app is not looking at the screen.");
    game.run(seconds(120));
    assert_eq!(game.spent(), (0, 0, 0));
    assert_eq!(game.view().last.rows.len(), 3, "the last list stays");

    // On again: what stood there before is not shown before it is seen.
    game.rig.set(json!({ "enabled": true }));
    assert!(!game.up());
    game.look();
    assert!(!game.up());
    game.look();
    assert_eq!(game.labels(), THREE_LABELS);

    // Off and on within one wait: still not shown before it is seen.
    game.rig.set(json!({ "enabled": false }));
    game.rig.set(json!({ "enabled": true }));
    assert!(!game.up());
    game.look();
    assert!(!game.up());
}

/// The switch moves while the OCR works on the read that would have settled the
/// list: what comes of that look counts no more.
#[test]
fn a_look_under_way_when_the_switch_moves_shows_nothing() {
    for on_again in [false, true] {
        let mut game = Game::new();
        game.script.set(|s| s.same = Some(false));
        game.open(&THREE, WHOLE);
        game.look();
        let app = game.rig.app.clone();
        game.world().meanwhile = Some(Box::new(move || {
            app.update_settings(&json!({ "enabled": false })).unwrap();
            if on_again {
                app.update_settings(&json!({ "enabled": true })).unwrap();
            }
        }));
        game.look();
        assert!(!game.up(), "{on_again}");
        assert!(game.world().meanwhile.is_none(), "the control: it was read");
        assert!(lock(&game.rig.shell.window_calls).is_empty(), "{on_again}");
        game.rig.set(json!({ "enabled": true }));
        assert_eq!(game.status(), NOT_IN_FRONT, "{on_again}");
        game.look();
        assert!(!game.up(), "{on_again}");
        game.look();
        assert_eq!(game.labels(), THREE_LABELS);
    }
}

/// Nor does that look take another copy.
#[test]
fn a_look_takes_no_copy_after_the_switch_went_off() {
    for off in [false, true] {
        let mut game = Game::new();
        game.settle(&THREE, WHOLE);
        game.close();
        game.spent();
        if off {
            let app = game.rig.app.clone();
            game.world().meanwhile = Some(Box::new(move || {
                app.update_settings(&json!({ "enabled": false })).unwrap();
            }));
        }
        // A closed list is read once, then looked for by the small area.
        game.look();
        assert_eq!(game.spent(), (usize::from(!off), 1, 1), "{off}");
    }
}

#[test]
fn a_closed_panel_costs_one_small_copy_per_look_and_no_ocr() {
    let mut game = Game::new();
    game.run(MINUTE_EVERY);
    let (small, large, ocr) = game.spent();
    assert_eq!((small, large, ocr), (120, 0, 0), "two looks a second");
    let pixels = SAMPLE_AREAS.small.width() * SAMPLE_AREAS.small.height();
    assert!(pixels * 100 <= CLIENT.width() * CLIENT.height());
}

#[test]
fn a_still_list_is_read_once() {
    let mut game = Game::new();
    game.look();
    game.spent();
    game.open(&THREE, WHOLE);
    game.look();
    assert_eq!(game.spent(), (1, 1, 1));
    assert!(!game.up(), "one read is not enough");
    assert_eq!(game.status(), READING);
    assert!(game.view().last.rows.is_empty(), "nor for the last list");

    // The same picture would read the same: that is the second read.
    game.look();
    assert_eq!(game.spent(), (0, 1, 0));
    assert_eq!(game.labels(), THREE_LABELS);
    assert_eq!(
        game.status(),
        "3 labels beside the list; they step aside for the mouse."
    );
    assert_eq!(
        game.view().last.result.text,
        "Best: 10x Divine Orb, 10 Divine."
    );

    // Up or away, each look copies the list alone, and nothing is read again.
    game.run(seconds(30));
    game.world().pointer = Ok(at(LIST.left, LIST.top));
    game.run(seconds(30));
    assert_eq!(game.spent(), (0, 120, 0));

    // One line about it in the log, with every row's price and value.
    let log = game.rig.log();
    let lines: Vec<&str> = log.lines().filter(|l| l.contains(" list: ")).collect();
    assert_eq!(lines.len(), 1, "{log}");
    assert!(
        lines[0].ends_with(
            "list: rows 1 to 3 of 3 read, all of the list: \
             1x Swift Alloy (9.0000 each, 9.0000 in all, shown as 9 Exalted), \
             runes not named: no tiles; \
             10x Divine Orb (400.0000 each, 4000.0000 in all, shown as 10 Divine), \
             runes not named: no tiles; \
             2x Runic Alloy (22.5000 each, 45.0000 in all, shown as 45 Exalted, few trades), \
             runes not named: no tiles"
        ),
        "{}",
        lines[0]
    );
    // What the OCR read is in no line.
    assert!(!log.contains("lx Swift"), "{log}");
}

/// The log's lines that have this in them, each from there on.
fn logged(game: &Game, what: &str) -> Vec<String> {
    let log = game.rig.log();
    let from = |l: &str| l.find(what).map(|at| l[at..].to_string());
    log.lines().filter_map(from).collect()
}

/// In the app's own words; the labels and the main window say what they did.
#[test]
fn an_unread_row_logs_why_and_never_its_text() {
    let mut game = Game::new();
    let texts = [
        "",
        "Swift Alloy",
        "1x Tattered Banner",
        "1x Storn Rune",
        "1x Greatar Orb of Transmutation",
        "1x Swift Alloy 2",
        "1x L Storm Rune",
        "10x Divine Orb",
    ];
    game.settle(&texts, WHOLE);
    assert_eq!(
        logged(&game, "list: "),
        ["list: rows 1 to 8 of 8 read, all of the list: \
          row 1 did not read (no text); \
          row 2 did not read (no quantity); \
          row 3 did not read (no name near enough); \
          row 4 did not read (two names too close); \
          row 5 did not read (a tier that does not fit); \
          row 6 did not read (a number that does not fit); \
          row 7 did not read (an extra word); \
          10x Divine Orb (400.0000 each, 4000.0000 in all, shown as 10 Divine), \
          runes not named: no tiles"]
    );
    // Nothing of what the OCR read is in the log.
    let log = game.rig.log();
    for read in ["Swift", "Tattered", "Storn", "Greatar", "Transm", " L "] {
        assert!(!log.contains(read), "{read}: {log}");
    }
    let labels = game.labels();
    assert_eq!(labels[0], "7 rows did not read");
    assert_eq!(labels[1..8], ["Can't read this one"; 7]);
}

/// Two reads that differ in a reason alone are alike, as they were before the
/// log said any: no read more, and the labels as soon.
#[test]
fn another_reason_does_not_keep_a_list_from_settling() {
    let mut game = Game::new();
    game.script.set(|s| s.same = Some(false));
    let with = |third: &'static str| [THREE[0], THREE[1], third, "1x Orb of Alchemy"];
    game.open(&with("Runic Alloy"), WHOLE);
    game.look();
    assert!(!game.up());
    game.show(list(&with(""), WHOLE));
    game.look();
    assert!(game.up());
    let lines = logged(&game, "row 3 ");
    assert_eq!(lines.len(), 2, "{lines:?}");
    for (line, why) in lines.iter().zip(["no quantity", "no text"]) {
        let said = format!("row 3 did not read ({why}); 1x Orb");
        assert!(line.starts_with(&said), "{line}");
    }

    // A row that read before stays read, and has no reason.
    game.show(list(&with("2x Runic Alloy"), WHOLE));
    game.look();
    game.show(list(&[THREE[0], "", "", "1x Orb of Alchemy"], WHOLE));
    game.look();
    let lines = logged(&game, "list: ");
    assert_eq!(lines.len(), 4, "{lines:?}");
    assert!(!lines[2].contains("did not read"), "{}", lines[2]);
    // The fourth read says the same but for the runes, which no read named: of
    // the two rows without a text for another reason now.
    let without_runes = |line: &str| -> Vec<String> {
        let row = |row: &str| row.split(", runes not named: ").next().unwrap().to_string();
        line.split("; ").map(row).collect()
    };
    assert_eq!(without_runes(&lines[3]), without_runes(&lines[2]));

    // Scrolled: the reason is the row's own, not that of its place.
    let more = (Unseen::No, Unseen::Yes);
    let mut game = Game::new();
    game.settle(
        &["10x Divine Orb", "1x Swift Alloy", "2x Runic Alloy"],
        more,
    );
    game.settle(
        &["1x Swift Alloy", "2x Runic Alloy", "Swift Alloy", ""],
        (Unseen::Yes, Unseen::No),
    );
    assert_eq!(
        logged(&game, "row 4 "),
        ["row 4 did not read (no quantity); row 5 did not read (no text)"]
    );
}

/// The log says once per list that a row has neither known height; the list
/// reads, and its labels stand, as with any cut row.
#[test]
fn a_row_of_an_unknown_height_is_logged_once() {
    let with_odd = |height: i32, texts: &[&str]| {
        let ListRead::List(mut l) = list(texts, WHOLE) else {
            unreachable!()
        };
        let known = [33, 61];
        l.odd = vec![OddRow { height, known }];
        let last = l.rows.len() - 1;
        (l.rows[last].whole, l.rows[last].text) = (false, None);
        ListRead::List(l)
    };
    let said = |g: &Game| logged(g, "watch: a row ");
    let line = |height: i32| {
        format!(
            "watch: a row of the list is {height} px high and clear of the view's edges; the \
             known heights are 33 and 61 px, so it counts as cut"
        )
    };
    let two = ["10x Divine Orb", "1x Swift Alloy", ""];

    // The control: a list with a cut row and no odd one.
    let mut game = Game::new();
    let ListRead::List(mut cut) = with_odd(47, &two) else {
        unreachable!()
    };
    cut.odd.clear();
    game.settle_on(ListRead::List(cut));
    assert_eq!(said(&game), [""; 0]);
    let without = game.view();

    let mut game = Game::new();
    game.show(with_odd(47, &two));
    game.script.set(|s| s.open = true);
    game.world().small = 200;
    game.look();
    assert_eq!(said(&game), [""; 0], "not before the list settled");
    game.look();
    assert_eq!(said(&game), [line(47)]);
    assert_eq!(game.view(), without, "nothing on the screen says so");

    // Not again while the list is open: still, read again, with the mouse on
    // the row, whose border is wider then.
    game.run(seconds(10));
    game.settle_on(with_odd(47, &["1x Swift Alloy", "2x Runic Alloy", ""]));
    game.settle_on(with_odd(51, &two));
    assert_eq!(said(&game), [line(47)]);
    // Another height is another row.
    game.settle_on(with_odd(80, &two));
    assert_eq!(said(&game), [line(47), line(80)]);

    // Closed and opened, it is another list.
    game.close();
    game.look();
    game.settle_on(with_odd(47, &two));
    assert_eq!(said(&game), [line(47), line(80), line(47)]);
    // So it is after a time without looks.
    game.pass(NO_LOOK_FOR);
    game.look();
    assert_eq!(said(&game).len(), 4);
}

#[test]
fn a_changing_list_is_read_at_most_twice_a_second() {
    let mut game = Game::new();
    game.open(&THREE, WHOLE);
    let rows = [["1x Swift Alloy"], ["2x Swift Alloy"]];
    let start = game.clock();
    let mut k = 0;
    while game.clock() < start + seconds(10) {
        let wait = game.tick();
        game.pass(wait);
        k += 1;
        game.show(list(&rows[k % 2], WHOLE));
    }
    let (small, large, ocr) = game.spent();
    assert_eq!((small, large, ocr), (1, 20, 20));
    assert!(!game.up());
    assert_eq!(game.status(), UNSETTLED);

    // The next two alike take the line away.
    game.look();
    game.look();
    assert!(game.up());
    assert!(game.status().starts_with("1 label "));
}

#[test]
fn a_lookalike_panel_is_read_once() {
    let mut game = Game::new();
    for nothing in [ListRead::NoList, list(&[], WHOLE)] {
        game.close();
        game.look();
        assert_eq!(game.status(), READY);
        game.spent();

        game.open(&[], WHOLE);
        game.script.set(|s| s.list = nothing);
        game.look();
        assert_eq!(game.spent(), (1, 1, 1));
        assert_eq!(
            game.status(),
            READING,
            "one look may find the panel half drawn"
        );
        // The second look sees the same nothing; from then on the small area
        // alone is looked at.
        game.look();
        assert_eq!(game.spent(), (1, 1, 0));
        assert_eq!(game.status(), NO_ROWS);
        game.run(seconds(60));
        assert_eq!(game.spent(), (120, 0, 0));

        // Another small area is worth another copy of the list, and that one is
        // read when it shows something else.
        game.world().small += 1;
        game.look();
        assert_eq!(game.spent(), (1, 1, 0));
        let mut w = game.world();
        (w.small, w.list) = (w.small + 1, w.list + 1);
        drop(w);
        game.look();
        assert_eq!(game.spent(), (1, 1, 1));
        assert_eq!(game.status(), NO_ROWS);
    }
    // The line goes with the panel.
    game.close();
    game.look();
    assert_eq!(game.status(), READY);
}

/// The first look fell into the moment the panel was drawn: its small area was
/// there already, its rows were not.
#[test]
fn a_panel_seen_before_its_rows_is_read_again() {
    let mut game = Game::new();
    game.open(&[], WHOLE);
    game.look();
    game.show(list(&THREE, WHOLE));
    game.look();
    assert_eq!(game.status(), READING);
    game.look();
    assert_eq!(game.labels(), THREE_LABELS);
}

#[test]
fn the_minute_line_counts_copies_reads_and_cpu_time() {
    let mut game = Game::new();
    let minutes = |game: &Game| -> Vec<String> {
        let log = game.rig.log();
        let lines = log.lines().filter_map(|l| l.split_once("watch: minute: "));
        lines.map(|(_, line)| line.to_string()).collect()
    };
    game.run(seconds(30));
    game.settle(&THREE, WHOLE);
    game.world().cpu = Ok(Duration::from_millis(47));
    game.run(seconds(30));
    // 60 looks for a list, the one that found it, and the list's own.
    assert_eq!(
        minutes(&game),
        [
            "60 s, 120 looks, 61 small copies of 48800 px, 60 list copies of 3600000 px, \
          1 reads with 1 OCR calls, 0.047 s of CPU time on the watch's own thread"
        ]
    );

    // The switch ends a minute early, and the time it is off has a line of its
    // own that says nothing was done, once.
    game.world().cpu = failing("GetThreadTimes");
    game.rig.set(json!({ "enabled": false }));
    game.run(seconds(300));
    let lines = minutes(&game);
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(
        lines[1].starts_with("1 s, 2 looks, 0 small copies of 0 px, 2 list "),
        "{lines:?}"
    );
    assert!(lines[1].ends_with("CPU time not known, GetThreadTimes failed: a test"));
    assert!(
        lines[2].starts_with(
            "60 s, 0 looks, 0 small copies of 0 px, 0 list copies of 0 px, 0 reads with 0 OCR calls"
        ),
        "{lines:?}"
    );
}

// ---------------------------------------------------------------------------
// When labels come and go.

#[test]
fn labels_go_on_the_first_look_that_shows_another_list() {
    let mut game = Game::new();
    game.settle(&THREE, WHOLE);
    assert!(game.up());

    // Another list: gone at that look, and back when it was read twice alike.
    game.open(&["1x Orb of Alchemy", "1x Swift Alloy"], WHOLE);
    game.look();
    assert!(!game.up());
    let status = game.status();
    assert!(
        status.starts_with("3 labels "),
        "the count stays meanwhile: {status}"
    );
    assert_eq!(game.view().last.rows.len(), 3, "and so does the last list");
    game.look();
    assert_eq!(game.labels(), ["0.4 Exalted", "Best / 9 Exalted"]);
    assert_eq!(game.view().last.rows.len(), 2);

    // They are gone before the read, which takes a while, begins.
    game.open(&THREE, WHOLE);
    game.world().reading = failing("RecognizeAsync");
    lock(&game.rig.shell.window_calls).clear();
    game.look();
    assert_eq!(*lock(&game.rig.shell.window_calls), ["hide"]);
    game.world().reading = Ok(());

    // None: gone at that look, and the app is ready for the next.
    game.look();
    game.look();
    assert!(game.up());
    game.close();
    game.look();
    assert!(!game.up());
    assert_eq!(game.status(), READY);
    assert_eq!(game.view().last.rows.len(), 3, "the last list stays");
}

#[test]
fn only_whole_rows_get_a_label() {
    let mut game = Game::new();
    let ListRead::List(mut cut) = list(&["1x Swift Alloy", THREE[1], THREE[2]], WHOLE) else {
        unreachable!()
    };
    // Its text reads as it is, so only its box tells that it is cut.
    cut.rows[0].whole = false;
    game.open(&THREE, WHOLE);
    game.show(ListRead::List(cut.clone()));
    game.look();
    game.look();
    let rows = game.labels();
    assert_eq!(
        rows,
        [
            "More rows: scroll the list",
            "Highest known / 10 Divine",
            "45 Exalted, few trades"
        ],
        "a cut row is one the app has not read"
    );
    assert!(game.status().starts_with("2 labels "));
    // Each label is level with its row, right of the panel.
    let labels = game.view().labels.unwrap();
    for (item, row) in labels.items[1..].iter().zip(&cut.rows[1..]) {
        let middle = item.top + item.notch.unwrap().at;
        let on_screen = labels.window.top + i32::try_from(middle).unwrap();
        assert_eq!(on_screen, CLIENT.top + (row.rect.top + row.rect.bottom) / 2);
        let left = labels.window.left + i32::try_from(item.left).unwrap();
        assert_eq!(left, CLIENT.left + PANEL.right + 8);
    }

    // Nor does a list with no whole row have any.
    cut.rows.truncate(1);
    game.show(ListRead::List(cut));
    game.look();
    game.look();
    assert!(!game.up());
}

#[test]
fn labels_and_note_go_while_the_pointer_is_on_the_list_or_its_scrollbar() {
    let mut game = Game::new();
    let more = (Unseen::No, Unseen::Yes);
    game.settle(&THREE, more);
    assert_eq!(game.labels().len(), 4, "with a note");
    let scrollbar = (LIST.right - 1, LIST.bottom - 1);
    let between_rows = (LIST.left + 50, LIST.top + 47);
    for (x, y) in [(LIST.left, LIST.top), between_rows, scrollbar] {
        game.tick();
        assert!(game.up());
        // A tenth of a second, not a look, and no copy.
        game.spent();
        game.world().pointer = Ok(at(x, y));
        game.pass(POINTER_EVERY);
        let wait = game.tick();
        assert!(!game.up(), "{x}, {y}");
        assert_eq!(game.spent(), (0, 0, 0));
        assert_eq!(wait, LOOK_EVERY - POINTER_EVERY);
        game.pass(wait);
        // The line does not flicker with the mouse.
        assert!(game.status().starts_with("3 labels "));

        game.look();
        assert!(!game.up());
        game.world().pointer = Ok(at(x, LIST.bottom + 1));
        game.look();
        assert_eq!(game.labels().len(), 4);
    }
    // While they are up the pointer is asked for that often.
    assert!(game.tick() <= POINTER_EVERY);
    // Beside the list: the title above it, the labels themselves.
    for (x, y) in [
        (LIST.left, LIST.top - 1),
        (LIST.right, LIST.top),
        (230, 100),
    ] {
        game.world().pointer = Ok(at(x, y));
        game.look();
        assert!(game.up(), "{x}, {y}");
    }
    // On it before the first label stood: none shows up.
    game.close();
    game.look();
    game.world().pointer = Ok(at(LIST.left, LIST.top));
    game.settle(&THREE, more);
    game.look();
    assert!(!game.up());
    assert_eq!(
        game.view().last.rows.len(),
        3,
        "the values are in the main window"
    );

    // A count is said only once a label window was seen to work.
    let mut game = Game::new();
    game.world().pointer = Ok(at(LIST.left, LIST.top));
    game.settle(&THREE, more);
    game.look();
    assert_eq!(game.status(), READING);
    game.world().pointer = Ok(at(900, 500));
    game.look();
    assert!(game.status().starts_with("3 labels "));
}

#[test]
fn labels_come_back_only_after_a_look_that_shows_the_same_rows() {
    let mut game = Game::new();
    game.settle(&THREE, WHOLE);
    game.world().pointer = Ok(at(LIST.left, LIST.top));
    game.tick();
    assert!(!game.up());

    // The pointer left: not by itself, but with the next look.
    game.world().pointer = Ok(at(900, 500));
    for _ in 0..3 {
        game.pass(POINTER_EVERY);
        game.tick();
        assert!(!game.up());
    }
    game.pass(LOOK_EVERY - 3 * POINTER_EVERY);
    game.look();
    assert_eq!(game.labels(), THREE_LABELS);

    // Scrolled meanwhile: a value beside the wrong row never shows.
    game.world().pointer = Ok(at(LIST.left, LIST.top));
    game.look();
    game.open(&[THREE[1], THREE[2], "1x Orb of Alchemy"], WHOLE);
    game.world().pointer = Ok(at(900, 500));
    game.look();
    assert!(!game.up());
    game.look();
    assert_eq!(
        game.labels(),
        ["Best / 10 Divine", "45 Exalted, few trades", "0.4 Exalted"]
    );

    // A black copy shows no rows.
    let shade = std::mem::replace(&mut game.world().list, 0);
    game.look();
    assert!(!game.up());
    assert!(
        game.status().starts_with("3 labels "),
        "the line keeps what it said"
    );
    game.world().list = shade;
    game.look();
    assert!(game.up());

    // The game went away, or moved, while the list was read: not even for a
    // moment do labels stand over whatever is there now.
    let moved = client(PixelRect::new(0, 0, 1600, 900));
    for front in [None, Some(moved)] {
        let mut game = Game::new();
        game.script.set(|s| s.same = Some(false));
        game.open(&THREE, WHOLE);
        game.look();
        let world = game.world.clone();
        game.world().meanwhile = Some(Box::new(move || lock(&world).front = Ok(front)));
        game.look();
        assert!(!game.up());
        assert!(lock(&game.rig.shell.window_calls).is_empty(), "{front:?}");
        game.look();
        assert_eq!(game.up(), front.is_some());
    }
}

#[test]
fn a_tie_is_marked_on_each_row_and_its_nearest_row_is_pointed_at() {
    let mut game = Game::new();
    game.settle(
        &["5x Swift Alloy", "1x Swift Alloy", "2x Runic Alloy"],
        WHOLE,
    );
    assert_eq!(
        game.labels(),
        [
            "Equal best / 45 Exalted",
            "9 Exalted",
            "Equal best / 45 Exalted, few trades"
        ]
    );
    assert_eq!(
        game.view().last.result.text,
        "Equal best: 5x Swift Alloy and 2x Runic Alloy, 45 Exalted each."
    );

    let long = [
        "5x Swift Alloy",
        "1x Swift Alloy",
        "2x Swift Alloy",
        "3x Swift Alloy",
        "4x Swift Alloy",
        "2x Runic Alloy",
    ];
    game.close();
    game.look();
    // Down to the end, then back up a row at a time. The note points at one row,
    // so its words are not a tie's.
    let mut notes = Vec::new();
    for first in [0, 1, 2, 3, 2, 1] {
        let end = |reached| if reached { Unseen::No } else { Unseen::Yes };
        game.settle(&long[first..first + 3], (end(first == 0), end(first == 3)));
        notes.push(game.labels()[0].clone());
    }
    assert_eq!(
        notes[4..],
        [
            "Best is below: / 45 Exalted, scroll down",
            "Best is above: / 45 Exalted, scroll up"
        ]
    );
}

#[test]
fn a_list_without_any_price_says_what_the_labels_do_not() {
    let mut game = Game::new();
    // Each label gives its own reason, so there is no note.
    let unknown = (Unseen::Unknown, Unseen::Unknown);
    let depends = "No price / depends on the item";
    game.settle(&["Unique Ring", "Random Currency"], unknown);
    assert_eq!(game.labels(), [depends, depends]);
    assert_eq!(game.view().last.result.text, "No row has a price.");
    assert_eq!(game.view().last.because, None);
    game.settle(&["Unique Ring", "Random Currency", "3x Swft Moon"], unknown);
    assert_eq!(
        game.labels(),
        [
            "1 row did not read",
            depends,
            depends,
            "Can't read this one"
        ]
    );
}

#[test]
fn a_qualified_tag_has_the_wide_label_without_its_note_too() {
    let mut game = Game::new();
    let ListRead::List(mut far) = list(&["10x Divine Orb", "1x Swift Alloy"], WHOLE) else {
        unreachable!()
    };
    far.below = Unseen::Unknown;
    game.settle(&["1x Swift Alloy"], WHOLE);
    assert_eq!(
        game.view().labels.unwrap().items[0].width,
        96,
        "the control"
    );
    // One at the client's very top, one at its bottom: no room for a note.
    far.rows[0].rect = PixelRect::new(LIST.left, 10, LIST.right, 50);
    far.rows[1].rect = PixelRect::new(LIST.left, 850, LIST.right, 890);
    game.show(ListRead::List(far));
    game.look();
    game.look();
    assert_eq!(game.labels(), ["Highest known / 10 Divine", "9 Exalted"]);
    let width = |i: &eh_app::view::LabelView| i.width;
    let labels = game.view().labels.unwrap();
    assert_eq!(
        labels.items.iter().map(width).collect::<Vec<_>>(),
        [180, 180]
    );
}

#[test]
fn rows_scrolled_past_count_while_the_labels_are_away() {
    let long = [
        "10x Divine Orb",
        "1x Swift Alloy",
        "2x Swift Alloy",
        "3x Swift Alloy",
        "4x Swift Alloy",
        "5x Swift Alloy",
    ];
    let mut game = Game::new();
    game.world().pointer = Ok(at(LIST.left, LIST.top));
    // A slow scroll: another picture at every look, and never two reads alike.
    for first in 0..=3 {
        let end = |reached| if reached { Unseen::No } else { Unseen::Yes };
        game.open(&long[first..first + 3], (end(first == 0), end(first == 3)));
        game.look();
    }
    game.world().pointer = Ok(at(900, 500));
    game.look();
    assert_eq!(
        game.labels(),
        [
            "Best is above: / 10 Divine, scroll up",
            "27 Exalted",
            "36 Exalted",
            "45 Exalted"
        ]
    );
    let last = game.view().last;
    assert_eq!(last.rows.len(), 6, "both ends were seen");
    assert_eq!(last.result.text, "Best: 10x Divine Orb, 10 Divine.");
    assert_eq!(last.because, None);
}

#[test]
fn a_time_without_looks_starts_the_list_over() {
    let more = (Unseen::Yes, Unseen::No);
    let scrolled = |game: &mut Game| {
        game.settle(
            &["10x Divine Orb", "1x Swift Alloy", "2x Swift Alloy"],
            (Unseen::No, Unseen::Yes),
        );
        game.settle(
            &["1x Swift Alloy", "2x Swift Alloy", "1x Orb of Alchemy"],
            more,
        );
        assert_eq!(game.view().last.rows.len(), 4);
        assert_eq!(
            game.view().last.because,
            None,
            "the control: all rows count"
        );
    };
    let only_what_it_shows = |game: &Game| {
        assert_eq!(game.view().last.rows.len(), 3);
        assert_eq!(
            game.labels()[..2],
            ["More rows: scroll the list", "9 Exalted"],
            "the dearest row is not known any more"
        );
    };

    // The thread stood still: the list may have been closed and another one
    // opened, whose end looks the same.
    let mut game = Game::new();
    scrolled(&mut game);
    game.pass(NO_LOOK_FOR);
    game.look();
    only_what_it_shows(&game);

    // So may it while every copy came back black, or failed.
    for broken in [true, false] {
        let mut game = Game::new();
        scrolled(&mut game);
        let shade = game.world().list;
        if broken {
            game.world().copying = failing("BitBlt");
        } else {
            game.world().list = 0;
        }
        game.run(NO_LOOK_FOR + LOOK_EVERY);
        assert!(!game.up());
        (game.world().copying, game.world().list) = (Ok(()), shade);
        game.look();
        only_what_it_shows(&game);
    }

    // Another client size, the game out of front and the switch forget it, too.
    type Change = fn(&mut Game);
    let changes: [Change; 3] = [
        |g| {
            g.world().front = Ok(Some(client(PixelRect::new(0, 0, 1280, 720))));
        },
        |g| {
            let front = std::mem::replace(&mut g.world().front, Ok(None));
            g.look();
            g.world().front = front;
        },
        |g| {
            g.rig.set(json!({ "enabled": false }));
            g.rig.set(json!({ "enabled": true }));
        },
    ];
    for change in changes {
        let mut game = Game::new();
        scrolled(&mut game);
        change(&mut game);
        game.look();
        game.look();
        only_what_it_shows(&game);
    }
}

#[test]
fn prices_and_leagues_change_the_labels_in_place() {
    let mut game = Game::before_the_prices(NOW, prices_on());
    game.settle(&THREE, WHOLE);
    assert_eq!(
        game.labels(),
        [
            "Asking for prices",
            "No price yet",
            "No price yet",
            "No price yet"
        ]
    );
    assert_eq!(game.view().last.result.text, "No row has a price.");
    game.rig.answer(&common::usual_prices());
    assert_eq!(game.labels(), THREE_LABELS, "without a look");
    assert_eq!(*lock(&game.rig.shell.window_calls), ["show", "move"]);
    game.look();
    let log = game.rig.log();
    let lines: Vec<&str> = log.lines().filter(|l| l.contains(" list: ")).collect();
    assert_eq!(lines.len(), 2, "before and with the prices: {log}");
    assert!(lines[0].contains("1x Swift Alloy (no prices yet)"), "{log}");
    assert!(lines[1].contains("1x Swift Alloy (9.0000 each"), "{log}");
    game.rig.set(json!({ "league": "Standard" }));
    assert_eq!(
        game.labels(),
        [
            "2 rows have no price",
            "Highest known / 900 Exalted",
            "No price / none in the hour's data",
            "No price / none in the hour's data",
        ]
    );
}

/// The answer is held, and with the switch off nothing of it is on a label, in
/// the last list or in the log; looking and labelling go on.
#[test]
fn labels_and_window_say_that_prices_are_off() {
    let said = [
        "Prices are off: / turn on in Expedition Helper",
        "No price",
        "No price",
        "No price",
    ];
    let mut game = Game::new();
    game.settle(&THREE, WHOLE);
    assert_eq!(game.labels(), THREE_LABELS, "the control");
    let with_prices = game.view();
    let logged = game.rig.log().matches("9.0000 each").count();
    assert_eq!(logged, 1);

    game.rig.set(json!({ "prices": false }));
    assert_eq!(game.labels(), said, "in place, without a look");
    let view = game.view();
    assert_eq!(
        view.prices.text,
        "Prices are off. Turn on \"Get prices\" for values and other leagues."
    );
    assert!(!view.prices.warning, "nothing went wrong");
    assert_eq!(view.status, with_prices.status, "it tells about looking");
    assert_eq!(view.last.result.text, "No row has a price: prices are off.");
    assert_eq!(view.last.because, None);
    for row in &view.last.rows {
        assert_eq!((&row.tag, &row.detail), (&None, &None));
        assert_eq!(row.value.as_deref(), Some("No price"));
    }

    // Another list is looked at, read and labelled as ever, and a row that has
    // a reason of its own keeps it.
    game.spent();
    game.close();
    game.look();
    assert_eq!(game.status(), READY);
    game.settle(&["Unique Ring", "lx Swift Alloy"], WHOLE);
    assert_ne!(game.spent(), (0, 0, 0));
    assert_eq!(
        game.labels(),
        ["No price / depends on the item", "No price", said[0]],
        "the note has no room above"
    );
    let log = game.rig.log();
    assert!(log.contains("1x Swift Alloy (prices are off)"), "{log}");
    assert_eq!(log.matches("9.0000 each").count(), logged, "{log}");
    // The switch is no reason for a list that no price could help.
    game.settle(&["Unique Ring", "Random Currency"], WHOLE);
    assert_eq!(game.labels(), ["No price / depends on the item"; 2]);
    assert_eq!(game.view().last.result.text, "No row has a price.");

    // On again, the answer held is used at once.
    game.settle(&THREE, WHOLE);
    assert_eq!(game.labels(), said);
    game.rig.set(json!({ "prices": true }));
    assert_eq!(game.labels(), THREE_LABELS);
    assert_eq!(game.view(), with_prices);
    assert_eq!(game.rig.asked(), [HOUR]);
}

// ---------------------------------------------------------------------------
// The status line.

#[test]
fn ready_is_said_only_after_a_look_that_worked() {
    let mut game = Game::new();
    assert_eq!(game.status(), NOT_IN_FRONT, "before the first look");
    // A copy that fails, or comes back black, is no look that worked.
    game.world().small = 0;
    game.look();
    assert_eq!(game.status(), FIRST_LOOK);
    game.world().copying = failing("BitBlt");
    game.look();
    assert_eq!(game.status(), "! Can't see the game: BitBlt failed.");
    game.world().copying = Ok(());
    game.look();
    assert_eq!(
        game.status(),
        FIRST_LOOK,
        "that call works again, and is black"
    );
    game.world().small = 100;
    game.look();
    assert_eq!(game.status(), READY);

    // A failure takes it away at once, a black copy does not.
    game.world().small = 0;
    game.look();
    assert_eq!(game.status(), READY);
    game.world().copying = failing("BitBlt");
    game.look();
    game.world().copying = Ok(());
    game.look();
    assert_eq!(game.status(), FIRST_LOOK);
    game.world().small = 100;
    game.look();

    // It is earned anew once the game was away, and with the switch.
    game.world().front = Ok(None);
    game.look();
    assert_eq!(game.status(), NOT_IN_FRONT);
    game.world().front = Ok(Some(client(CLIENT)));
    game.world().small = 0;
    game.look();
    assert_eq!(game.status(), FIRST_LOOK);
    game.world().small = 100;
    game.look();
    assert_eq!(game.status(), READY);
    game.world().small = 0;
    game.rig.set(json!({ "enabled": false }));
    game.rig.set(json!({ "enabled": true }));
    game.look();
    assert_eq!(game.status(), FIRST_LOOK);

    // Nor is an app ready that knows no place for the list in this client, and
    // it does not say that it looks: it copies nothing.
    game.world().small = 100;
    game.look();
    assert_eq!(game.status(), READY);
    game.script.set(|s| s.areas = None);
    game.spent();
    game.run(seconds(60));
    assert_eq!(game.status(), unplaced("1600x900"));
    assert!(game.view().status.warning);
    assert_eq!(game.spent(), (0, 0, 0));
}

#[test]
fn a_size_without_a_place_for_the_list_is_said_until_one_with_it() {
    let sized = |width, height| Ok(Some(client(PixelRect::new(0, 0, width, height))));
    let mut game = Game::new();
    game.settle(&THREE, WHOLE);
    assert!(game.up());
    game.world().front = sized(1280, 720);
    game.script.set(|s| s.areas = None);
    game.look();
    assert!(!game.up());
    assert_eq!(game.status(), unplaced("1280x720"));

    // Leaving the game does not clear it: that is when the player reads it.
    game.world().front = Ok(None);
    game.run(seconds(60));
    assert_eq!(game.status(), unplaced("1280x720"));
    // It names the size the game has now.
    game.world().front = sized(1024, 768);
    game.look();
    assert_eq!(game.status(), unplaced("1024x768"));

    // A size with a place takes it away, before any copy has worked.
    game.world().front = Ok(Some(client(CLIENT)));
    game.script.set(|s| s.areas = Some(SAMPLE_AREAS));
    game.world().small = 0;
    game.look();
    assert_eq!(game.status(), FIRST_LOOK);
    game.close();
    game.look();
    assert_eq!(game.status(), READY);
    game.world().front = Ok(None);
    game.look();
    assert_eq!(game.status(), NOT_IN_FRONT);

    // So does the switch, until the next look.
    game.world().front = sized(1280, 720);
    game.script.set(|s| s.areas = None);
    game.look();
    assert_eq!(game.status(), unplaced("1280x720"));
    game.rig.set(json!({ "enabled": false }));
    game.rig.set(json!({ "enabled": true }));
    assert_eq!(game.status(), NOT_IN_FRONT);
    game.world().front = Ok(None);
    game.look();
    assert_eq!(game.status(), NOT_IN_FRONT);
}

/// Whatever failed before the game got a size without a place: a failed call is
/// still said first, but the size comes before black copies and a list that did
/// not read.
#[test]
fn a_size_without_a_place_has_its_turn_among_the_failures() {
    type Fail = fn(&mut Game);
    let cases: [(Fail, &str, bool); 3] = [
        (
            |g| {
                g.world().copying = failing("BitBlt");
                g.look();
            },
            "! Can't see the game: BitBlt failed.",
            false,
        ),
        (
            |g| {
                g.world().small = 0;
                g.run(LOOK_EVERY * BLACK_COPIES);
            },
            "! Can't see the game: 10 black copies in a row. It has to run windowed or borderless.",
            true,
        ),
        (
            |g| {
                g.open(&[], WHOLE);
                g.look();
                g.look();
            },
            NO_ROWS,
            true,
        ),
    ];
    for (fail, said, size_first) in cases {
        let mut game = Game::new();
        fail(&mut game);
        assert_eq!(game.status(), said, "the control");
        game.script.set(|s| s.areas = None);
        game.look();
        let size = unplaced("1600x900");
        assert_eq!(game.status(), if size_first { &size } else { said });
    }
}

#[test]
fn without_english_ocr_the_app_does_not_look() {
    let mut game = Game::new();
    game.world().english = Ok(false);
    let said = "! Can't read any list: Windows has no English OCR. Add it in Windows, then start \
                the app again.";
    game.run(seconds(60));
    assert_eq!(game.status(), said);
    // It is asked once a run, whatever the switch does.
    game.rig.set(json!({ "enabled": false }));
    game.rig.set(json!({ "enabled": true }));
    assert_eq!(game.status(), said);
    game.run(seconds(60));
    assert_eq!(game.status(), said);
    assert_eq!(game.world().asked_english, 1);
    assert_eq!(game.spent(), (0, 0, 0));

    // A question that failed is no answer: it is asked again.
    let mut game = Game::new();
    game.world().english = failing("TryCreateFromLanguage");
    game.look();
    assert_eq!(
        game.status(),
        "! Can't read the list: TryCreateFromLanguage failed."
    );
    assert_eq!(game.spent(), (0, 0, 0));
    game.world().english = Ok(true);
    game.look();
    assert_eq!(game.status(), READY);
}

#[test]
fn ten_black_copies_in_a_row_are_said() {
    let mut game = Game::new();
    game.look();
    game.world().small = 0;
    for _ in 1..BLACK_COPIES {
        game.look();
        assert_eq!(game.status(), READY);
    }
    game.look();
    let said = "! Can't see the game: 10 black copies in a row. It has to run windowed or \
                borderless.";
    assert_eq!(game.status(), said);
    // Leaving the game does not clear it: that is when the player reads it.
    game.world().front = Ok(None);
    game.look();
    assert_eq!(game.status(), said);
    game.world().front = Ok(Some(client(CLIENT)));
    game.world().small = 100;
    game.look();
    assert_eq!(game.status(), READY);
}

#[test]
fn a_failed_call_is_said_until_it_works() {
    type Fail = fn(&Game, bool);
    let cases: [(Fail, &str); 6] = [
        (
            |g, fails| {
                g.world().front = match fails {
                    true => failing("GetClientRect"),
                    false => Ok(Some(client(CLIENT))),
                }
            },
            "! Can't find the game's window: GetClientRect failed.",
        ),
        (
            |g, fails| {
                g.world().reading = if fails {
                    failing("RecognizeAsync")
                } else {
                    Ok(())
                };
            },
            "! Can't read the list: RecognizeAsync failed.",
        ),
        (
            |g, fails| {
                g.world().scale = if fails {
                    failing("GetDpiForMonitor")
                } else {
                    Ok(100)
                }
            },
            "! Can't show the labels: GetDpiForMonitor failed.",
        ),
        (
            |g, fails| {
                g.world().pointer = if fails {
                    failing("GetCursorPos")
                } else {
                    Ok((0, 0))
                };
            },
            "! Can't show the labels: GetCursorPos failed.",
        ),
        (
            |g, fails| {
                g.world().finding_the_labels = if fails {
                    failing("GetWindowRect")
                } else {
                    Ok(())
                };
            },
            "! Can't show the labels: GetWindowRect failed.",
        ),
        (
            |g, fails| {
                *lock(&g.rig.shell.window_fails) = if fails { vec!["show"] } else { vec![] };
            },
            "! Can't show the labels: show failed.",
        ),
    ];
    for (fail, said) in cases {
        let mut game = Game::new();
        fail(&game, true);
        game.settle(&THREE, WHOLE);
        game.look();
        assert_eq!(game.status(), said);
        assert!(!game.up(), "{said}");
        // Once in the log, however often it fails.
        let errors = |g: &Game| g.rig.log().matches("error: ").count();
        assert_eq!(errors(&game), 1, "{said}");
        // Neither another window nor a closed list clears it.
        if !said.contains("window:") {
            game.close();
            game.look();
            assert_eq!(game.status(), said);
            game.world().front = Ok(None);
            game.look();
            assert_eq!(game.status(), said);
            game.world().front = Ok(Some(client(CLIENT)));
        }
        fail(&game, false);
        game.settle(&THREE, WHOLE);
        game.look();
        assert_eq!(game.labels(), THREE_LABELS, "{said}");
        assert!(game.status().starts_with("3 labels "), "{said}");
    }

    // The switch forgets it, whichever it was.
    for (fail, said) in cases {
        let mut game = Game::new();
        fail(&game, true);
        game.settle(&THREE, WHOLE);
        game.look();
        assert_eq!(game.status(), said);
        game.rig.set(json!({ "enabled": false }));
        game.rig.set(json!({ "enabled": true }));
        assert_eq!(game.status(), NOT_IN_FRONT, "{said}");
    }
}

#[test]
fn labels_that_do_not_follow_are_taken_away() {
    let mut game = Game::new();
    game.settle(&THREE, WHOLE);
    // The game's window moved, and the labels did not.
    let moved = PixelRect::new(0, 0, 1600, 900);
    game.world().front = Ok(Some(client(moved)));
    *lock(&game.rig.shell.window_fails) = vec!["move"];
    game.look();
    assert!(!game.up());
    assert_eq!(game.status(), "! Can't show the labels: move failed.");
    // The next look shows them where they belong.
    game.look();
    assert!(game.up());
    assert_eq!(lock(&game.rig.shell.window).unwrap().left, PANEL.right + 2);

    // One that could not be hidden is empty, and is hidden as soon as it can be.
    *lock(&game.rig.shell.window_fails) = vec!["hide"];
    game.close();
    game.look();
    assert!(game.view().labels.is_none());
    assert_eq!(game.status(), "! Can't show the labels: hide failed.");
    lock(&game.rig.shell.window_fails).clear();
    game.look();
    assert!(!game.up());
    assert_eq!(game.status(), READY);
}

/// The game's window moves so that the labels stand over its list.
#[test]
fn the_apps_own_labels_are_never_read_as_the_list() {
    let mut game = Game::new();
    game.settle(&THREE, WHOLE);
    assert!(game.up());
    let moved = PixelRect::new(CLIENT.left + 300, CLIENT.top, 2000, CLIENT.bottom);
    let list = SAMPLE_AREAS.list;
    let on_screen = PixelRect::new(
        moved.left + list.left,
        moved.top + list.top,
        moved.left + list.right,
        moved.top + list.bottom,
    );
    let labels = lock(&game.rig.shell.window).unwrap();
    assert!(labels.intersects(&on_screen), "the control: in the way");

    // They go, and nothing is copied while they may still be on the screen.
    game.world().front = Ok(Some(client(moved)));
    game.spent();
    game.look();
    assert!(!game.up());
    assert_eq!(game.spent(), (0, 0, 0));
    assert!(game.status().starts_with("3 labels "), "{}", game.status());
    // The next look sees the list as it was, and puts them beside it.
    game.look();
    assert_eq!(game.spent(), (0, 1, 0));
    assert_eq!(game.labels(), THREE_LABELS);
    let labels = lock(&game.rig.shell.window).unwrap();
    assert_eq!(labels.left, moved.left + PANEL.right + 2);
    assert!(!game.rig.log().contains("error: "));

    // One that cannot be taken away is not read either, however often.
    *lock(&game.rig.shell.window_fails) = vec!["hide", "move"];
    game.world().front = Ok(Some(client(CLIENT)));
    *lock(&game.rig.shell.window) = Some(PixelRect::new(150, 120, 252, 300));
    for _ in 0..5 {
        game.look();
    }
    assert_eq!(game.spent(), (0, 0, 0));
    assert_eq!(game.status(), "! Can't show the labels: hide failed.");
}

#[test]
fn a_label_window_astray_is_put_right_at_the_next_look() {
    let mut game = Game::new();
    game.settle(&THREE, WHOLE);
    let place = *lock(&game.rig.shell.window);
    let said = |g: &Game| g.rig.log().matches("not where it was put").count();
    assert_eq!(said(&game), 0);

    // Moved, made larger, or hidden, by something other than the app.
    let elsewhere = PixelRect::new(900, 300, 1002, 400);
    let PixelRect { left, top, .. } = place.unwrap();
    let larger = PixelRect::new(left, top, left + 136, top + 300);
    for (k, astray) in [Some(elsewhere), Some(larger), None]
        .into_iter()
        .enumerate()
    {
        *lock(&game.rig.shell.window) = astray;
        game.look();
        assert_eq!(*lock(&game.rig.shell.window), place, "{astray:?}");
        assert_eq!(game.labels(), THREE_LABELS, "{astray:?}");
        game.look();
        assert_eq!(said(&game), k + 1, "{}", game.rig.log());
    }

    // Shown with no list open, and with another window in front.
    game.close();
    game.look();
    for front in [Some(client(CLIENT)), None] {
        game.world().front = Ok(front);
        *lock(&game.rig.shell.window) = Some(elsewhere);
        game.look();
        assert!(!game.up());
    }
}

/// The game's window can move between the question where it is and the copy.
#[test]
fn a_copy_of_another_place_is_no_look_and_no_failure() {
    let mut game = Game::new();
    game.world().moved = true;
    game.look();
    assert_eq!(game.status(), FIRST_LOOK);
    game.world().moved = false;
    game.settle(&THREE, WHOLE);
    game.spent();
    game.world().moved = true;
    game.look();
    assert!(!game.up(), "the labels may stand beside nothing");
    assert!(game.status().starts_with("3 labels "), "{}", game.status());
    game.world().moved = false;
    game.look();
    assert_eq!(game.labels(), THREE_LABELS);
    assert_eq!(
        game.spent(),
        (0, 2, 0),
        "the same picture is not read again"
    );
    assert!(!game.rig.log().contains("error: "));
}

#[test]
fn rows_without_any_text_are_said_and_labelled() {
    let mut game = Game::new();
    game.settle(&["", " ", ""], WHOLE);
    let said = "! Can't read the list: its 3 rows gave no text. Open it again for another try.";
    assert_eq!(game.status(), said);
    let unread = "Can't read this one";
    assert_eq!(
        game.labels(),
        ["3 rows did not read", unread, unread, unread]
    );
    assert_eq!(
        game.view().last.rows[1].reward.text,
        "Row 2: can't read this one"
    );
    // It stays when the list closes, and goes when one reads.
    game.close();
    game.look();
    assert_eq!(game.status(), said);
    game.settle(&THREE, WHOLE);
    assert!(game.status().starts_with("3 labels "));
    // Text that names no reward is text.
    game.settle(&["one", "two"], WHOLE);
    assert!(game.status().starts_with("2 labels "));
}

#[test]
fn labels_without_room_are_said() {
    let mut game = Game::new();
    game.world().front = Ok(Some(client(PixelRect::new(0, 0, 300, 900))));
    game.settle(&THREE, WHOLE);
    assert!(!game.up());
    assert_eq!(
        game.status(),
        "No room for the labels: the last list is below."
    );
    assert_eq!(game.view().last.rows.len(), 3);
}

#[test]
fn five_seconds_without_two_reads_alike_are_said() {
    let mut game = Game::new();
    game.settle(&THREE, WHOLE);
    let mut last = Vec::new();
    for k in 0..12 {
        game.show(list(&[THREE[k % 2]], WHOLE));
        game.look();
        assert!(!game.up());
        last.push(game.status() == UNSETTLED);
    }
    // Looks half a second apart: the eleventh is five seconds after the first.
    assert_eq!(last.iter().position(|said| *said), Some(10));
    // Each of the reads is in the log, or nobody could tell what went wrong.
    let log = game.rig.log();
    let reads = |reward: &str| {
        log.matches(&format!("1 read, all of the list: {reward}"))
            .count()
    };
    assert_eq!(
        (reads("1x Swift Alloy"), reads("10x Divine Orb")),
        (6, 6),
        "{log}"
    );
    // Two alike that are two pictures settle it as well.
    game.script.set(|s| s.same = Some(false));
    game.look();
    assert!(game.up());
}

// ---------------------------------------------------------------------------
// On its own thread.

#[test]
fn the_watch_runs_on_its_own_thread_and_ends_with_the_app() {
    let game = Game::not_started(NOW, Some(json!({ "enabled": false, "prices": true })));
    game.open(&THREE, WHOLE);
    game.rig.app.start();
    game.rig.answer(&common::usual_prices());
    std::thread::sleep(LOOK_EVERY);
    assert_eq!(game.spent(), (0, 0, 0), "off");
    // The switch wakes it, and no lock is held the wrong way round.
    game.rig.set(json!({ "enabled": true }));
    until("labels", || game.view().labels.is_some());
    game.rig.set(json!({ "enabled": false }));
    assert!(!game.up());

    game.rig.set(json!({ "enabled": true }));
    let before = Instant::now();
    game.rig.app.shutdown();
    assert!(before.elapsed() < WATCH_STOP_DEADLINE);
    game.spent();
    std::thread::sleep(LOOK_EVERY + POINTER_EVERY);
    assert_eq!(game.spent(), (0, 0, 0), "after the stop");
    let log = game.rig.log();
    assert!(
        log.lines().last().unwrap().contains(" stop: after "),
        "{log}"
    );
    assert!(!log.contains("error"), "{log}");
}

/// The main thread waits for the watch then, and answers none of its calls.
#[test]
fn a_call_that_fails_because_the_app_closes_is_not_logged() {
    for closes in [false, true] {
        let mut game = Game::new();
        game.open(&THREE, WHOLE);
        game.look();
        game.script.set(|s| s.same = Some(false));
        let app = game.rig.app.clone();
        game.world().meanwhile = Some(Box::new(move || {
            if closes {
                app.shutdown();
            }
        }));
        // The list is read, and then asked beside what its labels go.
        game.world().scale = failing("run_on_main_thread");
        game.look();
        assert!(game.world().meanwhile.is_none(), "it was read");
        let log = game.rig.log();
        let last = log.lines().last().unwrap();
        let said = log.contains("error: watch: run_on_main_thread failed");
        assert_eq!(said, !closes, "{log}");
        assert_eq!(last.contains(" stop: after "), closes, "{log}");
    }
}

#[test]
fn a_watch_that_breaks_says_so_and_leaves_no_label() {
    let game = Game::not_started(NOW, prices_on());
    game.open(&THREE, WHOLE);
    game.rig.app.start();
    game.rig.answer(&common::usual_prices());
    until("labels", || game.view().labels.is_some());
    // An image whose size does not fit its area panics the fake screen.
    let front = client(PixelRect::new(i32::MIN, 0, i32::MAX, 900));
    game.world().front = Ok(Some(front));
    let said = "! Can't see the game: the app's own watch failed.";
    let sent = || game.rig.shell.views().last().map(|v| v.status.text.clone());
    until("the failure", || sent().as_deref() == Some(said));
    assert!(!game.up());
    assert!(game.rig.log().contains("error: watch: it panicked"));
    game.rig.app.shutdown();
}
