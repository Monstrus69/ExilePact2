//! *Show tiers without a craft*: the labels on the game's reveal window (the
//! Well of Souls) while no craft is guided, through `App` with a recording
//! fake shell and a fake screen, the watch ticked by hand on a clock the test
//! moves (`tests/common/reveal.rs`). The options' texts are the data's own,
//! at rolls of ours; how a tier comes from the text alone is `ch-watch`'s to
//! prove (`crates/ch-watch/tests/reveal.rs`).
//!
//! The first two tests pin what the app does without the feature: with the
//! switch off nothing of it runs, and a guided craft is the same with it on.

mod common;

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ch_app::ch_engine::{GuideError, Target};
use ch_app::{
    App, AppConfig, ClientRect, CraftMode, GameWindow, GuideStatusView, OcrReadiness,
    RevealBadgeKind, RevealPlace, ScreenSetup, StatusKind, Store, TooltipRead, WatchFailure,
    BLACK_IN_A_ROW, LOOK_EVERY, READ_EVERY, WATCH_STOP_DEADLINE,
};
use common::reveal::{status, *};
use common::*;
use serde_json::{json, Value};

/// A belt's third tier of nine, or the second of eight on what else can have
/// the option beside it in these tests.
const REGENERATION: &str = "15 Life Regeneration per second";

/// The saved settings with the switch as `on`.
fn saved(on: Value) -> Option<Value> {
    Some(json!({ "schema": 1, "reveal_without_craft": on }))
}

/// The app with the switch on and no craft.
fn watching() -> Craft {
    Craft::none(saved(json!(true)))
}

/// Ends the craft guided now.
fn end(c: &Craft) {
    let view = c.app.end_craft();
    assert_ne!(view.craft.mode, CraftMode::Guiding, "{:?}", view.status);
}

/// Turns one switch of the Settings window.
fn turn(c: &Craft, key: &str, on: bool) {
    c.app.update_settings(&json!({ key: on })).unwrap();
}

/// The window shows `options` in place of a set that was read, whose text is
/// read again only now and then ([`ch_app::REVEAL_TEXT_EVERY`]).
fn offer_next(c: &Craft, options: &[&str]) {
    c.open(options);
    c.ticks(6);
}

/// The `diag.log` lines so far that say `what`.
fn said(c: &Craft, what: &str) -> usize {
    let log = diag_lines(c.tmp.path());
    log.iter().filter(|l| l.contains(what)).count()
}

/// The note under the switch, by the Settings view; the last one sent to that
/// window has the same.
fn note(c: &Craft) -> Option<String> {
    let note = c.app.get_app_settings().reveal_without_craft_note;
    if let Some(sent) = c.shell.rec().app_settings.last() {
        assert_eq!(sent.reveal_without_craft_note, note, "the last view sent");
    }
    note.map(|n| {
        assert_eq!(n.kind, StatusKind::Error);
        n.text
    })
}

fn failure(call: &str) -> WatchFailure {
    WatchFailure {
        call: call.to_string(),
        error: "os error 5".to_string(),
    }
}

// -- the baseline ------------------------------------------------------------

/// Baseline (1.0.8): with the switch off, never saved or saved as anything but
/// `true`, an open reveal window with no craft guided is not looked at, whatever
/// the player does short of starting a craft: no call of the screen, no line, no
/// label.
#[test]
fn off_by_default_and_off_nothing_is_read_baseline() {
    let settings = [
        None,
        Some(json!({ "schema": 1 })),
        saved(json!(false)),
        saved(json!(null)),
        saved(json!("true")),
        saved(json!(1)),
    ];
    for saved in settings {
        let c = Craft::none(saved.clone());
        c.screen.show(tooltip_of(&reveal_belt("belt-unrevealed")));
        c.offer(&[CHARMS, ARMOUR_T2]);
        // The item is planned, and the craft window used.
        c.app.grab_text(Some(&reveal_belt("belt-unrevealed")));
        c.ticks(2);
        c.app.choose_route(SLAM);
        c.app
            .update_settings(&json!({ "overlay_position": "top-left" }))
            .unwrap();
        c.ticks(4);
        let (calls, asked) = (c.screen.calls(), c.screen.ocr_checks());
        assert_eq!((calls, asked, c.screen.reads()), (0, 0, 0), "{saved:?}");
        assert_eq!(c.screen.looks(), [], "{saved:?}");
        assert_eq!(c.badges(), None, "{saved:?}");
        assert_eq!(c.log(), Vec::<String>::new(), "{saved:?}");
        let watch: Vec<String> = diag_lines(c.tmp.path())
            .into_iter()
            .filter(|l| l.starts_with("watch:"))
            .collect();
        assert_eq!(watch, ["watch: idle (not guiding)"], "{saved:?}");
        let rec = c.shell.rec();
        assert!(rec.reveal.is_empty() && rec.reveal_placed.is_empty());
        assert!(rec.overlay.is_empty() && rec.placed.is_empty());
    }

    // The control: the same screen, once a craft is guided.
    let c = Craft::prefix();
    c.offer(&[CHARMS, ARMOUR_T2]);
    assert_eq!(c.screen.looks().len(), 2);
    assert!(c.badges().is_some());
}

/// Baseline: a guided craft from its start to its end, hovers, options, a
/// reroll, an unread option and a finished craft among it, gives the same
/// views, the same looks and the same log with the switch on as with it off.
#[test]
fn a_guided_craft_is_unchanged_by_the_switch() {
    let craft = |on: bool| {
        let item = reveal_belt("belt-unrevealed");
        let wanted = [LIFE, ARMOUR, FIRE];
        let c = Craft::on(&item, &wanted, &[], saved(json!(on)));
        // What the app does before the craft is no part of this.
        let from = diag_lines(c.tmp.path()).len();
        let mut views = vec![c.view()];
        let mut step = |c: &Craft| views.push(c.view());
        c.tick();
        step(&c);
        c.screen.show(tooltip_of(&item));
        c.ticks(2);
        step(&c);
        for set in [
            &[CHARMS, ARMOUR_T2][..],
            &[ARMOUR_T3, FLASKS, CHARMS],
            &[ARMOUR_T2, GARBLED],
            &[REMNANTS, ARMOUR_T2],
        ] {
            c.open(set);
            for _ in 0..4 {
                c.tick();
                step(&c);
            }
        }
        c.screen.show(ch_app::TooltipRead::Black);
        c.screen.open(None);
        c.ticks(11);
        step(&c);
        c.screen.show(ch_app::TooltipRead::NoTooltip);
        c.end_minute();
        c.app
            .update_settings(&json!({ "show_cost": true }))
            .unwrap();
        c.offer(&[CHARMS, ARMOUR_T2]);
        step(&c);
        // The option is taken: the craft is done, and stays guided.
        c.app.grab_text(Some(&reveal_belt("belt-revealed-armour")));
        c.ticks(4);
        step(&c);
        let mut log = diag_lines(c.tmp.path()).split_off(from);
        for line in &mut log {
            // How long a minute's calls took is the machine's.
            if let Some((before, after)) = line.split_once("busy ") {
                let after = after.split_once(" ms").unwrap().1;
                *line = format!("{before}{after}");
            }
        }
        let rec = c.shell.rec();
        let shell = (
            rec.reveal.clone(),
            rec.reveal_placed.clone(),
            rec.overlay.clone(),
            rec.placed.clone(),
        );
        drop(rec);
        let calls = (
            c.screen.calls(),
            c.screen.reads(),
            c.screen.looks(),
            c.screen.ocr_checks(),
        );
        (views, log, shell, calls)
    };
    let (on, off) = (craft(true), craft(false));
    assert!(off.1.iter().any(|l| l == "reveal: badges shown"));
    assert!(off.0.iter().any(|v| v.reveal.is_some()));
    assert_eq!(on.1, off.1, "the log");
    assert_eq!(on.0, off.0, "the views");
    assert_eq!(on.2, off.2, "what the shell was told");
    assert_eq!(on.3, off.3, "what the screen was asked");
}

// -- the labels --------------------------------------------------------------

/// With the switch on and no craft, each option gets its tier once the set was
/// read twice alike; nothing of a craft shows.
#[test]
fn tiers_are_shown_without_a_craft() {
    // With no item, and with one that is only planned.
    for planned in [false, true] {
        let c = watching();
        if planned {
            c.app.grab_text(Some(&reveal_belt("belt-unrevealed")));
        }
        c.open(&[CHARMS, ARMOUR_T2]);
        c.tick();
        assert_eq!(c.badges(), None, "read once");
        c.tick();
        assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);
        let reveal = c.badges().unwrap();
        assert_eq!(reveal.place, RevealPlace::PanelRight);
        for badge in &reveal.badges {
            assert_eq!(badge.kind, RevealBadgeKind::Plain);
            assert_eq!((&badge.tag, &badge.fact), (&None, &None));
        }
        assert_eq!(
            c.log(),
            [
                "watch: reveal window only (no craft)",
                "reveal: looking",
                "reveal: window found",
                "reveal: options T1/1, T2/10",
                "reveal: tiers only (no craft)",
                "reveal: badges shown",
            ]
        );
        assert_eq!(said(&c, "watch: idle"), 0);
        assert_eq!(said(&c, "watch: on (OCR en-US)"), 1);
        assert_eq!(said(&c, "watch: game window 2560x1440"), 1);
        // They stay while the window does, and nothing more is said.
        let lines = diag_lines(c.tmp.path()).len();
        c.ticks(6);
        assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);
        assert_eq!(diag_lines(c.tmp.path()).len(), lines);
        let view = c.view();
        assert!(!view.overlay.visible && view.overlay.guide.is_none());
        let rec = c.shell.rec();
        assert_eq!(rec.reveal, [true]);
        assert!(rec.overlay.is_empty() && rec.placed.is_empty());
    }

    // Another class's options, two of three with a tier of their own.
    let c = watching();
    c.offer(&[
        "+30% to Fire Resistance",
        STRENGTH_DEXTERITY,
        "+20 to Strength",
    ]);
    assert_eq!(c.words(), ["T4 of 8", "T1 of 1", "T5 or T6"]);

    // There is no overlay to stay clear of: where it would stand, labels may.
    let c = watching();
    c.screen
        .open(Some(FakeReveal::of(&[CHARMS, ARMOUR_T2]).no_room_beside()));
    c.ticks(2);
    assert_eq!(c.badges().unwrap().place, RevealPlace::PanelRight);

    // A set that may miss an option is labelled beside the panel alone, and
    // where that has no room only the log says so.
    let c = watching();
    let mut window = FakeReveal::of(&[CHARMS, ARMOUR_T2]);
    window.at = (10, 300);
    window.row = (2540, 80);
    window.complete = false;
    c.screen.open(Some(window.clone()));
    c.ticks(2);
    assert_eq!(c.badges(), None);
    assert_eq!(said(&c, "reveal: badges hidden (no room)"), 1);
    assert_eq!(
        said(&c, "reveal: options T1/1, T2/10 (may be incomplete)"),
        1
    );
    window.complete = true;
    c.screen.open(Some(window));
    c.ticks(4);
    assert_eq!(c.badges().unwrap().place, RevealPlace::RowRight);
}

fn refusal() -> GuideError {
    GuideError::UnknownStep {
        step: "reveal".to_string(),
    }
}

/// Nothing is recommended, whatever *Show average cost* says and with prices
/// at hand, and turning it changes nothing on the screen.
#[test]
fn no_advice_without_a_craft() {
    for cost in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        save_settings(
            tmp.path(),
            &json!({ "schema": 1, "reveal_without_craft": true, "show_cost": cost }),
        );
        let shell = FakeShell::default();
        shell.answer_feed(Ok(priced_hour(ch_app::DEFAULT_TRADE_LEAGUE, &[], &[])));
        let screen = FakeScreen::in_front();
        screen.sees(&shell);
        let (app, ms) = start_watching(tmp.path(), &shell, &screen);
        if cost {
            wait_until("the prices", || {
                let log = diag_lines(tmp.path());
                log.iter().any(|l| l.starts_with("prices: read"))
            });
        }
        let c = Craft {
            tmp,
            shell,
            screen,
            app,
            ms,
        };
        // Were the engine asked, it would refuse, and say so.
        c.app.set_reveal_refusal(Some(refusal()));
        c.app.grab_text(Some(&reveal_belt("belt-unrevealed")));
        c.offer(&[CHARMS, ARMOUR_T2]);
        let plain = |c: &Craft| {
            let view = c.view();
            assert!(view.craft.guiding.is_none() && view.overlay.guide.is_none());
            let reveal = c.badges().expect("badges");
            for b in &reveal.badges {
                assert_eq!(b.kind, RevealBadgeKind::Plain);
                assert_eq!((&b.tag, &b.fact), (&None, &None));
            }
            for word in ["pick", "not ranked", "equal", "best"] {
                assert!(!c.log().iter().any(|l| l.contains(word)), "{word}");
            }
            reveal
        };
        let before = plain(&c);
        let (log, placed) = (c.log(), c.shell.rec().reveal_placed.len());
        turn(&c, "show_cost", !cost);
        assert_eq!(plain(&c), before, "at once");
        c.ticks(4);
        turn(&c, "show_cost", cost);
        c.ticks(4);
        assert_eq!(plain(&c), before);
        assert_eq!(c.log(), log);
        let rec = c.shell.rec();
        assert_eq!(
            (rec.reveal_placed.len(), &rec.reveal[..]),
            (placed, &[true][..])
        );
    }

    // The control: with a craft guided the same refusal is met.
    let c = Craft::prefix();
    c.app.set_reveal_refusal(Some(refusal()));
    c.offer(&[CHARMS, ARMOUR_T2]);
    assert_eq!(said(&c, "not ranked"), 2);
}

/// An option whose roll is one tier on one item and another on the next names
/// both, on its label and in the log.
#[test]
fn two_possible_tiers_are_both_shown() {
    let c = watching();
    c.offer(&[IGNITE, REGENERATION, GARBLED]);
    assert_eq!(c.words(), ["T1 of 1", "T2 or T3", "Can't read this one"]);
    assert_eq!(said(&c, "reveal: options T1/1, T2/8 or T3/9, unread"), 1);

    // By itself it may be on more items; two tiers of one modifier keep its
    // count.
    for (option, words) in [
        (REGENERATION, "T1 to T5"),
        (ARMOUR_T3, "T2 or T3"),
        (FLASKS, "T1 or T2 of 2"),
    ] {
        let c = watching();
        c.offer(&[option]);
        assert_eq!(c.words(), [words]);
    }
}

/// An option nobody can read says so and takes nothing from the others; one
/// that turns unread under the pointer keeps what was read of it.
#[test]
fn an_unread_option_says_so_and_the_others_keep_their_tiers() {
    let c = watching();
    c.offer(&[CHARMS, GARBLED, ARMOUR_T2]);
    assert_eq!(c.words(), ["T1 of 1", "Can't read this one", "T2 of 10"]);
    let kinds: Vec<_> = (c.badges().unwrap().badges.iter())
        .map(|b| b.kind)
        .collect();
    use RevealBadgeKind::{Plain, Unread};
    assert_eq!(kinds, [Plain, Unread, Plain]);
    assert_eq!(said(&c, "reveal: options T1/1, unread, T2/10"), 1);
    assert_eq!(said(&c, "reveal: tiers only (no craft)"), 1);

    offer_next(&c, &[GARBLED, GARBLED, ARMOUR_T2]);
    assert_eq!(c.words(), ["T1 of 1", "Can't read this one", "T2 of 10"]);
    // Read at last, it gets its tier.
    offer_next(&c, &[CHARMS, FLASKS, ARMOUR_T2]);
    assert_eq!(c.words(), ["T1 of 1", "T1 or T2 of 2", "T2 of 10"]);

    // Read only now and then, it never settles: after six reads it counts as
    // unread.
    let c = watching();
    c.take_turns(6, &[&[CHARMS, ARMOUR_T2], &[CHARMS, GARBLED]]);
    assert_eq!(c.words(), ["T1 of 1", "Can't read this one"]);
}

/// Where no option was read, or no one item could offer them all, there is no
/// label at all: not one that says the option does not fit an item.
#[test]
fn no_labels_when_no_tier_is_known() {
    for (options, list, why) in [
        (&[GARBLED, GARBLED][..], "unread, unread", "no option read"),
        (
            &[CHARMS, REMNANTS, ARMOUR_T2],
            "T1/1, T1/1, T1/11 or T2/10",
            "no one item fits",
        ),
    ] {
        let c = watching();
        c.offer(options);
        c.ticks(3);
        assert_eq!(c.badges(), None);
        assert!(c.shell.rec().reveal.is_empty() && c.shell.rec().reveal_placed.is_empty());
        assert_eq!(
            c.log()[3..],
            [
                format!("reveal: options {list}"),
                format!("reveal: no tiers ({why})"),
                "reveal: badges hidden (no tiers)".to_string(),
            ]
        );
        // The next set is labelled, and a set without tiers after it takes
        // those labels down.
        offer_next(&c, &[CHARMS, ARMOUR_T2]);
        assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);
        if why == "no one item fits" {
            offer_next(&c, options);
            assert_eq!(c.badges(), None);
            assert_eq!(said(&c, "reveal: badges hidden (no tiers)"), 2);
        }
    }
}

// -- when it looks -----------------------------------------------------------

/// Without a craft no look asks for the tooltips, whatever is hovered.
#[test]
fn no_tooltip_is_read_without_a_craft() {
    let c = watching();
    c.screen.show(tooltip_of(&reveal_belt("belt-unrevealed")));
    c.ticks(3);
    c.offer(&[CHARMS, ARMOUR_T2]);
    let looks = c.screen.looks();
    assert_eq!(looks.len(), 5);
    assert!(looks.iter().all(|ask| !ask.tooltips));
    assert_eq!(c.screen.reads(), 0);
    assert_eq!(said(&c, "watch: tooltip"), 0);
    // The text is asked for until the set stands, then only now and then.
    let text = |from: usize| c.screen.looks()[from..].iter().filter(|a| a.text).count();
    assert_eq!(text(0), 5);
    c.ticks(8);
    assert!((1..8).contains(&text(5)), "{}", text(5));

    // A backend with no reader for the window has only the tooltips: it is
    // not asked for them either.
    let c = Craft::none_over(
        |screen| Box::new(NoReader(screen.backend())),
        saved(json!(true)),
    );
    c.offer(&[CHARMS, ARMOUR_T2]);
    assert_eq!((c.screen.reads(), c.badges()), (0, None));
    assert_eq!(said(&c, "reveal: not looking (no reader)"), 1);

    // The control: at a craft's reveal step the same looks ask for them.
    let c = Craft::prefix();
    c.screen.show(tooltip_of(&reveal_belt("belt-unrevealed")));
    c.ticks(2);
    assert!(c.screen.looks().iter().all(|ask| ask.tooltips));
    assert_eq!(said(&c, "watch: tooltip"), 1);
}

/// The two switches above stay the masters: with either off nothing is read,
/// and turned off meanwhile it takes the labels down.
#[test]
fn the_switches_above_turn_it_off_too() {
    for key in ["reveal_overlay", "screen_watch"] {
        let c = Craft::none(Some(
            json!({ "schema": 1, "reveal_without_craft": true, key: false }),
        ));
        c.offer(&[CHARMS, ARMOUR_T2]);
        assert_eq!((c.screen.calls(), c.screen.ocr_checks()), (0, 0), "{key}");
        assert_eq!(said(&c, "watch: idle (not guiding)"), 1);
        assert_eq!(said(&c, "reveal window only"), 0);
        assert_eq!(note(&c), None);

        turn(&c, key, true);
        c.ticks(2);
        assert_eq!(c.words(), ["T1 of 1", "T2 of 10"], "{key}");
        turn(&c, key, false);
        assert_eq!(c.badges(), None, "{key}");
        assert_eq!(said(&c, "reveal: badges hidden (off)"), 1);
        assert_eq!(said(&c, "watch: idle (not guiding)"), 2);
        let calls = c.screen.calls();
        c.ticks(4);
        assert_eq!(c.screen.calls(), calls, "{key}");
    }
}

/// Its own switch does the same, at once and with no look between.
#[test]
fn turning_it_off_hides_the_labels_and_stops_the_calls() {
    let c = Craft::none(None);
    c.open(&[CHARMS, ARMOUR_T2]);
    c.ticks(2);
    assert_eq!(c.screen.calls(), 0);
    turn(&c, "reveal_without_craft", true);
    c.ticks(2);
    assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);

    let (calls, looks) = (c.screen.calls(), c.screen.looks().len());
    turn(&c, "reveal_without_craft", false);
    assert_eq!(c.badges(), None);
    assert_eq!(c.shell.rec().reveal, [true, false]);
    c.ticks(4);
    assert_eq!((c.screen.calls(), c.screen.looks().len()), (calls, looks));
    let log = diag_lines(c.tmp.path());
    let from = log
        .iter()
        .position(|l| l == "reveal: badges shown")
        .unwrap();
    // The minute that was cut short tells of its looks first or last: it is
    // the thread's to say.
    let after: Vec<&String> = (log[from + 1..].iter())
        .filter(|l| !l.starts_with("watch: minute"))
        .collect();
    assert_eq!(
        after,
        [
            "reveal without a craft: off",
            "watch: idle (not guiding)",
            "reveal: badges hidden (off)",
        ]
    );

    // On again, it starts over.
    turn(&c, "reveal_without_craft", true);
    assert_eq!(c.badges(), None);
    c.ticks(2);
    assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);
    assert_eq!(said(&c, "watch: reveal window only (no craft)"), 2);
}

/// A craft that starts takes the labels down and is as it is without the
/// switch; its end brings them back. Neither shows what the other read.
#[test]
fn starting_a_craft_takes_over_and_ending_it_gives_back() {
    let belt = reveal_belt("belt-unrevealed");
    let wanted = [LIFE, ARMOUR, FIRE];
    // The craft after labels without one, and the same craft after nothing.
    let mut crafts = Vec::new();
    for on in [true, false] {
        let c = Craft::none(saved(json!(on)));
        c.offer(&[CHARMS, ARMOUR_T2]);
        assert_eq!(c.badges().is_some(), on);
        guide(&c.app, &belt, &wanted, &[]);
        assert_eq!(c.badges(), None, "at once");
        assert_eq!(
            said(&c, "reveal: badges hidden (reading again)"),
            usize::from(on)
        );
        assert!(!c.view().overlay.visible, "before its own look at the game");
        let from = diag_lines(c.tmp.path()).len();
        let mut views = Vec::new();
        for _ in 0..4 {
            views.push(c.view());
            c.tick();
        }
        views.push(c.view());
        let log: Vec<String> = (diag_lines(c.tmp.path())[from..].iter())
            // The looks before the craft, said by the thread as it took over,
            // and what it asks once in a run.
            .filter(|l| !l.starts_with("watch: minute") && !l.starts_with("watch: on (OCR"))
            .cloned()
            .collect();
        let words = c.words();
        assert!(words[1].starts_with("Best"), "{words:?}");
        assert!(log.contains(&"reveal: looking".to_string()), "{log:?}");
        crafts.push((views, log, words, c));
    }
    assert_eq!(crafts[0].0, crafts[1].0, "the views");
    assert_eq!(crafts[0].1, crafts[1].1, "the log");
    let without = crafts.pop().unwrap().3;
    let c = crafts.pop().unwrap().3;

    end(&without);
    assert_eq!(said(&without, "reveal: badges hidden (step done)"), 1);
    end(&c);
    assert_eq!(c.badges(), None, "at once");
    assert_eq!(said(&c, "reveal: badges hidden (reading again)"), 2);
    assert_eq!(said(&c, "overlay: hidden (not guiding)"), 1);
    c.tick();
    assert_eq!(c.badges(), None, "read once");
    c.tick();
    assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);
    without.ticks(2);
    assert_eq!(without.badges(), None);

    // A craft at another step does not look for the window at all: there the
    // labels are off.
    let looks = c.screen.looks().len();
    guide_a_ring(&c);
    assert_eq!(c.badges(), None);
    assert_eq!(said(&c, "reveal: badges hidden (off)"), 1);
    c.ticks(3);
    assert_eq!(c.screen.looks().len(), looks);
    assert!(c.screen.reads() > 0, "it reads the tooltips");
    end(&c);
    c.ticks(2);
    assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);
}

/// Guides a ring whose first step is no reveal.
fn guide_a_ring(c: &Craft) {
    c.app.grab_text(Some(&ring("01-start")));
    c.app.set_targets(&ring_targets());
    c.app.choose_route(WHITTLE);
    let view = c.app.accept_craft();
    assert_eq!(view.craft.mode, CraftMode::Guiding, "{:?}", view.status);
}

/// A look in flight as a craft starts, ends or a switch turns is of the case
/// before: nothing it brings is said or shown.
#[test]
fn a_look_in_flight_when_a_craft_starts_or_ends_is_dropped() {
    let belt = reveal_belt("belt-unrevealed");
    let wanted = [LIFE, ARMOUR, FIRE];
    let nothing_said = |c: &Craft, from: usize| {
        let log = diag_lines(c.tmp.path());
        let bad: Vec<_> = (log[from..].iter())
            .filter(|l| l.contains("options") || l.contains("shown") || l.contains("tiers"))
            .collect();
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(c.badges(), None);
    };
    let release = |c: &Craft, ticker: std::thread::JoinHandle<()>| {
        c.screen.hold_read(false);
        ticker.join().unwrap();
    };

    // The look that would confirm the set, as a craft starts.
    let c = watching();
    c.open(&[CHARMS, ARMOUR_T2]);
    c.tick();
    let from = diag_lines(c.tmp.path()).len();
    let ticker = look_in_flight(&c);
    guide(&c.app, &belt, &wanted, &[]);
    release(&c, ticker);
    nothing_said(&c, from);
    assert!(
        !c.view().overlay.visible,
        "the game was seen by the other case"
    );
    c.tick();
    assert_eq!(c.badges(), None, "the craft reads the set twice itself");
    c.tick();
    assert!(c.words()[1].starts_with("Best"));

    // As it ends.
    c.open(&[CHARMS, ARMOUR_T3]);
    c.tick();
    let from = diag_lines(c.tmp.path()).len();
    let ticker = look_in_flight(&c);
    end(&c);
    release(&c, ticker);
    nothing_said(&c, from);
    c.tick();
    assert_eq!(c.badges(), None);
    c.tick();
    assert_eq!(c.words(), ["T1 of 1", "T3 of 10"]);

    // A look that failed is one of its own case too: a craft that began since
    // does not say that the screen cannot be read.
    c.screen.rec().reveal_fails = Some(failure("copy"));
    let ticker = look_in_flight(&c);
    guide(&c.app, &belt, &wanted, &[]);
    release(&c, ticker);
    c.says(WATCHING);
    assert_eq!(said(&c, "copy failed"), 0);
    // And the craft's, for the looks after it.
    let ticker = look_in_flight(&c);
    end(&c);
    release(&c, ticker);
    assert_eq!((said(&c, "copy failed"), note(&c)), (0, None));
    c.screen.rec().reveal_fails = None;

    // As the switch turns off.
    let c = watching();
    c.open(&[CHARMS, ARMOUR_T2]);
    c.tick();
    let ticker = look_in_flight(&c);
    turn(&c, "reveal_without_craft", false);
    let from = diag_lines(c.tmp.path()).len();
    release(&c, ticker);
    nothing_said(&c, from);
}

/// What the player does in the craft window short of starting a craft is not
/// about the reveal window: the labels stay as they are, and a look in flight
/// still counts.
#[test]
fn a_grab_or_a_plan_leaves_the_labels_alone() {
    let commands = |c: &Craft| {
        c.app.grab_text(Some(&reveal_belt("belt-unrevealed")));
        c.app.grab_text(Some("not an item"));
        c.app.set_targets(&[
            Target::new(LIFE.0, Some(LIFE.1)),
            Target::new(ARMOUR.0, Some(2)),
        ]);
        c.app.choose_route(SLAM);
        c.app.set_craft_blocked(&["orb-of-annulment".to_string()]);
        c.app.plan_base("Belts", None, None);
        let search = json!({ "open": true, "class": null, "bases": [], "any_base": false,
            "item_level": null, "picks": [], "both_slots": true });
        if let Ok(search) = serde_json::from_value(search) {
            c.app.set_trade_search(&search);
        }
        let changes = json!({ "blocked_currencies": ["chaos-orb"], "theme": "claude",
            "overlay_position": "bottom-left" });
        c.app.update_settings(&changes).unwrap();
    };
    let c = watching();
    c.offer(&[CHARMS, ARMOUR_T2]);
    let (badges, log) = (c.badges(), c.log());
    commands(&c);
    assert_eq!(c.badges(), badges, "at once");
    c.ticks(3);
    assert_eq!(c.badges(), badges);
    assert_eq!(c.log(), log);
    let rec = c.shell.rec();
    assert_eq!(
        (rec.reveal.len(), rec.reveal_placed.len()),
        (1, 1),
        "no flicker"
    );
    assert!(rec.views.iter().rev().take(8).all(|v| v.reveal.is_some()));
    drop(rec);

    // A look in flight meanwhile is one of the two that confirm the set.
    let c = watching();
    c.open(&[CHARMS, ARMOUR_T2]);
    c.tick();
    let ticker = look_in_flight(&c);
    commands(&c);
    c.screen.hold_read(false);
    ticker.join().unwrap();
    assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);
}

/// A craft that is done is guided until the player ends it: until then
/// nothing looks, as without the switch.
#[test]
fn a_finished_craft_still_counts_as_one() {
    let c = Craft::on(
        &reveal_belt("belt-unrevealed"),
        &[LIFE, ARMOUR, FIRE],
        &[],
        saved(json!(true)),
    );
    let view = c.app.grab_text(Some(&reveal_belt("belt-revealed-armour")));
    assert_eq!(status(&view), GuideStatusView::Done);
    c.offer(&[CHARMS, ARMOUR_T2]);
    c.ticks(3);
    assert_eq!((c.screen.looks().len(), c.screen.reads()), (0, 0));
    assert_eq!(c.badges(), None);
    assert_eq!(said(&c, "watch: idle (guide not active)"), 1);
    end(&c);
    c.ticks(2);
    assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);
}

/// The labels go when the window closes, when the game is not in front or
/// changes its size, and come back with it.
#[test]
fn the_labels_go_with_the_window_or_the_game() {
    let c = watching();
    c.offer(&[CHARMS, ARMOUR_T2]);
    let hidden = |c: &Craft, why: &str, n: usize| {
        assert_eq!(c.badges(), None, "{why}");
        assert_eq!(
            said(c, &format!("reveal: badges hidden ({why})")),
            n,
            "{why}"
        );
    };
    c.screen.open(None);
    c.tick();
    hidden(&c, "window gone", 1);
    assert_eq!(said(&c, "reveal: window gone"), 1);
    c.offer(&[CHARMS, ARMOUR_T2]);
    assert!(c.badges().is_some());

    let looks = c.screen.looks().len();
    c.screen.set(Ok(GameWindow::NotInFront));
    c.tick();
    hidden(&c, "game not in front", 1);
    assert_eq!(said(&c, "watch: idle (game not in front)"), 1);
    c.screen.set(Ok(GameWindow::Minimized));
    let calls = c.screen.calls();
    c.ticks(4);
    assert_eq!(c.screen.looks().len(), looks, "no copy");
    assert_eq!(
        c.screen.calls(),
        calls + 4,
        "which window is in front is asked"
    );
    c.screen.set(in_front(CLIENT));
    c.tick();
    assert_eq!(c.badges(), None, "read anew");
    c.tick();
    assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);

    // Another size: what was measured does not hold.
    c.screen.set(in_front(ClientRect {
        right: 1920,
        bottom: 1200,
        ..CLIENT
    }));
    c.tick();
    hidden(&c, "reading again", 1);
    c.ticks(1);
    assert!(c.badges().is_some());

    // A confirmed window: its options show no text any more.
    let mut window = FakeReveal::of(&[CHARMS, ARMOUR_T2]);
    window.blank = true;
    c.screen.open(Some(window));
    c.ticks(5);
    hidden(&c, "reading again", 2);
}

/// Another offer takes the old labels down with the first look that shows it,
/// and gets its own; the same one elsewhere takes them along.
#[test]
fn another_offer_replaces_the_labels() {
    let c = watching();
    c.offer(&[CHARMS, ARMOUR_T2]);
    let before = c.shell.rec().reveal_placed.last().copied();
    let mut window = FakeReveal::of(&[CHARMS, ARMOUR_T2]);
    window.at.1 += 90;
    c.screen.open(Some(window));
    c.ticks(5);
    assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);
    let after = c.shell.rec().reveal_placed.last().copied();
    assert_eq!(after.map(|p| p.1), before.map(|p| p.1 + 90));
    assert_eq!(c.shell.rec().reveal, [true], "moved, not hidden");

    c.open(&[FLASKS, ARMOUR_T3]);
    for _ in 0..4 {
        c.tick();
        if c.badges().is_none() {
            break;
        }
    }
    assert_eq!(c.badges(), None);
    assert_eq!(said(&c, "reveal: badges hidden (reading again)"), 1);
    c.tick();
    assert_eq!(c.words(), ["T1 or T2 of 2", "T3 of 10"]);
    // A set of the same tiers is another set all the same, and is said.
    offer_next(&c, &[FLASKS, "+242 to Armour"]);
    assert_eq!(c.words(), ["T1 or T2 of 2", "T3 of 10"]);
    assert_eq!(said(&c, "reveal: options T1/2 or T2/2, T3/10"), 2);
}

/// On the thread's own clock: one look a second while the window is not
/// there, one at every read's time once it is. The test moves the clock the
/// looks are due by; the thread's ticks are real.
#[test]
fn without_a_craft_the_window_is_looked_for_once_a_second() {
    let tmp = tempfile::tempdir().unwrap();
    save_settings(tmp.path(), &saved(json!(true)).unwrap());
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let ms = Arc::new(AtomicU64::new(0));
    let clock = Box::new(FakeClock(Arc::clone(&ms)));
    let app = App::new(AppConfig {
        store: Store::open(tmp.path()),
        shell: Box::new(shell.clone()),
        screen: Some(ScreenSetup::new(screen.backend()).with_clock(clock)),
    });
    app.start();
    // The looks once `after` more have passed on the clock and the thread
    // ticked twice since: one tick may have read the clock before.
    let looks = |after: Duration| {
        ms.fetch_add(after.as_millis() as u64, Ordering::SeqCst);
        let calls = screen.calls();
        wait_until("two ticks and the next", || screen.calls() >= calls + 3);
        screen.looks().len()
    };
    assert_eq!(LOOK_EVERY, Duration::from_secs(1));
    let ms_1 = Duration::from_millis(1);
    assert_eq!(looks(Duration::ZERO), 1);
    assert_eq!(looks(LOOK_EVERY - ms_1), 1);
    assert_eq!(looks(ms_1), 2);
    // Open: found by the next look, and read twice from there.
    screen.open(Some(FakeReveal::of(&[CHARMS, ARMOUR_T2])));
    assert_eq!(looks(READ_EVERY), 2);
    assert_eq!(looks(LOOK_EVERY - READ_EVERY), 3);
    assert_eq!(looks(READ_EVERY - ms_1), 3);
    assert!(app.get_view().reveal.is_none());
    assert_eq!(looks(ms_1), 4);
    assert!(
        app.get_view().reveal.is_some(),
        "a second and a half in all"
    );
    // Closed: once a second again.
    screen.open(None);
    assert_eq!(looks(READ_EVERY), 5);
    assert_eq!(looks(READ_EVERY), 5);
    assert_eq!(looks(READ_EVERY), 6);
    // Out of front, which window is there is asked, and nothing is copied.
    screen.set(Ok(GameWindow::NotInFront));
    assert_eq!(looks(LOOK_EVERY * 5), 6);
    app.shutdown();
}

/// The minute line without a craft: for a minute with looks in it, however it
/// ends, and for no other.
#[test]
fn the_minute_line_counts_the_looks_without_a_craft() {
    let c = watching();
    c.ticks(3);
    c.open(&[CHARMS, ARMOUR_T2]);
    c.tick();
    assert_eq!(
        c.end_minute(),
        ", 5 reveal looks, 2 found the window (no reason 3)"
    );
    c.screen.rec().reveal_miss = Some("no frame");
    c.screen.open(None);
    assert_eq!(
        c.end_minute(),
        ", 1 reveal looks, 0 found the window (no frame 1)"
    );

    // The game not in front for a minute: nothing to tell of.
    c.screen.set(Ok(GameWindow::NotInFront));
    c.ms.fetch_add(60_000, Ordering::SeqCst);
    c.app.tick_watch();
    c.ms.fetch_add(60_000, Ordering::SeqCst);
    c.app.tick_watch();
    assert_eq!(c.minutes().len(), 2);

    // A craft, or the switch, cuts a minute short: its looks are said, and are
    // not the craft's.
    c.screen.set(in_front(CLIENT));
    c.ticks(2);
    let belt = reveal_belt("belt-unrevealed");
    guide(&c.app, &belt, &[LIFE, ARMOUR, FIRE], &[]);
    c.tick();
    let minutes = c.minutes();
    assert_eq!(
        minutes[2..],
        [", 2 reveal looks, 0 found the window (no frame 2)"]
    );
    assert_eq!(
        c.end_minute(),
        ", 2 reveal looks, 0 found the window (no frame 2)"
    );
    end(&c);
    c.tick();
    turn(&c, "reveal_without_craft", false);
    wait_until("the last minute", || c.minutes().len() == 5);
    assert_eq!(
        c.minutes()[4],
        ", 1 reveal looks, 0 found the window (no frame 1)"
    );
}

/// The app closes in time while a look without a craft is in flight, and what
/// that look brings changes nothing.
#[test]
fn shutdown_meets_its_deadline_without_a_craft() {
    let started = |hold: bool| {
        let tmp = tempfile::tempdir().unwrap();
        save_settings(tmp.path(), &saved(json!(true)).unwrap());
        let shell = FakeShell::default();
        let screen = FakeScreen::in_front();
        screen.open(Some(FakeReveal::of(&[CHARMS, ARMOUR_T2])));
        screen.hold_read(hold);
        let app = start_with_screen(tmp.path(), &shell, &screen, false);
        (tmp, shell, screen, app)
    };
    let (tmp, _, screen, app) = started(false);
    wait_until("a look", || !screen.looks().is_empty());
    let from = Instant::now();
    app.shutdown();
    assert!(from.elapsed() < WATCH_STOP_DEADLINE);
    assert!(screen.dropped(), "the watch thread did not end");
    let calls = screen.calls();
    app.tick_watch();
    app.update_settings(&json!({ "reveal_without_craft": false }))
        .unwrap();
    app.update_settings(&json!({ "reveal_without_craft": true }))
        .unwrap();
    assert_eq!(screen.calls(), calls);
    let log = diag_lines(tmp.path());
    assert!(!log.iter().any(|l| l.contains("did not end")), "{log:?}");

    let (tmp, shell, screen, app) = started(true);
    wait_until("a look in flight", || screen.rec().in_read);
    let from = Instant::now();
    app.shutdown();
    let took = from.elapsed();
    assert!(took >= WATCH_STOP_DEADLINE, "{took:?}");
    assert!(
        took < WATCH_STOP_DEADLINE + Duration::from_secs(2),
        "{took:?}"
    );
    let log = diag_lines(tmp.path());
    assert!(
        log.contains(&"error: watch: did not end within 2000 ms".to_string()),
        "{log:?}"
    );
    screen.hold_read(false);
    wait_until("the thread to end", || screen.dropped());
    assert_eq!(app.get_view().reveal, None);
    assert!(shell.rec().reveal.is_empty());
}

// -- the setting, its note and the log ---------------------------------------

/// The switch is on and the screen cannot be read: Settings says why, while it
/// is so and no longer, and only while the labels are asked for.
#[test]
fn a_watch_that_cannot_work_says_why_in_settings() {
    const COPY: &str = "Can't read the screen (copy failed), so no tiers are shown.";
    let c = watching();
    c.offer(&[CHARMS, ARMOUR_T2]);
    assert_eq!(note(&c), None);

    // The copy fails: the labels go, for what the window shows is not known.
    c.screen.rec().reveal_fails = Some(failure("copy"));
    c.ticks(3);
    assert_eq!(note(&c).as_deref(), Some(COPY));
    assert_eq!(c.badges(), None);
    assert_eq!(said(&c, "error: watch: copy failed: os error 5"), 1);
    assert_eq!(said(&c, "reveal: badges hidden (not read)"), 1);
    // A craft has its own line for it; without one the note is back.
    let belt = reveal_belt("belt-unrevealed");
    guide(&c.app, &belt, &[LIFE, ARMOUR, FIRE], &[]);
    c.tick();
    assert_eq!(note(&c), None);
    c.warns("Can't read the screen (copy failed): grab the item after each step.");
    end(&c);
    assert_eq!(note(&c), None, "a new start");
    c.tick();
    assert_eq!(note(&c).as_deref(), Some(COPY));
    for key in ["reveal_without_craft", "reveal_overlay", "screen_watch"] {
        turn(&c, key, false);
        assert_eq!(note(&c), None, "{key}");
        turn(&c, key, true);
        c.tick();
        assert_eq!(note(&c).as_deref(), Some(COPY), "{key}");
    }
    c.screen.rec().reveal_fails = None;
    c.ticks(2);
    assert_eq!(note(&c), None);
    assert_eq!(c.words(), ["T1 of 1", "T2 of 10"]);

    // Which window is in front cannot be told.
    c.screen.set(Err(failure("GetForegroundWindow")));
    c.tick();
    assert_eq!(
        note(&c).as_deref(),
        Some("Can't read the screen (GetForegroundWindow failed), so no tiers are shown.")
    );
    c.screen.set(in_front(CLIENT));
    c.tick();
    assert_eq!(note(&c), None);

    // Black copies: said once there were ten of them in a row.
    c.screen.open(None);
    c.screen.show(TooltipRead::Black);
    let row = BLACK_IN_A_ROW as usize;
    c.ticks(row - 1);
    assert_eq!(note(&c), None);
    c.ticks(4);
    assert_eq!(
        note(&c).as_deref(),
        Some("Can't copy the game's window, so no tiers are shown.")
    );
    assert_eq!(said(&c, "watch: black: 10 copies in a row"), 1);
    // Sent when it changes, not with every look.
    let sent = c.shell.rec().app_settings.len();
    c.ticks(3);
    assert_eq!(c.shell.rec().app_settings.len(), sent);
    c.screen.show(TooltipRead::NoTooltip);
    c.tick();
    assert_eq!(note(&c), None);

    // No English OCR: it stops looking and goes on saying why.
    let refused = Craft::none(None);
    refused.screen.rec().ocr = Ok(OcrReadiness::NoEnglish);
    refused.open(&[CHARMS, ARMOUR_T2]);
    turn(&refused, "reveal_without_craft", true);
    assert_eq!(note(&refused), None, "not known yet");
    refused.tick();
    let calls = refused.screen.calls();
    refused.ticks(3);
    assert_eq!(refused.screen.calls(), calls);
    assert_eq!(refused.screen.looks(), []);
    let no_ocr = "Can't read the screen (no English OCR), so no tiers are shown.";
    assert_eq!(note(&refused).as_deref(), Some(no_ocr));
    assert_eq!(said(&refused, "watch: refused: no English OCR"), 1);
    guide(&refused.app, &belt, &[LIFE, ARMOUR, FIRE], &[]);
    assert_eq!(note(&refused), None);
    end(&refused);
    assert_eq!(note(&refused).as_deref(), Some(no_ocr));

    // The question whether it reads English fails, and then is answered.
    let asked = watching();
    asked.screen.rec().ocr = Err(failure("OCR"));
    asked.offer(&[CHARMS, ARMOUR_T2]);
    assert_eq!(
        note(&asked).as_deref(),
        Some("Can't read the screen (OCR failed), so no tiers are shown.")
    );
    asked.screen.rec().ocr = Ok(OcrReadiness::Ready {
        language: "en-US".to_string(),
    });
    asked.ticks(2);
    assert_eq!(note(&asked), None);
    assert_eq!(asked.words(), ["T1 of 1", "T2 of 10"]);
}

/// The log of a whole session without a craft holds places, tiers and reasons,
/// and no word of what the options say.
#[test]
fn the_lines_without_a_craft_name_no_modifier() {
    let c = watching();
    c.offer(&[CHARMS, ARMOUR_T2]);
    offer_next(&c, &[IGNITE, REGENERATION, GARBLED]);
    offer_next(&c, &[CHARMS, REMNANTS, ARMOUR_T2]);
    c.screen.open(None);
    c.tick();
    c.offer(&[GARBLED, GARBLED]);
    c.screen.open(None);
    c.tick();
    c.take_turns(8, &[&[FLASKS, ARMOUR_T3], &[ARMOUR_T3, FLASKS]]);
    c.screen.open(None);
    c.end_minute();
    c.screen.rec().reveal_fails = Some(failure("copy"));
    c.tick();
    turn(&c, "reveal_without_craft", false);
    let log = diag_lines(c.tmp.path());
    assert!(said(&c, "reveal: options") >= 4, "{log:?}");
    assert_eq!(said(&c, "reveal: not settled"), 1, "{log:?}");
    let texts = [
        CHARMS,
        ARMOUR_T2,
        IGNITE,
        REGENERATION,
        GARBLED,
        REMNANTS,
        FLASKS,
        ARMOUR_T3,
    ];
    let words = texts.iter().flat_map(|t| t.split_whitespace());
    // The words that say something of a modifier; `of`, `to`, `you` do not.
    let telling = words.filter(|w| w.len() > 3 && w.chars().any(char::is_alphabetic));
    for word in telling.chain([
        "290",
        "240",
        "14%",
        "prefix",
        "suffix",
        "Belts",
        "Well of Souls",
    ]) {
        let named = log.iter().find(|l| {
            let mut parts = l.split(|c: char| !c.is_alphanumeric() && c != '%' && c != '-');
            parts.any(|p| p.eq_ignore_ascii_case(word))
        });
        assert_eq!(named, None, "{word}");
    }
}

/// Off unless the file says `true`; saved and logged on change.
#[test]
fn reveal_without_craft_is_saved_and_off_by_default() {
    for (saved, on) in [
        (None, false),
        (Some(json!({ "schema": 1 })), false),
        (saved(json!("true")), false),
        (saved(json!(null)), false),
        (saved(json!(false)), false),
        (saved(json!(true)), true),
    ] {
        let c = Craft::none(saved.clone());
        let view = c.app.get_app_settings();
        assert_eq!(view.reveal_without_craft, on, "{saved:?}");
        assert_eq!(view.reveal_without_craft_note, None);
    }

    let c = Craft::none(None);
    // A patch of the wrong shape is refused whole.
    for bad in [json!("on"), json!(1), json!(null)] {
        let patch = json!({ "screen_watch": false, "reveal_without_craft": bad });
        assert!(c.app.update_settings(&patch).is_err());
    }
    let view = c.app.get_app_settings();
    assert!(!view.reveal_without_craft && view.screen_watch);
    turn(&c, "reveal_without_craft", true);
    turn(&c, "reveal_without_craft", true);
    assert!(
        c.shell
            .rec()
            .app_settings
            .last()
            .unwrap()
            .reveal_without_craft
    );
    c.app.flush();
    assert_eq!(
        saved_settings(c.tmp.path())["reveal_without_craft"],
        json!(true)
    );
    turn(&c, "reveal_without_craft", false);
    c.app.shutdown();
    assert_eq!(
        saved_settings(c.tmp.path())["reveal_without_craft"],
        json!(false)
    );
    let log = diag_lines(c.tmp.path());
    let turns: Vec<&String> = (log.iter())
        .filter(|l| l.starts_with("reveal without a craft"))
        .collect();
    assert_eq!(
        turns,
        ["reveal without a craft: on", "reveal without a craft: off"],
        "on change only"
    );
}
