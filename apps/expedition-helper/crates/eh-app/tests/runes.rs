//! What the app says of the runes a list passes on: the labels' second column,
//! the last list and the log, on a scripted reader ([`common::with_runes`]). The
//! rows are ones a Remnant could offer together by the app's own table; four of
//! the lists are the owner's captures, as they were transcribed.

mod common;

use std::time::Duration;

use common::{prices_on, runes_list, Game, LIST, NOW};
use eh_app::eh_watch::Unseen;
use serde_json::json;

const WHOLE: (Unseen, Unseen) = (Unseen::No, Unseen::No);
const MORE_BELOW: (Unseen, Unseen) = (Unseen::No, Unseen::Yes);

/// One rune a row, none of them fixed.
const ONE_EACH: [(&str, &str); 3] = [
    (
        "1x Perfect Orb of Transmutation",
        "Adaptive Death Sky~ Oath* Celestial",
    ),
    (
        "1x Perfect Orb of Augmentation",
        "Adaptive Time Sky~ Tidal* Rebirth",
    ),
    (
        "1x Masterwork Rune",
        "Prismatic Wisdom Sky~ Arcane* Rebirth",
    ),
];
const ONE_EACH_SAID: [&str; 3] = ["Oath / good to pass on", "Tidal", "Arcane"];

/// The fixed rune is the one passed on.
const FIXED: [(&str, &str); 3] = [
    ("1x Lesser Jeweller's Orb", "Prismatic Arcane*~ Cyclonic"),
    ("3x Regal Orb", "Earth Arcane*~ Tidal"),
    ("2x Exalted Orb", "Adaptive Arcane*~ Tidal"),
];

/// The fixed rune and another one.
const TWO: [(&str, &str); 3] = [
    (
        "1x Ancient Rune of Blades",
        "Volcanic Cyclonic*~ Stone Rage*",
    ),
    ("1x Iron Rune", "Protective Cyclonic*~"),
    (
        "1x Rune of Foundations",
        "Arcane Cyclonic*~ Fire Protective*",
    ),
];

/// The same without any gold frame.
fn without_gold(rows: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    let row = |(text, runes): &(&'static str, &str)| (*text, runes.replace('*', ""));
    rows.iter().map(row).collect()
}

fn borrowed<'a>(rows: &'a [(&'static str, String)]) -> Vec<(&'a str, &'a str)> {
    rows.iter().map(|(t, r)| (*t, r.as_str())).collect()
}

/// The lines under each reward of the last list.
fn listed(game: &Game) -> Vec<Vec<String>> {
    let rows = game.view().last.rows;
    rows.into_iter().map(|r| r.runes).collect()
}

fn every_row(game: &Game) -> Option<String> {
    game.view().last.runes.and_then(|runes| runes.every_row)
}

/// The log's lines about lists.
fn logged(game: &Game) -> Vec<String> {
    let log = game.rig.log();
    let list = |l: &str| l.find("list: rows").map(|at| l[at..].to_string());
    log.lines().filter_map(list).collect()
}

#[test]
fn each_row_says_the_rune_it_passes_on_and_what_guides_say_of_it() {
    let mut game = Game::new();
    game.settle_on_runes(&ONE_EACH, WHOLE);
    assert_eq!(game.rune_labels(), ONE_EACH_SAID);
    assert_eq!(
        listed(&game),
        [["Oath: good to pass on"], ["Tidal"], ["Arcane"]]
    );
    let runes = game.view().last.runes.unwrap();
    assert_eq!(runes.every_row, None);
    assert_eq!(runes.reasons.len(), 1);
    assert!(runes.reasons[0].starts_with("Oath, good to pass on. "));
    let advice = "Rune advice: player guides, read 2026-12-30.";
    assert_eq!(runes.advice.as_deref(), Some(advice));

    // It stays when the panel closes, as the rest of the last list does.
    let last = game.view().last;
    game.close();
    game.look();
    assert!(!game.up());
    assert_eq!(game.view().last, last);
}

#[test]
fn runes_are_named_with_prices_off() {
    let mut game = Game::before_the_prices(NOW, None);
    game.settle_on_runes(&ONE_EACH, WHOLE);
    assert_eq!(game.rune_labels(), ONE_EACH_SAID);
    let values = game.labels();
    assert_eq!(values.iter().filter(|l| *l == "No price").count(), 3);
    assert_eq!(listed(&game)[0], ["Oath: good to pass on"]);
    assert_eq!(game.rig.asked(), Vec::<u64>::new());

    // Nor do they wait for prices that were asked for.
    let mut game = Game::before_the_prices(NOW, prices_on());
    game.settle_on_runes(&ONE_EACH, WHOLE);
    assert_eq!(game.rune_labels(), ONE_EACH_SAID);
    // And the switch moves none.
    game.rig.set(json!({ "prices": false }));
    assert_eq!(game.rune_labels(), ONE_EACH_SAID);
}

#[test]
fn a_rune_that_did_not_read_says_so() {
    let unread = "Rune not read";
    for (runes, why) in [
        ("Adaptive Time Sky~ Tidal*? Rebirth", "a mark"),
        ("Adaptive Time Sky~ Tidal*", "a tile too few"),
        ("Adaptive Time Sky~ Tidal Rebirth", "no frame in this row"),
        ("Adaptive Time Sky~ Moon* Wisdom", "the control"),
        ("Adaptive Time Sky~ Celestial* Rebirth", "another glyph"),
        ("", "no tiles"),
    ] {
        let mut game = Game::new();
        let mut rows = ONE_EACH;
        rows[1].1 = runes;
        game.settle_on_runes(&rows, WHOLE);
        let labels = game.rune_labels();
        assert_eq!(labels.len(), 3, "{why}");
        if why == "the control" {
            // What no check can see: a glyph that no other row shows.
            assert_eq!(labels[1], "Tidal");
            continue;
        }
        assert_eq!(labels[1], unread, "{why}");
        assert_eq!(listed(&game)[1], [unread], "{why}");
        // Its value is what it is.
        assert_eq!(game.view().last.rows[1].reward.text, rows[1].0);
        assert_eq!(labels[2], "Arcane", "{why}");
    }

    // A row that did not read has no rune either, and its one sentence in the
    // last list says it all.
    let mut game = Game::new();
    let mut rows = ONE_EACH;
    rows[1].0 = "1x Tattered Banner";
    game.settle_on_runes(&rows, WHOLE);
    assert_eq!(game.rune_labels(), [ONE_EACH_SAID[0], unread, "Arcane"]);
    let last = game.view().last;
    assert_eq!(last.rows[1].reward.text, "Row 2: can't read this one");
    assert_eq!(last.rows[1].runes, Vec::<String>::new());

    // Fixed runes that disagree: none in the list has a name.
    let mut game = Game::new();
    let mut rows = ONE_EACH;
    rows[1].1 = "Adaptive~ Time Sky Tidal* Rebirth";
    game.settle_on_runes(&rows, WHOLE);
    assert_eq!(game.rune_labels(), [unread; 3]);
    let runes = game.view().last.runes.unwrap();
    assert_eq!((runes.every_row, runes.advice), (None, None));
}

#[test]
fn a_rune_every_row_carries_is_said_once() {
    // Alone, and with others beside it.
    let mut game = Game::new();
    game.settle_on_runes(&FIXED, WHOLE);
    assert_eq!(game.rune_labels(), ["Every row passes on / Arcane"]);
    let said = Some("Every row passes on Arcane.".to_string());
    assert_eq!(every_row(&game), said);
    assert_eq!(listed(&game), vec![Vec::<String>::new(); 3]);

    let mut game = Game::new();
    game.settle_on_runes(&TWO, WHOLE);
    let mut labels = game.rune_labels();
    labels.sort();
    assert_eq!(
        labels,
        [
            "Every row passes on / Cyclonic",
            "No other rune",
            "Protective / avoid if ranged",
            "Rage"
        ]
    );
    assert_eq!(
        listed(&game),
        [["Rage"], ["No other rune"], ["Protective: avoid if ranged"]]
    );

    // Not while a row may be missing: each says what its own tiles show.
    for ends in [
        MORE_BELOW,
        (Unseen::Yes, Unseen::No),
        (Unseen::No, Unseen::Unknown),
    ] {
        let mut game = Game::new();
        game.settle_on_runes(&FIXED, ends);
        assert_eq!(game.rune_labels(), ["Arcane"; 3], "{ends:?}");
        assert_eq!(every_row(&game), None);
    }
    // Nor while a rune of the list did not read.
    let mut rows = FIXED;
    rows[2].1 = "Adaptive Arcane*?~ Tidal";
    let mut game = Game::new();
    game.settle_on_runes(&rows, WHOLE);
    assert_eq!(game.rune_labels(), ["Arcane", "Arcane", "Rune not read"]);
    assert_eq!(every_row(&game), None);

    // It is said once the last row was seen, and holds for a row scrolled past.
    let mut game = Game::new();
    game.settle_on_runes(&TWO[..2], MORE_BELOW);
    assert_eq!(game.rune_labels(), ["Cyclonic / Rage", "Cyclonic"]);
    game.world().pointer = Ok((LIST.left + 100, LIST.top + 50));
    let mut long = TWO.to_vec();
    long.push(("1x Rune of Liberation", "Earth Cyclonic*~ Cold Life*"));
    game.settle_on_runes(&long[..3], MORE_BELOW);
    game.world().pointer = Ok((1600, 900));
    game.settle_on_runes(&long[1..], (Unseen::Yes, Unseen::No));
    assert!(game.rune_labels().contains(&"No other rune".to_string()));
    let said = Some("Every row passes on Cyclonic.".to_string());
    assert_eq!(every_row(&game), said);
    assert_eq!(listed(&game)[0], ["Rage"], "the row scrolled past");
}

#[test]
fn a_row_that_passes_on_nothing_says_so() {
    let none = "Passes on none";
    // Another row has a gold frame.
    let few = [
        (
            "1x Saqawal's Rune of Erosion",
            "Rebirth Sky~ Vision Time* Toxic",
        ),
        ("Skill: Rain of Blades", "Arcane Sky~ Tempest"),
        ("Support: Runic Infusion", "Electrocuting Sky~ Tempest"),
    ];
    let mut game = Game::new();
    game.settle_on_runes(&few, WHOLE);
    assert_eq!(game.rune_labels(), ["Time / good to pass on", none, none]);
    assert_eq!(listed(&game)[1], [none]);

    // None in view has one, and the list goes on: nothing is said of the rest.
    let mut game = Game::new();
    game.settle_on_runes(&few[1..], (Unseen::Yes, Unseen::No));
    assert_eq!(game.rune_labels(), [none, none]);
    // The row above them is seen, and they still say so.
    game.settle_on_runes(&few, WHOLE);
    assert_eq!(game.rune_labels()[1..], [none, none]);
}

#[test]
fn a_list_without_a_gold_tile_has_no_rune_column() {
    let rows = without_gold(&ONE_EACH);
    let mut game = Game::new();
    game.settle_on_runes(&borrowed(&rows), WHOLE);
    assert_eq!(game.rune_labels(), Vec::<String>::new());
    let view = game.view();
    assert_eq!(view.last.runes, None);
    assert!(view.last.rows.iter().all(|r| r.runes.is_empty()));
    let labels = view.labels.unwrap();
    let end = labels.items[0].left + labels.items[0].width;
    assert_eq!(labels.window.width, end, "the window is no wider for it");

    // One mark that is unsure, or rows out of view, and it is not known.
    let mut unsure = rows.clone();
    unsure[1].1 = "Adaptive Time Sky~ Tidal*? Rebirth".to_string();
    let mut game = Game::new();
    game.settle_on_runes(&borrowed(&unsure), WHOLE);
    let none = "Passes on none";
    assert_eq!(game.rune_labels(), [none, "Rune not read", none]);
    let mut game = Game::new();
    game.settle_on_runes(&borrowed(&rows), MORE_BELOW);
    assert_eq!(game.rune_labels(), [none; 3]);
}

/// The rune column keeps every rule of the value labels: it is in their window.
#[test]
fn rune_labels_go_and_come_with_the_value_labels() {
    let mut game = Game::new();
    game.settle_on_runes(&ONE_EACH, WHOLE);
    assert!(!game.rune_labels().is_empty(), "the control");
    let labels = game.view().labels.unwrap();
    let up = *common::lock(&game.rig.shell.window);
    assert_eq!(up.unwrap().width(), labels.window.width as i32);

    // The pointer on the list.
    let far = game.world().pointer.clone();
    game.world().pointer = Ok((100 + LIST.left, 50 + LIST.top));
    game.look();
    assert_eq!(game.view().labels, None);
    game.world().pointer = far;
    game.look();
    assert_eq!(game.rune_labels(), ONE_EACH_SAID);

    // Another picture: they are gone before it is read a second time.
    game.show(runes_list(&FIXED, WHOLE));
    game.look();
    assert!(!game.up());
    game.look();
    assert_eq!(game.rune_labels(), ["Every row passes on / Arcane"]);

    // Only whole rows have one: the reader finds no tiles in a cut one.
    let mut read = runes_list(&ONE_EACH, MORE_BELOW);
    if let eh_app::eh_watch::ListRead::List(list) = &mut read {
        list.rows[2].whole = false;
        list.rows[2].tiles.clear();
    }
    game.settle_on(read);
    assert_eq!(game.rune_labels(), ONE_EACH_SAID[..2]);
}

/// Two reads settle a list when they show the same runes, too.
#[test]
fn two_reads_alike_have_the_same_runes() {
    let mut game = Game::new();
    game.script.set(|s| s.same = Some(false));
    let hazy = [
        ONE_EACH[0],
        (ONE_EACH[1].0, "Adaptive Time Sky~ Tidal*? Rebirth"),
        ONE_EACH[2],
    ];
    game.script.set(|s| s.open = true);
    game.world().small = 200;
    game.show(runes_list(&hazy, WHOLE));
    game.look();
    game.show(runes_list(&ONE_EACH, WHOLE));
    game.look();
    assert!(!game.up(), "they differ in one rune");
    game.show(runes_list(&ONE_EACH, WHOLE));
    game.look();
    assert_eq!(game.rune_labels(), ONE_EACH_SAID);
}

/// The end of a long list and a short one can hold the same rewards; the gold
/// frame in another slot tells them apart.
#[test]
fn a_list_with_other_runes_starts_the_memory_over() {
    let open = (Unseen::Unknown, Unseen::Unknown);
    let elsewhere = [
        (ONE_EACH[1].0, "Adaptive Time* Sky~ Tidal Rebirth"),
        (ONE_EACH[2].0, "Prismatic Wisdom* Sky~ Arcane Rebirth"),
    ];
    let mut game = Game::new();
    game.settle_on_runes(&ONE_EACH, open);
    game.settle_on_runes(&ONE_EACH[1..], open);
    assert_eq!(listed(&game).len(), 3, "the control: a scroll");
    game.settle_on_runes(&elsewhere, open);
    assert_eq!(listed(&game), [["Time: good to pass on"], ["Wisdom"]]);
    assert_eq!(game.rune_labels(), ["Time / good to pass on", "Wisdom"]);

    // A row whose runes are not read again keeps the ones it had.
    game.settle_on_runes(&[(ONE_EACH[1].0, ""), (ONE_EACH[2].0, "")], open);
    assert_eq!(game.rune_labels(), ["Time / good to pass on", "Wisdom"]);
}

#[test]
fn the_log_says_why_a_rune_was_not_named() {
    let of = |rows: &[(&str, &str)]| {
        let mut game = Game::new();
        game.settle_on_runes(rows, WHOLE);
        let lines = logged(&game);
        assert_eq!(lines.len(), 1, "{lines:?}");
        lines[0].clone()
    };
    let with = |runes: &'static str| {
        let mut rows = ONE_EACH;
        rows[1].1 = runes;
        of(&rows)
    };
    // By their names from the app's own table, the fixed one marked.
    let line = of(&TWO);
    assert_eq!(
        line,
        "list: rows 1 to 3 of 3 read, all of the list: \
         1x Ancient Rune of Blades (none in the hour's data), passes on Cyclonic (fixed) and Rage; \
         1x Iron Rune (none in the hour's data), passes on Cyclonic (fixed); \
         1x Rune of Foundations (none in the hour's data), \
         passes on Cyclonic (fixed) and Protective"
    );
    let rows = without_gold(&ONE_EACH);
    assert_eq!(of(&borrowed(&rows)).matches("passes on none").count(), 3);

    for (runes, why) in [
        ("Adaptive Time Sky~ Tidal*? Rebirth", "an unsure gold frame"),
        (
            "Adaptive Time Sky~ Tidal*",
            "another number of tiles than the combination has",
        ),
        (
            "Adaptive Time Sky~ Tidal Rebirth",
            "no gold frame where another row has one",
        ),
        (
            "Adaptive Time Sky~ Celestial* Rebirth",
            "a glyph that contradicts the name",
        ),
        (
            "Adaptive~ Time Sky Tidal* Rebirth",
            "fixed tiles in different slots",
        ),
        ("", "no tiles"),
    ] {
        let line = with(runes);
        let said = format!(
            "1x Perfect Orb of Augmentation (none in the hour's data), runes not named: {why}"
        );
        assert!(line.contains(&said), "{line}");
        // The app's table says Tidal there; that is not what was seen.
        assert!(!line.contains("Tidal"), "{line}");
    }

    // Nothing the OCR read is in the log, and a row that did not read has its
    // one reason.
    let mut rows = ONE_EACH;
    rows[1].0 = "1x Tattered Banner";
    let mut game = Game::new();
    game.settle_on_runes(&rows, WHOLE);
    let line = logged(&game).remove(0);
    assert!(
        line.contains("; row 2 did not read (no name near enough); 1x Masterwork Rune"),
        "{line}"
    );
    assert!(!game.rig.log().contains("Tattered"));

    // A still list writes no second line.
    game.run(Duration::from_secs(5));
    assert_eq!(logged(&game).len(), 1);
}
