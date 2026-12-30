//! What the app says of the runes a list passes on: the labels' second column,
//! the last list and the log, on a scripted reader ([`common::with_runes`]). The
//! rows are ones a Remnant could offer together by the app's own table; four of
//! the lists are the owner's captures, as they were transcribed.

mod common;

use std::time::Duration;

use common::{feed, market, prices_on, runes_list, Game, LIST, NOW};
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
fn each_row_says_the_rune_it_passes_on_and_the_verdict_on_it() {
    let mut game = Game::new();
    game.settle_on_runes(&ONE_EACH, WHOLE);
    assert_eq!(game.rune_labels(), ONE_EACH_SAID);
    assert_eq!(
        listed(&game),
        [["Oath: good to pass on"], ["Tidal"], ["Arcane"]]
    );
    let runes = game.view().last.runes.unwrap();
    assert_eq!(runes.every_row, None);
    assert_eq!(
        runes.reasons,
        [
            "Oath, good to pass on. Worth it if you can handle more: a monster that summons \
             allies may appear."
        ]
    );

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
    assert_eq!((runes.every_row, runes.reasons), (None, vec![]));
}

/// The list of five in which the owner found it on 2026-12-30: the last row
/// has no quantity in the game. Its place in the log has the reward and the
/// rune, and no row did not read.
#[test]
fn an_uncut_gem_without_a_quantity_names_its_rune() {
    let list = [
        (
            "3x Greater Orb of Transmutation",
            "Volcanic Fire*~ Cold* Adaptive Bond",
        ),
        (
            "1x Uncut Skill Gem (Level 19)",
            "Momentum Fire*~ Electrocuting* Cold Prismatic",
        ),
        ("1x Ward Rune", "Volcanic Fire*~"),
        ("1x Mind Rune", "Volcanic Fire*~"),
        ("Uncut Skill Gem", "Momentum Fire*~"),
    ];
    // While rows may be missing, each row names the rune they share.
    let mut game = Game::new();
    game.settle_on_runes(&list, MORE_BELOW);
    assert_eq!(
        game.rune_labels(),
        [
            "Fire / Cold",
            "Fire / Electrocuting",
            "Fire",
            "Fire",
            "Fire"
        ]
    );
    let labels = game.labels();
    let last = labels.iter().rfind(|l| l.starts_with("No price"));
    assert_eq!(last.unwrap(), "No price / not in the app's data");
    assert!(!labels.iter().any(|l| l == "Can't read this one"));
    assert_eq!(game.view().last.rows[4].reward.text, "Uncut Skill Gem");

    // The whole list, as it was: what all share is said once.
    let mut game = Game::new();
    game.settle_on_runes(&list, WHOLE);
    let said = Some("Every row passes on Fire.".to_string());
    assert_eq!(every_row(&game), said);
    assert_eq!(listed(&game)[4], ["No other rune"]);
    assert!(!game.rune_labels().contains(&"Rune not read".to_string()));
    let line = logged(&game).remove(0);
    let end = "; Uncut Skill Gem (not in the app's data), passes on Fire (fixed)";
    assert!(line.ends_with(end), "{line}");
    assert!(!line.contains("did not read"), "{line}");

    // The control: the gem with a level needs its quantity.
    let mut lost = list;
    lost[1].0 = "Uncut Skill Gem (Level 19)";
    let mut game = Game::new();
    game.settle_on_runes(&lost, WHOLE);
    assert!(logged(&game)[0].contains("row 2 did not read (no quantity)"));
    assert_eq!(game.rune_labels()[1], "Rune not read");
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

/// Two reads settle a list by its rewards, and its runes only when they show the
/// same ones, too.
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
    assert_eq!(game.labels().len(), 3, "the values");
    let none = Vec::<String>::new();
    assert_eq!(game.rune_labels(), none, "they differ in one rune");
    game.show(runes_list(&ONE_EACH, WHOLE));
    game.look();
    assert_eq!(game.rune_labels(), ONE_EACH_SAID);
}

/// The end of a long list and a short one can hold the same rewards; the gold
/// frame in another slot tells their runes apart. The rows join by the rewards.
#[test]
fn a_list_with_other_runes_starts_the_runes_over() {
    let open = (Unseen::Unknown, Unseen::Unknown);
    let elsewhere = [
        (ONE_EACH[1].0, "Adaptive Time* Sky~ Tidal Rebirth"),
        (ONE_EACH[2].0, "Prismatic Wisdom* Sky~ Arcane Rebirth"),
    ];
    let mut game = Game::new();
    game.settle_on_runes(&ONE_EACH, open);
    game.settle_on_runes(&ONE_EACH[1..], open);
    assert_eq!(
        listed(&game)[0],
        ["Oath: good to pass on"],
        "the control: a scroll"
    );
    game.settle_on_runes(&elsewhere, open);
    assert_eq!(
        listed(&game),
        [["Rune not read"], ["Time: good to pass on"], ["Wisdom"]]
    );
    assert_eq!(game.rune_labels(), ["Time / good to pass on", "Wisdom"]);

    // A row whose runes are not read again keeps the ones it had.
    game.settle_on_runes(&[(ONE_EACH[1].0, ""), (ONE_EACH[2].0, "")], open);
    assert_eq!(game.rune_labels(), ["Time / good to pass on", "Wisdom"]);
}

/// A list of four rows, seen three at a time. By the table they pass on Opulent,
/// Arcane, Oath and Tidal.
const LONGER: [(&str, &str); 4] = [
    (
        "1x Ancient Rune of Discovery",
        "Toxic Celestial Sky~ Opulent*",
    ),
    ONE_EACH[2],
    ONE_EACH[0],
    ONE_EACH[1],
];
const TOP: (Unseen, Unseen) = MORE_BELOW;
const BOTTOM: (Unseen, Unseen) = (Unseen::Yes, Unseen::No);

#[test]
fn a_name_refused_after_a_scroll_is_gone_everywhere() {
    let unread = "Rune not read";
    // A patch gave the third row Tidal in Oath's place. Nothing in the first
    // view shows it; the last row does, whose rune is Tidal by the table.
    let mut rows = LONGER;
    rows[2].1 = "Adaptive Death Sky~ Tidal* Celestial";
    let mut game = Game::new();
    game.settle_on_runes(&rows[..3], TOP);
    let named = ["Opulent / take it", "Arcane", "Oath / good to pass on"];
    assert_eq!(game.rune_labels(), named, "what no check can see yet");
    game.settle_on_runes(&rows[1..], BOTTOM);
    assert_eq!(game.rune_labels(), ["Arcane", unread, unread]);
    let left = [["Opulent: take it"], ["Arcane"], [unread], [unread]];
    assert_eq!(listed(&game), left);
    let reasons = game.view().last.runes.unwrap().reasons;
    assert!(!reasons.iter().any(|r| r.contains("Oath")), "{reasons:?}");
    let why = "1x Perfect Orb of Transmutation (none in the hour's data), \
               runes not named: a glyph that contradicts the name";
    let last_line = |game: &Game| logged(game).pop().unwrap();
    assert!(last_line(&game).contains(why), "{}", last_line(&game));

    // Back up, the picture names it again, and the app does not.
    game.settle_on_runes(&rows[..3], TOP);
    assert_eq!(game.rune_labels(), ["Opulent / take it", "Arcane", unread]);
    assert_eq!(listed(&game), left);
    let line = last_line(&game);
    assert!(line.starts_with("list: rows 1 to 3 of 4 read"), "{line}");
    assert!(line.contains(why), "{line}");

    // Opened anew it is another list.
    game.close();
    game.look();
    game.settle_on_runes(&rows[..3], TOP);
    assert_eq!(game.rune_labels(), named);
}

#[test]
fn fixed_runes_that_disagree_after_a_scroll_take_every_name() {
    let unread = "Rune not read";
    // The table has Celestial, not Arcane, in the last row's fixed slot. Every
    // row of that view has an unsure gold frame, which is the reason it gives.
    let last = ("2x Regal Orb", "Cyclonic Celestial*?~");
    let hazy = |k: usize| (FIXED[k].0, FIXED[k].1.replace('*', "*?"));
    let below = [hazy(1), hazy(2), (last.0, last.1.to_string())];
    let mut game = Game::new();
    game.settle_on_runes(&FIXED, TOP);
    assert_eq!(game.rune_labels(), ["Arcane"; 3], "the control");
    game.settle_on_runes(&borrowed(&below), BOTTOM);
    assert_eq!(game.rune_labels(), [unread; 3]);
    assert_eq!(listed(&game), [[unread]; 4], "the row out of view, too");
    let line = logged(&game).pop().unwrap();
    assert_eq!(line.matches("fixed runes that disagree").count(), 3);
    assert!(!line.contains("an unsure gold frame"), "{line}");
    // Back up, each row would have a name again.
    game.settle_on_runes(&FIXED, TOP);
    assert_eq!(game.rune_labels(), [unread; 3]);
    assert_eq!(listed(&game), [[unread]; 4]);
    let line = logged(&game).pop().unwrap();
    assert_eq!(line.matches("fixed runes that disagree").count(), 3);

    // The control: the same unsure frames, and nothing that disagrees.
    let mut game = Game::new();
    game.settle_on_runes(&FIXED, TOP);
    game.settle_on_runes(&borrowed(&below[..2]), BOTTOM);
    assert_eq!(game.rune_labels(), ["Every row passes on / Arcane"]);
}

/// The first look fell into the moment the panel was drawn: rows, and not all of
/// their tiles or marks.
#[test]
fn a_half_drawn_first_look_takes_no_name_for_good() {
    for (half, why) in [
        (
            "Adaptive Time Sky~",
            "another number of tiles than the combination has",
        ),
        (
            "Adaptive Time Sky~ Tidal Rebirth",
            "no gold frame where another row has one",
        ),
        (
            "Adaptive Time Sky Tidal* Rebirth",
            "a row without exactly one fixed tile in the list",
        ),
    ] {
        // Also while the list has more rows than the view.
        for ends in [WHOLE, TOP] {
            let mut game = Game::new();
            let mut rows = ONE_EACH;
            rows[1].1 = half;
            game.script.set(|s| s.open = true);
            game.world().small = 200;
            game.show(runes_list(&rows, ends));
            game.look();
            assert!(!game.up());
            assert!(logged(&game)[0].contains(why), "{:?}", logged(&game));
            // Drawn in full, and the look that shows the same.
            game.show(runes_list(&ONE_EACH, ends));
            game.look();
            assert!(game.up());
            assert_eq!(game.rune_labels(), Vec::<String>::new());
            game.look();
            assert_eq!(game.rune_labels(), ONE_EACH_SAID, "{why}");
            let line = logged(&game).pop().unwrap();
            assert!(!line.contains("not named"), "{line}");
        }
    }
}

/// Two reads that differ in why a rune has no name are alike.
#[test]
fn a_refusal_does_not_keep_a_list_from_settling() {
    // How many looks bring the labels, with these runes in the second row.
    let looks = |runes: [&'static str; 2]| {
        let mut game = Game::new();
        game.script.set(|s| {
            s.same = Some(false);
            s.open = true;
        });
        game.world().small = 200;
        for (n, second) in runes.into_iter().cycle().take(8).enumerate() {
            let mut rows = ONE_EACH;
            rows[1].1 = second;
            game.show(runes_list(&rows, WHOLE));
            game.look();
            if game.up() {
                return Some((n + 1, game.rune_labels()[1].clone()));
            }
        }
        None
    };
    let named = "Adaptive Time Sky~ Tidal* Rebirth";
    let short = "Adaptive Time Sky~ Tidal*";
    let unsure = "Adaptive Time Sky~ Tidal*? Rebirth";
    let after_two = |said: &str| Some((2, said.to_string()));
    assert_eq!(looks([named; 2]), after_two("Tidal"), "the control");
    // One is refused, the other not seen; then two refusals.
    let other_glyph = "Adaptive Time Sky~ Celestial* Rebirth";
    for runes in [
        [short, unsure],
        [unsure, short],
        [short, other_glyph],
        [short; 2],
    ] {
        assert_eq!(looks(runes), after_two("Rune not read"), "{runes:?}");
    }
    // And of the whole list.
    let fixed = [
        "Adaptive~ Time Sky Tidal* Rebirth",
        "Adaptive Time Sky~? Tidal* Rebirth",
    ];
    assert_eq!(looks(fixed), after_two("Rune not read"));
}

#[test]
fn runes_that_differ_after_a_scroll_change_no_value_label() {
    // The same rows with the gold frame in the second slot.
    let elsewhere = LONGER.map(|(text, runes)| {
        let runes = runes.replace('*', "");
        let mut glyphs: Vec<&str> = runes.split(' ').collect();
        let second = format!("{}*", glyphs[1]);
        glyphs[1] = &second;
        (text, glyphs.join(" "))
    });
    let scrolled = |below: &[(&str, &str)]| {
        let mut game = with_their_prices();
        game.settle_on_runes(&LONGER[..3], TOP);
        let above = game.labels();
        assert!(above.contains(&"Highest known / 70 Exalted".to_string()));
        game.settle_on_runes(below, BOTTOM);
        game
    };
    let same = scrolled(&LONGER[1..]);
    let other = scrolled(&borrowed(&elsewhere[1..]));
    // The control: the runes did differ, and started over.
    assert_eq!(
        same.rune_labels(),
        ["Arcane", "Oath / good to pass on", "Tidal"]
    );
    assert_eq!(
        other.rune_labels(),
        [
            "Wisdom",
            "Death / good to pass on",
            "Time / good to pass on"
        ]
    );
    assert_eq!(listed(&other)[0], ["Rune not read"]);

    // The tag, the amounts, the note, and where each stands.
    let whole = ["50 Exalted", "Best / 70 Exalted", "30 Exalted"];
    assert_eq!(other.labels(), whole);
    assert_eq!(same.labels(), whole);
    let (same, other) = (same.view(), other.view());
    assert_eq!(same.labels.unwrap().items, other.labels.unwrap().items);
    assert_eq!(same.last.result, other.last.result);
    assert_eq!(same.last.because, other.last.because);
    assert_eq!(other.last.rows.len(), 4);
    for (a, b) in same.last.rows.iter().zip(&other.last.rows) {
        let without_runes = |row: &eh_app::view::ListRow| eh_app::view::ListRow {
            runes: vec![],
            ..row.clone()
        };
        assert_eq!(without_runes(a), without_runes(b));
    }
}

// ---------------------------------------------------------------------------
// The rewards settle without the runes.

/// [`ONE_EACH`] with other runes in the second row.
fn second(runes: &'static str) -> [(&'static str, &'static str); 3] {
    let mut rows = ONE_EACH;
    rows[1].1 = runes;
    rows
}
const UNSURE: &str = "Adaptive Time Sky~ Tidal*? Rebirth";
/// Too few tiles: the picture contradicts the table.
const SHORT: &str = "Adaptive Time Sky~ Tidal*";
/// The gold frame in the second slot of every row: other names.
const ELSEWHERE: [(&str, &str); 3] = [
    (ONE_EACH[0].0, "Adaptive Death* Sky~ Oath Celestial"),
    (ONE_EACH[1].0, "Adaptive Time* Sky~ Tidal Rebirth"),
    (ONE_EACH[2].0, "Prismatic Wisdom* Sky~ Arcane Rebirth"),
];
const ELSEWHERE_SAID: [&str; 3] = [
    "Death / good to pass on",
    "Time / good to pass on",
    "Wisdom",
];
const UNREAD: &str = "Rune not read";

/// Whether another picture of the list is said to show the same rows with other
/// marks, or has to be read in full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Differing {
    InMarks,
    InFull,
}
const EITHER: [Differing; 2] = [Differing::InMarks, Differing::InFull];

/// Opens the panel with these rows, and does not look yet. From then on another
/// picture differs as told.
fn opened(game: &Game, rows: &[(&str, &str)], ends: (Unseen, Unseen), differing: Differing) {
    game.show(runes_list(rows, ends));
    game.script.set(|s| {
        s.open = true;
        s.same_rows = (differing == Differing::InMarks).then_some(true);
    });
    game.world().small = 200;
}

/// Another picture with these rows, and one look at it.
fn look_at(game: &mut Game, rows: &[(&str, &str)]) {
    game.show(runes_list(rows, WHOLE));
    game.look();
}

/// Whether each view sent since the first `from` had labels.
fn labels_sent_since(game: &Game, from: usize) -> Vec<bool> {
    let views = game.rig.shell.views();
    views[from..].iter().map(|v| v.labels.is_some()).collect()
}

fn waits_logged(game: &Game) -> usize {
    let line = "watch: the runes of the open list did not read alike twice in 5 seconds; \
                its rows say Rune not read";
    game.rig.log().matches(line).count()
}

/// Prices for the rows of [`LONGER`].
fn with_their_prices() -> Game {
    let game = Game::before_the_prices(NOW, prices_on());
    let league = "Conquerors of Wraeclast";
    let of = |(row, paid): (&(&str, &str), u64)| {
        market(league, row.0.strip_prefix("1x ").unwrap(), 10, paid)
    };
    let markets = LONGER.iter().zip([90, 500, 700, 300]).map(of);
    game.rig.answer(&feed(markets.collect()));
    game
}

#[test]
fn runes_that_differ_between_two_looks_do_not_delay_the_value_labels() {
    for differing in EITHER {
        for ends in [WHOLE, MORE_BELOW] {
            // The control: the same rewards without a tile.
            let mut without = with_their_prices();
            without.settle_on_runes(&ONE_EACH.map(|(text, _)| (text, "")), ends);
            let tag = if ends == WHOLE {
                "Best"
            } else {
                "Highest known"
            };
            assert!(without.labels().contains(&format!("{tag} / 70 Exalted")));

            let mut game = with_their_prices();
            opened(&game, &second(UNSURE), ends, differing);
            game.look();
            assert!(!game.up(), "one look is not enough");
            game.show(runes_list(&ONE_EACH, ends));
            game.look();
            assert_eq!(game.labels(), without.labels(), "{differing:?}, {ends:?}");
            assert_eq!(game.rune_labels(), Vec::<String>::new());
            assert_eq!(game.status(), without.status());

            let (view, control) = (game.view(), without.view());
            assert_eq!(view.labels.unwrap().items, control.labels.unwrap().items);
            assert_eq!(view.last.result, control.last.result);
            assert_eq!(view.last.because, control.last.because);
            assert_eq!(view.last.runes, None);
            let rewards = |rows: Vec<eh_app::view::ListRow>| -> Vec<_> {
                let row = |r: eh_app::view::ListRow| (r.tag, r.reward, r.value, r.detail);
                rows.into_iter().map(row).collect()
            };
            assert!(view.last.rows.iter().all(|row| row.runes.is_empty()));
            assert_eq!(rewards(view.last.rows), rewards(control.last.rows));
        }
    }
}

#[test]
fn a_mark_that_never_reads_the_same_twice_leaves_the_value_labels_up() {
    let unsettled = "! Can't read the list: 5 seconds of reads, no two alike. Open it again for \
                     another try.";
    for differing in EITHER {
        for pair in [[second(UNSURE), ONE_EACH], [ELSEWHERE, ONE_EACH]] {
            let mut game = with_their_prices();
            opened(&game, &pair[0], WHOLE, differing);
            game.look();
            look_at(&mut game, &pair[1]);
            let (labels, sent) = (game.labels(), game.rig.shell.views().len());
            let end = game.clock() + Duration::from_secs(30);
            let mut k = 0;
            while game.clock() < end {
                k += 1;
                game.show(runes_list(&pair[k % 2], WHOLE));
                // The look, and the ticks between it and the next.
                for _ in 0..5 {
                    let wait = game.tick();
                    game.pass(wait);
                    assert_eq!(game.labels(), labels, "{differing:?}, look {k}");
                    assert_ne!(game.status(), unsettled);
                }
            }
            assert!(k >= 60, "{k} looks");
            if differing == Differing::InMarks {
                assert!(labels_sent_since(&game, sent).iter().all(|up| *up));
            }
        }
    }

    // The control: rewards that alternate.
    let mut game = Game::new();
    opened(&game, &ONE_EACH[..2], WHOLE, Differing::InFull);
    for k in 0..11 {
        assert_ne!(game.status(), unsettled, "look {k}");
        look_at(&mut game, &ONE_EACH[k % 2..][..2]);
        assert!(!game.up());
    }
    assert_eq!(game.status(), unsettled);
}

#[test]
fn rune_labels_wait_for_two_looks_that_agree_on_the_runes() {
    for differing in EITHER {
        let mut game = Game::new();
        opened(&game, &ONE_EACH, WHOLE, differing);
        game.look();
        assert!(!game.up());
        assert!(logged(&game)[0].contains("passes on Tidal"), "it is known");
        for runes in [UNSURE, ONE_EACH[1].1] {
            look_at(&mut game, &second(runes));
            assert_eq!(game.labels().len(), 3, "the values");
            assert_eq!(game.rune_labels(), Vec::<String>::new());
            assert_eq!(game.view().last.runes, None);
            assert_eq!(listed(&game), vec![Vec::<String>::new(); 3]);
        }
        look_at(&mut game, &ONE_EACH);
        assert_eq!(game.rune_labels(), ONE_EACH_SAID, "{differing:?}");
        assert_eq!(listed(&game)[1], ["Tidal"]);
    }
}

#[test]
fn a_settled_list_whose_runes_flicker_keeps_its_value_labels() {
    for differing in EITHER {
        let mut game = Game::new();
        opened(&game, &ONE_EACH, WHOLE, differing);
        game.look();
        look_at(&mut game, &ONE_EACH);
        let (labels, sent) = (game.labels(), game.rig.shell.views().len());
        let items = game.view().labels.unwrap().items;
        assert_eq!(game.rune_labels(), ONE_EACH_SAID);

        // A mark that was not seen: nothing goes.
        for k in 0..24 {
            look_at(&mut game, &second([UNSURE, ONE_EACH[1].1][k % 2]));
            assert_eq!(game.labels(), labels);
            assert_eq!(game.rune_labels(), ONE_EACH_SAID, "{differing:?}, look {k}");
            assert_eq!(listed(&game)[1], ["Tidal"]);
        }
        // Another name: all of them go, once, and the values stay.
        let mut shown = Vec::new();
        for _ in 0..4 {
            look_at(&mut game, &ELSEWHERE);
            assert_eq!(game.view().labels.unwrap().items, items);
            shown.push(game.rune_labels());
        }
        assert_eq!(shown[0], Vec::<String>::new());
        assert!(
            shown[1..].iter().all(|said| *said == ELSEWHERE_SAID),
            "{shown:?}"
        );
        assert_eq!(waits_logged(&game), 0);
        if differing == Differing::InMarks {
            assert!(labels_sent_since(&game, sent).iter().all(|up| *up));
            // The window is as wide as what stands in it.
            let calls = common::lock(&game.rig.shell.window_calls).clone();
            assert_eq!(calls, ["show", "move", "move"]);
        }
    }
}

#[test]
fn a_refusal_lifts_only_on_a_look_that_settled_for_runes() {
    let refused = "runes not named: another number of tiles than the combination has";
    for differing in EITHER {
        // The rewards settle on the second look, and the runes do not.
        let mut game = Game::new();
        opened(&game, &second(SHORT), WHOLE, differing);
        game.look();
        look_at(&mut game, &ONE_EACH);
        assert!(game.up());
        let line = logged(&game).pop().unwrap();
        assert!(line.contains(refused) && !line.contains("Tidal"), "{line}");
        look_at(&mut game, &ONE_EACH);
        assert_eq!(game.rune_labels(), ONE_EACH_SAID, "{differing:?}");
        assert!(logged(&game).pop().unwrap().contains("passes on Tidal"));

        // Both settled with the refusal; no single look takes it away.
        let mut game = Game::new();
        opened(&game, &second(SHORT), WHOLE, differing);
        game.look();
        look_at(&mut game, &second(SHORT));
        let without = [ONE_EACH_SAID[0], UNREAD, ONE_EACH_SAID[2]];
        assert_eq!(game.rune_labels(), without);
        for runes in [ONE_EACH[1].1, UNSURE, ONE_EACH[1].1] {
            look_at(&mut game, &second(runes));
            assert_eq!(game.rune_labels(), without, "{differing:?}: {runes}");
        }
        look_at(&mut game, &ONE_EACH);
        assert_eq!(game.rune_labels(), ONE_EACH_SAID, "{differing:?}");
    }
}

#[test]
fn the_first_value_label_comes_as_soon_with_runes_as_without() {
    let none = ONE_EACH.map(|(text, _)| (text, ""));
    // The first two looks, and what they cost until the labels were up.
    let first_label = |looks: [&[(&str, &str)]; 2], another: bool, differing: Differing| {
        let mut game = Game::new();
        opened(&game, looks[0], WHOLE, differing);
        let start = game.clock();
        for look in 1.. {
            assert!(look < 9, "the labels never came");
            game.tick();
            if game.up() {
                return (look, game.clock() - start, game.spent());
            }
            game.pass(eh_app::watch::LOOK_EVERY);
            if another {
                game.show(runes_list(looks[1], WHOLE));
            }
        }
        unreachable!()
    };
    let half = eh_app::watch::LOOK_EVERY;
    // The picture stands still, but for the marks.
    let still = Differing::InMarks;
    assert_eq!(first_label([&none; 2], false, still), (2, half, (1, 2, 1)));
    assert_eq!(
        first_label([&ONE_EACH; 2], false, still),
        (2, half, (1, 2, 1))
    );
    for rows in [second(UNSURE), second(SHORT), ELSEWHERE] {
        let differ = first_label([&ONE_EACH, &rows], true, still);
        assert_eq!(differ, (2, half, (1, 2, 1)), "{rows:?}");
    }
    // Every look shows another picture, and is read.
    let full = Differing::InFull;
    let read = (2, half, (1, 2, 2));
    assert_eq!(first_label([&none; 2], true, full), read);
    assert_eq!(first_label([&ONE_EACH; 2], true, full), read);
    let differ = first_label([&ONE_EACH, &second(UNSURE)], true, full);
    assert_eq!(differ, read);
}

#[test]
fn a_list_whose_runes_differ_is_not_read_or_logged_again_and_again() {
    for pair in [
        [ONE_EACH, second(UNSURE)],
        [ONE_EACH, ELSEWHERE],
        [second(UNSURE), second(SHORT)],
        [ELSEWHERE, second(SHORT)],
    ] {
        for settled in [false, true] {
            for differing in EITHER {
                let mut game = Game::new();
                opened(&game, &pair[0], WHOLE, differing);
                game.spent();
                let mut looks = 1;
                game.look();
                if settled {
                    game.look();
                    looks += 1;
                }
                let mut lines = Vec::new();
                for k in 1..=60 {
                    look_at(&mut game, &pair[k % 2]);
                    looks += 1;
                    if k == 12 {
                        lines = logged(&game);
                    }
                }
                let what = format!("{:?}, {settled}, {differing:?}", pair.map(|rows| rows[1].1));
                let (small, list, ocr) = game.spent();
                assert_eq!((small, list), (1, looks), "{what}");
                if differing == Differing::InMarks {
                    assert_eq!(ocr, 1, "{what}");
                }
                assert_eq!(logged(&game), lines, "{what}");
                let mut once = lines.clone();
                once.sort();
                once.dedup();
                assert_eq!(once.len(), lines.len(), "{what}: {lines:?}");
                assert!(lines.len() <= 4, "{what}: {lines:?}");
                assert!(waits_logged(&game) <= 1, "{what}");
            }
        }
    }

    // The rows are compared with the copy whose text was read, not with the one
    // whose marks were looked at last.
    let mut game = Game::new();
    opened(&game, &ONE_EACH, WHOLE, Differing::InMarks);
    game.look();
    let read = game.world().list;
    look_at(&mut game, &second(UNSURE));
    game.script.set(|s| s.same_rows = None);
    game.world().list = read;
    game.look();
    assert_eq!(game.spent(), (1, 3, 1));
    assert!(game.up());
    // The control: any other picture is read.
    look_at(&mut game, &ONE_EACH);
    assert_eq!(game.spent(), (0, 1, 1));
}

/// The reader takes the picture for the same rows, and the look at the marks
/// finds others: then they are read, as any other rows.
#[test]
fn a_look_at_the_marks_that_finds_other_rows_reads_them() {
    let mut cut = runes_list(&ONE_EACH, WHOLE);
    if let eh_app::eh_watch::ListRead::List(list) = &mut cut {
        list.rows[2].whole = false;
        list.rows[2].tiles.clear();
    }
    for other in [runes_list(&TWO[..2], WHOLE), cut] {
        let mut game = Game::new();
        opened(&game, &ONE_EACH, WHOLE, Differing::InMarks);
        game.look();
        game.look();
        assert_eq!(game.rune_labels(), ONE_EACH_SAID);
        game.spent();
        game.show(other);
        game.look();
        assert!(!game.up());
        assert_eq!(game.spent(), (0, 1, 1));
        game.look();
        assert_eq!(game.labels().len(), 2);
        assert!(game.status().starts_with("2 labels "));
    }
    // No list there at all: it is closed.
    let mut game = Game::new();
    opened(&game, &ONE_EACH, WHOLE, Differing::InMarks);
    game.look();
    game.look();
    game.close();
    game.look();
    assert!(!game.up());
    assert!(game.status().starts_with("Ready"), "{}", game.status());
}

#[test]
fn a_contradicted_name_goes_while_the_value_labels_stay() {
    for (runes, why, left) in [
        (
            "Adaptive Time Sky~ Celestial* Rebirth",
            "a glyph that contradicts the name",
            [ONE_EACH_SAID[0], UNREAD, ONE_EACH_SAID[2]],
        ),
        (
            SHORT,
            "another number of tiles than the combination has",
            [ONE_EACH_SAID[0], UNREAD, ONE_EACH_SAID[2]],
        ),
        // The whole list.
        (
            "Adaptive~ Time Sky Tidal* Rebirth",
            "fixed tiles in different slots",
            [UNREAD; 3],
        ),
    ] {
        for differing in EITHER {
            let mut game = Game::new();
            opened(&game, &ONE_EACH, WHOLE, differing);
            game.look();
            look_at(&mut game, &ONE_EACH);
            let (labels, lines) = (game.labels(), logged(&game).len());
            let sent = game.rig.shell.views().len();
            assert_eq!(game.rune_labels(), ONE_EACH_SAID);

            look_at(&mut game, &second(runes));
            assert_eq!(game.labels(), labels, "{why}");
            assert_eq!(game.rune_labels(), left, "{differing:?}: {why}");
            assert_eq!(listed(&game)[1], [UNREAD]);
            let logs = logged(&game);
            assert_eq!(logs.len(), lines + 1, "{logs:?}");
            assert!(logs.last().unwrap().contains(why), "{logs:?}");
            // No single look brings it back.
            look_at(&mut game, &ONE_EACH);
            assert_eq!(game.labels(), labels);
            assert_eq!(game.rune_labels(), left, "{differing:?}: {why}");
            if differing == Differing::InMarks {
                assert!(labels_sent_since(&game, sent).iter().all(|up| *up));
            }
        }
    }
}

#[test]
fn runes_that_do_not_settle_say_so_after_five_seconds() {
    for differing in EITHER {
        let mut game = Game::new();
        opened(&game, &ONE_EACH, WHOLE, differing);
        game.look();
        let mut said = Vec::new();
        for k in 1..=30 {
            look_at(&mut game, &second([ONE_EACH[1].1, UNSURE][k % 2]));
            assert!(game.status().starts_with("3 labels "), "{}", game.status());
            said.push(game.rune_labels());
        }
        // Looks half a second apart: the eleventh is 5 seconds after the first.
        let nothing = Vec::<String>::new();
        assert!(said[..9].iter().all(|s| *s == nothing), "{said:?}");
        assert!(said[9..].iter().all(|s| *s == [UNREAD; 3]), "{said:?}");
        assert_eq!(listed(&game), [[UNREAD]; 3]);
        let runes = game.view().last.runes.unwrap();
        assert_eq!((runes.every_row, runes.reasons), (None, vec![]));
        assert_eq!(waits_logged(&game), 1);

        // The last look had the name; one more like it.
        look_at(&mut game, &ONE_EACH);
        assert_eq!(game.rune_labels(), ONE_EACH_SAID, "{differing:?}");

        // Another wait has a time and a line of its own.
        for k in 0..=10 {
            assert_eq!(waits_logged(&game), 1, "look {k}");
            look_at(&mut game, &[ELSEWHERE, ONE_EACH][k % 2]);
        }
        assert_eq!(game.rune_labels(), [UNREAD; 3]);
        assert_eq!(waits_logged(&game), 2);
    }

    // The wait begins with the rows on the screen, not with the scroll that led
    // to them: one late mark after it does not say that a rune did not read.
    let mut game = Game::new();
    opened(&game, &ONE_EACH, WHOLE, Differing::InFull);
    for k in 0..14 {
        look_at(&mut game, &ONE_EACH[k % 2..][..2]);
    }
    look_at(&mut game, &second(UNSURE));
    look_at(&mut game, &ONE_EACH);
    assert!(game.up());
    assert_eq!(game.rune_labels(), Vec::<String>::new());
    assert_eq!(waits_logged(&game), 0);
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
