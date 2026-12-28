//! Reading the item from the screen while guiding, through `App` with a
//! recording fake shell, a fake screen backend whose tooltip read the test
//! sets (tooltips built from `ch-engine`'s whittled ring texts), and a
//! clock the test moves on, the watch ticked by hand: a change read twice
//! alike, at least `CONFIRM_AFTER` apart, is a hit or a miss kept as a
//! grab's would be, an unexpected one is not applied, anything else changes
//! nothing; a grab wins over a read; no backend call holds the app's lock;
//! no English OCR stops the reads with a reason. A refusal of the read reaches
//! the watch line when it lasts, `diag.log` at once and without a word of the
//! tooltip. An item with an unrevealed modifier is read after the bone that
//! left it and after its reveal, on `ch-engine`'s whittled ring and its caster
//! wand, and at no other step.

mod common;

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use ch_app::{
    App, CraftMode, GameWindow, GuideStatusView, OcrReadiness, OutcomeSource, OutcomeWord,
    ReadCounts, StatusKind, TooltipRead, View, WatchFailure, WatchLineView,
};
use common::*;
use serde_json::json;

/// A started app with `screen` (ticked by hand, on the returned clock),
/// guiding the ring's start with its three targets on the whittling route.
fn guiding(dir: &Path, shell: &FakeShell, screen: &FakeScreen) -> (Arc<App>, Arc<AtomicU64>) {
    let (app, ms) = start_watching(dir, shell, screen);
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    app.choose_route(WHITTLE);
    let view = app.accept_craft();
    assert_eq!(
        view.craft.mode,
        ch_app::CraftMode::Guiding,
        "{:?}",
        view.status
    );
    (app, ms)
}

fn later(ms: &AtomicU64, by: u64) {
    ms.fetch_add(by, Ordering::SeqCst);
}

fn guide(view: &View) -> &ch_app::GuidingView {
    view.craft.guiding.as_ref().expect("guiding")
}

/// The watch line the guiding view carries; the overlay's is the same.
fn watch(app: &App) -> WatchLineView {
    let view = app.get_view();
    let line = guide(&view).watch.clone().expect("a watch line");
    assert_eq!(
        view.overlay.guide.as_ref().unwrap().watch.as_ref(),
        Some(&line),
        "the overlay's watch line is the guiding view's"
    );
    line
}

/// The current step's id and its try.
fn step(app: &App) -> (String, u32) {
    let view = app.get_view();
    let s = guide(&view).step.clone().expect("a current step");
    (s.step.id, s.try_number)
}

fn watch_log(dir: &Path) -> Vec<String> {
    diag_lines(dir)
        .into_iter()
        .filter(|l| l.starts_with("watch:") || l.starts_with("craft:"))
        .collect()
}

fn count(log: &[String], line: &str) -> usize {
    log.iter().filter(|l| l.as_str() == line).count()
}

/// Reads the tooltip twice, `CONFIRM_AFTER` apart.
fn read_twice(app: &App, ms: &AtomicU64) {
    app.tick_watch();
    later(ms, 400);
    app.tick_watch();
}

#[test]
fn screen_watch_off_reads_nothing_and_a_grab_still_advances() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    screen.show(tooltip_of(&ring("02-chaos-fire")));
    let (app, ms) = start_watching(tmp.path(), &shell, &screen);
    app.update_settings(&json!({ "screen_watch": false }))
        .unwrap();
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    app.choose_route(WHITTLE);
    app.accept_craft();
    let (first, _) = step(&app);

    // The game's window is still looked at (the overlay), the tooltip never.
    for _ in 0..3 {
        app.tick_watch();
        later(&ms, 500);
    }
    assert_eq!(screen.calls(), 3);
    assert_eq!((screen.reads(), screen.ocr_checks()), (0, 0));
    assert!(app.get_view().overlay.visible);
    assert_eq!(
        watch(&app),
        WatchLineView {
            text: "Screen reading is off: grab the item after each step.".to_string(),
            warning: false
        }
    );
    assert!(guide(&app.get_view()).history.is_empty());

    // A grab drives the guide as in M5.
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    let last = guide(&view).history.last().unwrap().clone();
    assert_eq!(
        (last.result, last.source),
        (OutcomeWord::Hit, OutcomeSource::Grab)
    );
    assert_eq!(guide(&view).step.as_ref().unwrap().step.number, 2);

    // Positive control: turned on, the next tick reads.
    app.update_settings(&json!({ "screen_watch": true }))
        .unwrap();
    app.tick_watch();
    assert_eq!(screen.reads(), 1);
    app.shutdown();
    let log = watch_log(tmp.path());
    assert_eq!(count(&log, "watch: idle (screen watch off)"), 1, "{log:?}");
    assert!(log.contains(&format!("craft: hit at {first}")), "{log:?}");
    assert!(
        !log.iter().any(|l| l.ends_with("(from the screen)")),
        "{log:?}"
    );
}

#[test]
fn screen_hit_advances_after_two_equal_reads() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    screen.show(tooltip_of(&ring("02-chaos-fire")));
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let (first, _) = step(&app);
    let before = guide(&app.get_view()).item.clone();

    // Read once: checking, nothing kept.
    app.tick_watch();
    assert_eq!(screen.reads(), 1);
    assert_eq!(
        screen.rec().read_areas,
        [(0x1234, CLIENT)],
        "the game's client area, from the look in the same tick"
    );
    assert_eq!(
        watch(&app).text,
        "Checking the change: keep hovering the item."
    );
    assert!(guide(&app.get_view()).history.is_empty());

    // Negative control: read again too soon, still nothing kept.
    later(&ms, 100);
    app.tick_watch();
    assert!(guide(&app.get_view()).history.is_empty());
    assert_eq!(step(&app), (first.clone(), 1));

    // Read again 400 ms after the first: the hit, kept from the screen.
    later(&ms, 300);
    app.tick_watch();
    let view = app.get_view();
    let g = guide(&view);
    assert_eq!(
        g.history.len(),
        1,
        "{:?} {:?}",
        view.status,
        watch_log(tmp.path())
    );
    let last = g.history[0].clone();
    assert_eq!(
        (last.result, last.source),
        (OutcomeWord::Hit, OutcomeSource::Screen)
    );
    assert_eq!(last.step, first);
    assert_eq!(last.summary, "gained +#% to Fire Resistance (T3)");
    assert_eq!(g.step.as_ref().unwrap().step.number, 2);
    assert_eq!(g.step.as_ref().unwrap().try_number, 1);
    assert_ne!(g.item, before, "the read item is the item now");
    assert!(g
        .item
        .modifiers
        .iter()
        .any(|m| m.lines.iter().any(|l| l.contains("Fire Resistance"))));
    assert_eq!(
        view.overlay.guide.as_ref().unwrap().last.as_ref(),
        Some(&last)
    );
    let status = view.status.unwrap();
    assert_eq!(status.kind, StatusKind::Info);
    assert_eq!(
        status.text,
        "Hit: gained +#% to Fire Resistance (T3). Read from the screen."
    );
    assert_eq!(shell.last_view(), app.get_view(), "the windows heard it");

    // The next read is the item now: unchanged, not another outcome.
    later(&ms, 500);
    app.tick_watch();
    assert_eq!(guide(&app.get_view()).history.len(), 1);
    assert_eq!(watch(&app).text, "Watching: the item has not changed yet.");

    // The next step's result grabbed, from the item the screen read (which
    // has no copied text): classified as M5 classifies a grab.
    let view = app.grab_text(Some(&ring("03-whittle-cold")));
    let g = guide(&view);
    assert_eq!(g.history.len(), 2);
    assert_eq!(
        (g.history[1].result, g.history[1].source),
        (OutcomeWord::Hit, OutcomeSource::Grab)
    );
    app.shutdown();
    let log = watch_log(tmp.path());
    let hit = format!("craft: hit at {first} (from the screen)");
    let at = |line: &str| log.iter().position(|l| l == line);
    assert_eq!(count(&log, &hit), 1, "{log:?}");
    assert!(at("watch: tooltip changed") < at(&hit), "{log:?}");
    assert!(at(&hit) < at("watch: tooltip unchanged"), "{log:?}");
    assert!(
        log.contains(&"watch: on (OCR en-US)".to_string()),
        "{log:?}"
    );
}

#[test]
fn screen_miss_repeats_the_step() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    screen.show(tooltip_of(&ring("06-chaos-below-floor")));
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let (first, _) = step(&app);
    read_twice(&app, &ms);
    let view = app.get_view();
    let last = guide(&view).history.last().unwrap().clone();
    assert_eq!(
        (last.result, last.source),
        (OutcomeWord::Miss, OutcomeSource::Screen)
    );
    assert_eq!(
        step(&app),
        (first.clone(), 2),
        "the same step, its second try"
    );
    app.shutdown();
    let log = watch_log(tmp.path());
    assert_eq!(
        count(&log, &format!("craft: miss at {first} (from the screen)")),
        1,
        "{log:?}"
    );
}

#[test]
fn screen_unexpected_change_is_not_applied() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    // One Chaos Orb brought two targets at once: a grab of it is unexpected.
    screen.show(tooltip_of(&ring("03-whittle-cold")));
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let (first, _) = step(&app);
    let before = guide(&app.get_view()).clone();

    read_twice(&app, &ms);
    let view = app.get_view();
    let g = guide(&view);
    assert_eq!(g.status, GuideStatusView::Active);
    assert!(g.history.is_empty(), "nothing kept");
    assert_eq!(g.item, before.item, "the item stays");
    assert_eq!(step(&app), (first.clone(), 1));
    let status = view.status.unwrap();
    assert_eq!(status.kind, StatusKind::Error);
    assert!(status.text.contains("did not expect"), "{}", status.text);
    assert_eq!(
        watch(&app),
        WatchLineView {
            text: "The item changed in a way the guide did not expect: grab it to check."
                .to_string(),
            warning: true
        }
    );

    // The same read again is not reported again.
    for _ in 0..3 {
        later(&ms, 500);
        app.tick_watch();
    }
    assert!(guide(&app.get_view()).history.is_empty());
    assert!(watch(&app).warning);

    // Control: the same change grabbed is the step's result, as in M5.
    let view = app.grab_text(Some(&ring("03-whittle-cold")));
    let last = guide(&view).history.last().unwrap().clone();
    assert_eq!(
        (last.result, last.source),
        (OutcomeWord::Unexpected, OutcomeSource::Grab)
    );
    assert_eq!(guide(&view).status, GuideStatusView::Replan);
    assert_eq!(guide(&view).watch, None, "replan has no watch line");
    app.shutdown();
    let log = watch_log(tmp.path());
    assert_eq!(
        count(
            &log,
            &format!("watch: unexpected change at {first} not applied")
        ),
        1,
        "{log:?}"
    );
    assert!(
        !log.iter().any(|l| l.ends_with("(from the screen)")),
        "{log:?}"
    );
}

#[test]
fn unchanged_tooltip_is_not_an_outcome() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    screen.show(tooltip_of(&ring("01-start")));
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let status = app.get_view().status;
    for _ in 0..4 {
        app.tick_watch();
        later(&ms, 500);
    }
    assert_eq!(screen.reads(), 4);
    assert!(guide(&app.get_view()).history.is_empty());
    assert_eq!(app.get_view().status, status);
    assert_eq!(
        watch(&app),
        WatchLineView {
            text: "Watching: the item has not changed yet.".to_string(),
            warning: false
        }
    );

    // Positive control: the item changed on the screen is read as a hit.
    screen.show(tooltip_of(&ring("02-chaos-fire")));
    read_twice(&app, &ms);
    assert_eq!(guide(&app.get_view()).history.len(), 1);
    app.shutdown();
    let log = watch_log(tmp.path());
    assert_eq!(count(&log, "watch: tooltip unchanged"), 1, "{log:?}");
}

#[test]
fn another_item_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    // The test gloves: another base type.
    screen.show(tooltip_of(ITEM_TEXT));
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let before = guide(&app.get_view()).clone();
    for _ in 0..3 {
        app.tick_watch();
        later(&ms, 500);
    }
    assert_eq!(guide(&app.get_view()).item, before.item);
    assert!(guide(&app.get_view()).history.is_empty());
    assert_eq!(
        watch(&app),
        WatchLineView {
            text: "Watching: that is another item; hover the one you are crafting.".to_string(),
            warning: false
        }
    );

    // An unreadable read of the item changes nothing either, and says why once
    // it lasted a second.
    let odd = format!("{}\nGrants a wish", ring("02-chaos-fire").trim_end());
    screen.show(tooltip_of(&odd));
    ticks(&app, &ms, 3);
    assert!(guide(&app.get_view()).history.is_empty());
    assert_eq!(
        watch(&app),
        WatchLineView {
            text:
                "Can't read the item (a line it does not know): hover it without Alt, or grab it."
                    .to_string(),
            warning: true
        }
    );
    app.shutdown();
    let log = watch_log(tmp.path());
    assert_eq!(count(&log, "watch: tooltip another item"), 1, "{log:?}");
    assert_eq!(refusals(tmp.path()).len(), 1, "{log:?}");
    assert!(
        !log.iter()
            .any(|l| l.starts_with("craft: hit") || l.starts_with("craft: miss")),
        "{log:?}"
    );
}

#[test]
fn a_grab_wins_over_a_read_in_flight() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    screen.show(tooltip_of(&ring("02-chaos-fire")));
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let (first, _) = step(&app);

    // Read once; the read that would confirm the hit is held in flight.
    app.tick_watch();
    later(&ms, 400);
    screen.hold_read(true);
    let ticker = {
        let app = Arc::clone(&app);
        std::thread::spawn(move || app.tick_watch())
    };
    wait_until("a read in flight", || screen.rec().in_read);

    // The player grabs a miss meanwhile: it is the step's result.
    let view = app.grab_text(Some(&ring("06-chaos-below-floor")));
    assert_eq!(guide(&view).history.len(), 1);
    screen.hold_read(false);
    ticker.join().unwrap();

    // The read in flight ended after the grab: dropped.
    let view = app.get_view();
    let g = guide(&view);
    assert_eq!(g.history.len(), 1);
    assert_eq!(
        (g.history[0].result, g.history[0].source),
        (OutcomeWord::Miss, OutcomeSource::Grab)
    );
    assert_eq!(step(&app), (first.clone(), 2));
    app.shutdown();
    let log = watch_log(tmp.path());
    assert!(log.contains(&format!("craft: miss at {first}")), "{log:?}");
    assert!(
        !log.iter().any(|l| l.ends_with("(from the screen)")),
        "{log:?}"
    );
}

#[test]
fn a_grab_matching_the_screen_read_is_not_an_outcome() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    screen.show(tooltip_of(&ring("02-chaos-fire")));
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    read_twice(&app, &ms);
    assert_eq!(guide(&app.get_view()).history.len(), 1);
    let (second, _) = step(&app);

    // The player grabs the item the screen read: not a new outcome.
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    assert_eq!(guide(&view).history.len(), 1);
    assert_eq!(step(&app), (second.clone(), 1));
    let status = view.status.unwrap();
    assert_eq!(status.kind, StatusKind::Info);
    assert!(status.text.contains("the screen read"), "{}", status.text);
    // The grabbed text replaced the read item: the same text again is M5's
    // unchanged grab.
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    assert_eq!(guide(&view).history.len(), 1);
    assert!(view
        .status
        .unwrap()
        .text
        .starts_with("This is the item the step was shown on"));

    // Control: another item grabbed is the step's result.
    let view = app.grab_text(Some(&ring("03-whittle-cold")));
    let g = guide(&view);
    assert_eq!(g.history.len(), 2);
    assert_eq!(
        (g.history[1].result, g.history[1].source),
        (OutcomeWord::Hit, OutcomeSource::Grab)
    );
    app.shutdown();
    let log = watch_log(tmp.path());
    assert_eq!(count(&log, "craft: grab matches the screen"), 1, "{log:?}");
    assert_eq!(
        log.iter()
            .filter(|l| l.starts_with("craft: hit at"))
            .count(),
        2,
        "the screen's and the control's: {log:?}"
    );
}

/// Runs commands that take the app's lock on another thread and waits for
/// them to return, with a deadline.
fn commands_return(app: &Arc<App>, what: &str) {
    let done = Arc::new(AtomicBool::new(false));
    let worker = {
        let (app, done) = (Arc::clone(app), Arc::clone(&done));
        std::thread::spawn(move || {
            app.get_view();
            app.get_app_settings();
            app.update_settings(&json!({ "overlay_position": "top-left" }))
                .unwrap();
            app.grab_text(Some(&ring("01-start")));
            done.store(true, Ordering::SeqCst);
        })
    };
    wait_until(what, || done.load(Ordering::SeqCst));
    worker.join().unwrap();
}

#[test]
fn backend_calls_run_without_the_app_lock() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    screen.show(tooltip_of(&ring("01-start")));
    let (app, _ms) = guiding(tmp.path(), &shell, &screen);

    // A look at the game's window in flight: the commands still run.
    screen.hold(true);
    let ticker = {
        let app = Arc::clone(&app);
        std::thread::spawn(move || app.tick_watch())
    };
    wait_until("a look in flight", || screen.rec().in_call);
    commands_return(&app, "the commands, with a look in flight");
    assert!(screen.rec().in_call, "still in flight");
    screen.hold(false);
    ticker.join().unwrap();

    // A tooltip read in flight: the same.
    screen.hold_read(true);
    let ticker = {
        let app = Arc::clone(&app);
        std::thread::spawn(move || app.tick_watch())
    };
    wait_until("a read in flight", || screen.rec().in_read);
    commands_return(&app, "the commands, with a read in flight");
    assert!(screen.rec().in_read, "still in flight");
    screen.hold_read(false);
    ticker.join().unwrap();
    assert_eq!(screen.reads(), 2);
    app.shutdown();
}

#[test]
fn no_english_ocr_stops_the_watch_with_a_reason() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    screen.rec().ocr = Ok(OcrReadiness::NoEnglish);
    screen.show(tooltip_of(&ring("02-chaos-fire")));
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    for _ in 0..3 {
        app.tick_watch();
        later(&ms, 500);
    }
    assert_eq!((screen.ocr_checks(), screen.reads()), (1, 0));
    assert_eq!(
        watch(&app),
        WatchLineView {
            text: "Can't read the screen (no English OCR): grab the item after each step."
                .to_string(),
            warning: true
        }
    );
    assert!(app.get_view().overlay.visible, "the overlay still shows");

    // Grabs drive the guide as in M5.
    let view = app.grab_text(Some(&ring("02-chaos-fire")));
    let last = guide(&view).history.last().unwrap().clone();
    assert_eq!(
        (last.result, last.source),
        (OutcomeWord::Hit, OutcomeSource::Grab)
    );
    app.tick_watch();
    assert_eq!((screen.ocr_checks(), screen.reads()), (1, 0));
    app.shutdown();
    let log = watch_log(tmp.path());
    assert_eq!(count(&log, "watch: refused: no English OCR"), 1, "{log:?}");

    // Positive control: with English OCR the same craft reads.
    let tmp = tempfile::tempdir().unwrap();
    let screen = FakeScreen::in_front();
    let (app, _ms) = guiding(tmp.path(), &shell, &screen);
    app.tick_watch();
    assert_eq!((screen.ocr_checks(), screen.reads()), (1, 1));
    app.shutdown();
    let log = watch_log(tmp.path());
    assert_eq!(count(&log, "watch: on (OCR en-US)"), 1, "{log:?}");
}

#[test]
fn a_tooltip_under_the_overlay_is_reported() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    screen.show(TooltipRead::Covered);
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    app.tick_watch();
    assert!(app.get_view().overlay.visible);
    assert_eq!(
        watch(&app),
        WatchLineView {
            text: "The overlay covers the item: move it in Settings, or grab the item.".to_string(),
            warning: true
        }
    );
    assert!(guide(&app.get_view()).history.is_empty());

    // Moved off the tooltip: watching again.
    screen.show(TooltipRead::NoTooltip);
    later(&ms, 500);
    app.tick_watch();
    assert_eq!(
        watch(&app).text,
        "Watching: after the step, hover the item in the game."
    );
    app.shutdown();
    let log = watch_log(tmp.path());
    let at = |line: &str| log.iter().position(|l| l == line);
    assert!(
        at("watch: tooltip covered by the overlay").is_some(),
        "{log:?}"
    );
    assert!(
        at("watch: tooltip covered by the overlay") < at("watch: tooltip none"),
        "{log:?}"
    );
}

#[test]
fn the_watch_line_follows_the_game_and_the_guide() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::default();
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    app.tick_watch();
    assert_eq!(watch(&app).text, "Paused: the game is not in front.");
    assert_eq!(screen.reads(), 0);
    screen.set(Ok(GameWindow::Minimized));
    app.tick_watch();
    assert_eq!(watch(&app).text, "Paused: the game is minimized.");
    assert_eq!(shell.last_view(), app.get_view(), "the windows heard it");
    screen.set(in_front(CLIENT));
    later(&ms, 500);
    app.tick_watch();
    assert_eq!(
        watch(&app).text,
        "Watching: after the step, hover the item in the game."
    );
    assert_eq!(screen.reads(), 1);
    app.shutdown();

    // Without a screen backend (M5's shape) the line says so.
    let tmp = tempfile::tempdir().unwrap();
    let app = start(tmp.path(), &shell);
    app.grab_text(Some(&ring("01-start")));
    app.set_targets(&ring_targets());
    app.choose_route(WHITTLE);
    app.accept_craft();
    assert_eq!(
        watch(&app).text,
        "Screen reading is not available: grab the item after each step."
    );
    app.shutdown();
}

#[test]
fn black_copies_and_the_minute_line_are_logged() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    screen.show(TooltipRead::Black);
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    for _ in 0..9 {
        app.tick_watch();
        later(&ms, 500);
    }
    assert_eq!(
        watch(&app).text,
        "Watching: after the step, hover the item in the game."
    );
    app.tick_watch();
    assert_eq!(
        watch(&app),
        WatchLineView {
            text: "Can't copy the game's window: grab the item after each step.".to_string(),
            warning: true
        }
    );
    screen.rec().counts = ReadCounts {
        copies: 12,
        tooltips: 3,
        ocr_reads: 2,
    };
    later(&ms, 60_000);
    app.tick_watch();
    app.shutdown();
    let log = watch_log(tmp.path());
    assert_eq!(
        count(&log, "watch: black: 10 copies in a row"),
        1,
        "{log:?}"
    );
    let minute: Vec<&String> = log
        .iter()
        .filter(|l| l.starts_with("watch: minute: "))
        .collect();
    assert_eq!(minute.len(), 1, "{log:?}");
    assert!(
        minute[0].starts_with("watch: minute: 12 copies, 3 tooltips, 2 OCR reads, busy "),
        "{minute:?}"
    );
    assert!(minute[0].ends_with(" ms"));
}

/// `text`'s tooltip where it stands on the game's client, its lines a line
/// apart, with `below` far under the last: text of the scene.
fn over_a_scene(text: &str, below: Option<&str>) -> TooltipRead {
    let TooltipRead::Boxes(mut boxes) = tooltip_of(text) else {
        panic!("no tooltip");
    };
    let tip = &mut boxes[0];
    tip.copy_height = 1440;
    let own = tip.lines.len();
    if let Some(below) = below {
        let mut line = tip.lines[0].clone();
        line.text = below.to_string();
        tip.lines.push(line);
    }
    for (n, line) in tip.lines.iter_mut().enumerate() {
        let top = 200 + 34 * n as i32 + if n < own { 0 } else { 300 };
        (line.bbox.left, line.bbox.right) = (900, 1300);
        (line.bbox.top, line.bbox.bottom) = (top, top + 20);
    }
    TooltipRead::Boxes(boxes)
}

/// The minute line says in how many reads text below the tooltip was left out,
/// how often and never what, and nothing in a minute without one.
#[test]
fn text_left_out_below_a_tooltip_is_counted_in_the_minute() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let start = ring("01-start");
    let (clean, shining) = (
        over_a_scene(&start, None),
        over_a_scene(&start, Some("Zqxj 7741")),
    );
    // Two such reads, then the three of the next minutes: one, none, one.
    for (reads, after) in [
        (&[&shining, &clean, &shining][..], 500),
        (&[&shining], 60_000),
        (&[&clean], 60_000),
        (&[&shining], 60_000),
    ] {
        for read in reads {
            screen.show((*read).clone());
            later(&ms, after);
            app.tick_watch();
            assert_eq!(watch(&app).text, "Watching: the item has not changed yet.");
        }
    }
    app.shutdown();
    let log = watch_log(tmp.path());
    let minutes: Vec<&str> = log
        .iter()
        .filter(|l| l.starts_with("watch: minute: "))
        .map(|l| l.split_once(" ms").expect("the busy time").1)
        .collect();
    let left_out = |n: u32| format!(", {n} reads left out text below the tooltip");
    assert_eq!(minutes, [&left_out(3), "", &left_out(1)], "{log:?}");
    // The state line does not say it, and no line says what it was.
    assert_eq!(count(&log, "watch: tooltip unchanged"), 1, "{log:?}");
    let all = diag_lines(tmp.path()).join("\n");
    assert!(!all.contains("Zqxj") && !all.contains("7741"), "{all}");
}

/// A backend call that failed with the system's error.
fn failure(call: &str) -> WatchFailure {
    WatchFailure {
        call: call.to_string(),
        error: "Access is denied. (0x80070005)".to_string(),
    }
}

/// The watch line while `call` fails.
fn failed(call: &str) -> WatchLineView {
    WatchLineView {
        text: format!("Can't read the screen ({call} failed): grab the item after each step."),
        warning: true,
    }
}

fn ticks(app: &App, ms: &AtomicU64, n: usize) {
    for _ in 0..n {
        app.tick_watch();
        later(ms, 500);
    }
}

#[test]
fn a_failed_backend_call_is_said_and_logged_once() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    // The game's window call fails: the line says so, not that the game is
    // not in front.
    screen.set(Err(failure("window")));
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    ticks(&app, &ms, 3);
    assert_eq!(watch(&app), failed("window"));
    assert_eq!((screen.ocr_checks(), screen.reads()), (0, 0));

    // The window call works, the OCR check fails.
    screen.set(in_front(CLIENT));
    screen.rec().ocr = Err(failure("OCR"));
    ticks(&app, &ms, 3);
    assert_eq!(watch(&app), failed("OCR"));
    assert_eq!((screen.ocr_checks(), screen.reads()), (3, 0));

    // The OCR reads English, the copy fails.
    screen.rec().ocr = Ok(OcrReadiness::Ready {
        language: "en-US".to_string(),
    });
    screen.rec().tooltip = Err(failure("copy"));
    ticks(&app, &ms, 3);
    assert_eq!(watch(&app), failed("copy"));
    assert_eq!(screen.reads(), 3);
    assert!(guide(&app.get_view()).history.is_empty());

    // Every call works again: watching.
    screen.show(TooltipRead::NoTooltip);
    ticks(&app, &ms, 1);
    assert_eq!(
        watch(&app),
        WatchLineView {
            text: "Watching: after the step, hover the item in the game.".to_string(),
            warning: false
        }
    );
    app.shutdown();
    let log = diag_lines(tmp.path());
    for call in ["window", "OCR", "copy"] {
        let line = format!("error: watch: {call} failed: Access is denied. (0x80070005)");
        assert_eq!(count(&log, &line), 1, "{call}: {log:?}");
    }
    assert_eq!(count(&log, "watch: idle (game not in front)"), 0, "{log:?}");
}

#[test]
fn a_failure_is_forgotten_when_guiding_ends() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let watching = WatchLineView {
        text: "Watching: after the step, hover the item in the game.".to_string(),
        warning: false,
    };
    let again = |app: &App| {
        app.end_craft();
        app.choose_route(WHITTLE);
        let view = app.accept_craft();
        assert_eq!(view.craft.mode, ch_app::CraftMode::Guiding);
    };

    // The copy fails in one craft; the next starts from a fresh look.
    screen.rec().tooltip = Err(failure("copy"));
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    ticks(&app, &ms, 2);
    assert_eq!(watch(&app), failed("copy"));
    again(&app);
    assert_eq!(watch(&app), watching);

    // So does the game's window call.
    screen.set(Err(failure("window")));
    ticks(&app, &ms, 2);
    assert_eq!(watch(&app), failed("window"));
    again(&app);
    assert_eq!(watch(&app), watching);
    // Still failing in the new craft: said and logged again.
    ticks(&app, &ms, 1);
    assert_eq!(watch(&app), failed("window"));
    app.shutdown();
    let log = diag_lines(tmp.path());
    let line = |call: &str| format!("error: watch: {call} failed: Access is denied. (0x80070005)");
    assert_eq!(count(&log, &line("copy")), 1, "{log:?}");
    assert_eq!(count(&log, &line("window")), 2, "{log:?}");
}

#[test]
fn an_unreadable_item_says_to_grab_after_each_step() {
    // Negative controls, on the plain start ring: a reason the read
    // brought keeps the line that says to hover again (once it lasted), both a
    // line the matcher does not know and the note under an unrevealed modifier.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let odd = format!("{}\nGrants a wish", ring("02-chaos-fire").trim_end());
    screen.show(tooltip_of(&odd));
    ticks(&app, &ms, 3);
    assert_eq!(watch(&app), hover_or_grab("a line it does not know"));
    let veiled = format!(
        "{}\nTake this item to the Well of Souls to reveal the Desecrated Modifier",
        ring("01-start").trim_end()
    );
    screen.show(tooltip_of(&veiled));
    read_twice(&app, &ms);
    assert_eq!(
        watch(&app),
        hover_or_grab("an unrevealed or fractured modifier")
    );

    app.shutdown();

    // Target: one of the step item's modifiers is not in the data.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = start_watching(tmp.path(), &shell, &screen);
    let unknown = ring("01-start").replace(
        "{ Suffix Modifier \"of the Lion\" (Tier: 5) — Attribute }\n+18(17-20) to Strength",
        "{ Suffix Modifier \"of Nowhere\" (Tier: 5) — Attribute }\n+18(17-20) to Nonsense",
    );
    assert_ne!(unknown, ring("01-start"));
    app.grab_text(Some(&unknown));
    app.set_targets(&ring_targets());
    app.choose_route(WHITTLE);
    let view = app.accept_craft();
    assert_eq!(
        view.craft.mode,
        ch_app::CraftMode::Guiding,
        "{:?}",
        view.status
    );
    screen.show(tooltip_of(&ring("02-chaos-fire")));
    read_twice(&app, &ms);
    assert_eq!(watch(&app), grab_each_step("a modifier it does not know"));
    assert!(guide(&app.get_view()).history.is_empty());
    app.shutdown();
    assert_eq!(
        refusals(tmp.path()),
        ["watch: tooltip unreadable (a modifier of the item is not in the data)"]
    );
}

// -- a refusal that does not flicker ------------------------------------------

const CHECKING: &str = "Checking the change: keep hovering the item.";
const ODD_LINE: &str = "a line it does not know";

/// `text`'s tooltip with a line no item has below its own, as text of the
/// scene under a tooltip reads.
fn with_line(text: &str, line: &str) -> TooltipRead {
    tooltip_of(&format!("{}\n{line}", text.trim_end()))
}

/// The tooltip shown twice in one copy.
fn doubled(read: &TooltipRead) -> TooltipRead {
    let TooltipRead::Boxes(boxes) = read else {
        panic!("no tooltip: {read:?}");
    };
    TooltipRead::Boxes([boxes.clone(), boxes.clone()].concat())
}

/// One read more, half a second later, which sees `read`; the watch line then.
fn look(app: &App, ms: &AtomicU64, screen: &FakeScreen, read: &TooltipRead) -> WatchLineView {
    later(ms, 500);
    screen.show(read.clone());
    app.tick_watch();
    watch(app)
}

/// How long reads refused for a line nobody knows stay off the watch line,
/// from the first one on; it says `meanwhile` until then.
fn off_the_line(
    app: &App,
    ms: &AtomicU64,
    screen: &FakeScreen,
    read: &TooltipRead,
    meanwhile: &WatchLineView,
) -> u64 {
    let mut passed = 0;
    while passed < 20_000 {
        let line = look(app, ms, screen, read);
        if line == hover_or_grab(ODD_LINE) {
            return passed;
        }
        assert_eq!(&line, meanwhile, "{passed} ms after the first");
        passed += 500;
    }
    panic!("never said");
}

/// The `watch: tooltip unreadable (…)` lines so far.
fn refusals(dir: &Path) -> Vec<String> {
    let mut log = watch_log(dir);
    log.retain(|l| l.starts_with("watch: tooltip unreadable"));
    log
}

/// Live 3's flicker (2026-12-27), the times its log gives: after the bone was
/// read the item was refused seven times between good reads, for 0.5 to 3.7 s,
/// and once the tooltip was gone. The line holds, and the log has every
/// refusal. So it does over refusals that come right after the step: the item
/// the bone left is the one just read.
#[test]
fn a_refusal_between_good_reads_stays_off_the_line() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = at_the_bone(tmp.path(), &shell, &screen);
    let item = ring("04-desecrated");
    let (good, refused) = (tooltip_of(&item), with_line(&item, "1 234 567"));
    screen.show(good.clone());
    read_twice(&app, &ms);
    assert_eq!(step(&app), ("reveal".to_string(), 1));
    for n in 0..8 {
        assert_eq!(look(&app, &ms, &screen, &refused), says(WATCHING), "{n}");
    }
    assert_eq!(look(&app, &ms, &screen, &good), says(UNCHANGED));
    assert_eq!(refusals(tmp.path()).len(), 1);

    let none = TooltipRead::NoTooltip;
    // What the reads saw from when on, in ms from the first refusal.
    let flicker = [
        (0, &refused),
        (1_588, &good),
        (2_643, &refused),
        (3_155, &good),
        (3_673, &refused),
        (7_338, &good),
        (7_698, &none),
        (8_506, &good),
        (10_585, &refused),
        (11_634, &good),
        (13_714, &refused),
        (14_796, &good),
        (15_331, &refused),
        (15_886, &good),
        (16_966, &refused),
        (17_522, &good),
        (24_077, &none),
    ];
    let start = ms.load(Ordering::SeqCst) + 500;
    for two in flicker.windows(2) {
        let ((from, read), (until, _)) = (two[0], two[1]);
        screen.show(read.clone());
        for at in (from..until).step_by(500) {
            ms.store(start + at, Ordering::SeqCst);
            app.tick_watch();
            let line = if read == &none { WATCHING } else { UNCHANGED };
            assert_eq!(watch(&app), says(line), "{at} ms");
        }
    }
    assert_eq!(refusals(tmp.path()).len(), 1 + 7);
    assert_eq!(outcomes(&app).len(), 3);
    app.shutdown();
}

/// What confirms a change does not move: a refusal between two alike reads of
/// it parts them, on the line or off it.
#[test]
fn a_refusal_off_the_line_still_parts_two_reads_of_a_change() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let item = ring("02-chaos-fire");
    let (changed, refused) = (tooltip_of(&item), with_line(&item, "1 234 567"));
    for n in 0..4 {
        for read in [&changed, &refused] {
            assert_eq!(look(&app, &ms, &screen, read), says(CHECKING), "{n}");
        }
    }
    assert!(outcomes(&app).is_empty());
    look(&app, &ms, &screen, &changed);
    assert!(outcomes(&app).is_empty());
    look(&app, &ms, &screen, &changed);
    assert_eq!(outcomes(&app).len(), 1);
    app.shutdown();
}

/// Refusals that go on are said: five seconds after the first when the item
/// read well at most ten seconds before it, else one second after.
#[test]
fn a_refusal_that_lasts_reaches_the_line() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let item = ring("01-start");
    let (good, refused) = (tooltip_of(&item), with_line(&item, "1 234 567"));
    let none = TooltipRead::NoTooltip;
    let off = |meanwhile| off_the_line(&app, &ms, &screen, &refused, &says(meanwhile));

    assert_eq!(look(&app, &ms, &screen, &good), says(UNCHANGED));
    assert_eq!(off(UNCHANGED), 5_000);
    // Said, they go on for another reason: at once.
    assert_eq!(
        look(&app, &ms, &screen, &doubled(&good)),
        hover_or_grab("two tooltips show the item")
    );
    // One good read is said at once too, and the time begins again.
    assert_eq!(look(&app, &ms, &screen, &good), says(UNCHANGED));
    assert_eq!(off(UNCHANGED), 5_000);

    // The tooltip was gone between the good read and the first refusal.
    for (before, held) in [(10_000, 5_000), (10_500, 1_000)] {
        look(&app, &ms, &screen, &good);
        assert_eq!(look(&app, &ms, &screen, &none), says(WATCHING));
        later(&ms, before - 1_000);
        assert_eq!(off(WATCHING), held, "read well {before} ms before");
    }

    // An item grabbed is another one until a read says it is that one: here it
    // was read once, not yet as a change that counts.
    let next = ring("02-chaos-fire");
    let refused = with_line(&next, "1 234 567");
    for (read, held) in [(&good, 1_000), (&tooltip_of(&next), 5_000)] {
        app.grab_text(Some(&item));
        app.end_craft();
        app.choose_route(WHITTLE);
        app.accept_craft();
        look(&app, &ms, &screen, read);
        app.grab_text(Some(&next));
        assert_eq!(outcomes(&app).len(), 1);
        let off = off_the_line(&app, &ms, &screen, &refused, &says(WATCHING));
        assert_eq!(off, held);
    }
    app.shutdown();
}

/// An item not read yet is refused for a second first, and anything seen that
/// is no refusal begins that second again and shows as ever.
#[test]
fn a_refusal_on_a_fresh_hover_shows_after_a_second() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let refused = with_line(&ring("01-start"), "1 234 567");
    let off = |meanwhile: &WatchLineView| off_the_line(&app, &ms, &screen, &refused, meanwhile);
    assert_eq!(off(&says(WATCHING)), 1_000);

    for (seen, line) in [
        (TooltipRead::NoTooltip, says(WATCHING)),
        (
            tooltip_of(ITEM_TEXT),
            says("Watching: that is another item; hover the one you are crafting."),
        ),
        (
            TooltipRead::Covered,
            warns("The overlay covers the item: move it in Settings, or grab the item."),
        ),
        (TooltipRead::Black, says(WATCHING)),
    ] {
        assert_eq!(look(&app, &ms, &screen, &seen), line);
        assert_eq!(off(&line), 1_000, "{line:?}");
    }

    // Nor do two refusals follow each other when a copy failed between them, or
    // the game was not in front.
    look(&app, &ms, &screen, &TooltipRead::NoTooltip);
    look(&app, &ms, &screen, &refused);
    screen.rec().tooltip = Err(failure("copy"));
    ticks(&app, &ms, 3);
    assert_eq!(watch(&app), failed("copy"));
    assert_eq!(off(&says(WATCHING)), 1_000);
    look(&app, &ms, &screen, &TooltipRead::NoTooltip);
    look(&app, &ms, &screen, &refused);
    screen.set(Ok(GameWindow::NotInFront));
    ticks(&app, &ms, 3);
    screen.set(in_front(CLIENT));
    assert_eq!(off(&says(WATCHING)), 1_000);
    app.shutdown();
}

/// What no other hover can change is said at the first read, right after a good
/// one too: a modifier the data lacks, an unrevealed one at a step that does
/// nothing with it, and a bone whose work cannot be told. (Marks:
/// `tests/marks.rs`.)
#[test]
fn a_reason_of_the_item_itself_shows_at_once_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = start_watching(tmp.path(), &shell, &screen);
    let unknown = ring("01-start").replace("to Strength", "to Nonsense");
    assert_ne!(unknown, ring("01-start"));
    app.grab_text(Some(&unknown));
    app.set_targets(&ring_targets());
    app.choose_route(WHITTLE);
    app.accept_craft();
    assert_eq!(
        look(&app, &ms, &screen, &tooltip_of(&unknown)),
        grab_each_step("a modifier it does not know")
    );
    app.shutdown();

    let tmp = tempfile::tempdir().unwrap();
    let screen = FakeScreen::in_front();
    let [start, filler, alloy, blocked] =
        ["0-start", "1-filler", "2-cast-speed", "3-blocked"].map(wand);
    let grabs = [filler.as_str(), alloy.as_str(), blocked.as_str()];
    let (app, ms) = guiding_wand(tmp.path(), &shell, &screen, &start, &grabs);
    assert_eq!(
        look(&app, &ms, &screen, &tooltip_of(&blocked)),
        grab_each_step(UNREVEALED)
    );
    app.shutdown();

    let tmp = tempfile::tempdir().unwrap();
    let screen = FakeScreen::in_front();
    let (app, ms) = at_the_bone(tmp.path(), &shell, &screen);
    let before = tooltip_of(&ring("03-whittle-cold"));
    assert_eq!(look(&app, &ms, &screen, &before), says(UNCHANGED));
    let less = without_mod(&ring("04-desecrated"), "to Cold Resistance");
    assert_eq!(look(&app, &ms, &screen, &tooltip_of(&less)), warns(BONE));
    app.shutdown();
}

/// The log names the reason and what can be told of it, and has a line for
/// each change of either, the bone's own case included, while the watch line
/// holds still.
#[test]
fn a_new_reason_writes_a_new_log_line() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let item = ring("01-start");
    let good = tooltip_of(&item);
    look(&app, &ms, &screen, &good);
    for read in [
        with_line(&item, "Grants a wish"),
        with_line(&item, "Grants a wish"),
        // The same reason, of another line.
        with_line(&item, "Grants 7741 wishes"),
        with_line(&item, "Grants 7741 wishes"),
        // Another reason.
        doubled(&good),
        with_line(&item, "Grants 7741 wishes"),
    ] {
        assert_eq!(look(&app, &ms, &screen, &read), says(UNCHANGED));
    }
    app.shutdown();
    let line = |detail: &str| {
        format!(
            "watch: tooltip unreadable (a line is not accounted for; \
             line 6 of 6, 0 px below the one above, {detail})"
        )
    };
    assert_eq!(
        refusals(tmp.path()),
        [
            line("words 3, numbers 0"),
            line("words 2, numbers 1"),
            "watch: tooltip unreadable (two tooltips carry the base type)".to_string(),
            line("words 2, numbers 1"),
        ]
    );

    // The bone's own case: which of the held modifiers was not read.
    let tmp = tempfile::tempdir().unwrap();
    let screen = FakeScreen::in_front();
    let (app, ms) = at_the_bone(tmp.path(), &shell, &screen);
    let after = ring("04-desecrated");
    for gone in ["Cold", "Cold", "Fire"] {
        let read = tooltip_of(&without_mod(&after, &format!("to {gone} Resistance")));
        assert_eq!(look(&app, &ms, &screen, &read), warns(BONE), "{gone}");
    }
    app.shutdown();
    let line = |id: &str| {
        format!("watch: tooltip unreadable (what the bone did cannot be told; held {id})")
    };
    assert_eq!(
        refusals(tmp.path()),
        [
            line("suffix-to-cold-resistance"),
            line("suffix-to-fire-resistance"),
        ]
    );
}

/// The guide's Privacy section promises that the log holds no text read from
/// the screen: every word of a refusal's line is the app's own, an id of its
/// data or a count, and none of the words and numbers planted in the tooltips.
#[test]
fn a_refusals_log_line_holds_no_word_of_the_tooltip() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = guiding(tmp.path(), &shell, &screen);
    let item = ring("01-start");
    let colourless = |read: TooltipRead| match read {
        TooltipRead::Boxes(mut boxes) => {
            boxes[0].rarity = None;
            TooltipRead::Boxes(boxes)
        }
        read => read,
    };
    for read in [
        with_line(&item, "Zqxj 7741"),
        // Near a modifier, with one word misread.
        with_line(&item, "+7741% to Fjre Resistance"),
        with_line(&item, "+7741 to maximum Zqxj 8842"),
        tooltip_of(&item.replace("to Chaos Resistance", "Zqxj 7741")),
        colourless(with_line(&item, "Zqxj 7741")),
        doubled(&with_line(&item, "Zqxj 7741")),
        with_line(
            &item,
            "Take this item to the Well of Souls to reveal the Desecrated Modifier",
        ),
    ] {
        look(&app, &ms, &screen, &read);
    }
    app.shutdown();
    let mut log = refusals(tmp.path());
    let tmp = tempfile::tempdir().unwrap();
    let screen = FakeScreen::in_front();
    let (app, ms) = at_the_bone(tmp.path(), &shell, &screen);
    let after = ring("04-desecrated");
    for read in [
        tooltip_of(&without_mod(&after, "to Cold Resistance")),
        tooltip_of(&after.replace("+32", "+7741")),
        with_line(&after, "Zqxj 7741"),
    ] {
        look(&app, &ms, &screen, &read);
    }
    app.shutdown();
    log.extend(refusals(tmp.path()));
    assert!(log.len() >= 8, "{log:#?}");

    let rings = ch_app::ch_data::class_data(&ch_app::ch_item::ItemClass::Rings).unwrap();
    let whys = [
        "a line is not accounted for",
        "a line is missing",
        "the rarity cannot be told",
        "two tooltips carry the base type",
        "what the bone did cannot be told",
        ch_app::Unreadable::NotEstablished.as_str(),
    ];
    let own = [
        "line", "of", "px", "below", "the", "one", "above", "words", "numbers", "nearest", "at",
        "held",
    ];
    let mut ids = 0;
    for line in &log {
        let said = line
            .strip_prefix("watch: tooltip unreadable (")
            .and_then(|l| l.strip_suffix(')'))
            .unwrap_or_else(|| panic!("{line}"));
        let (why, detail) = said.split_once("; ").unwrap_or((said, ""));
        assert!(whys.contains(&why), "{line}");
        for word in detail.split([' ', ',']).filter(|w| !w.is_empty()) {
            let id = rings.find_mod(word).is_some();
            ids += usize::from(id);
            let count = word.parse::<u32>().is_ok_and(|n| n <= 100);
            assert!(id || count || own.contains(&word), "{word:?} in {line:?}");
        }
    }
    assert!(ids > 0, "no line named a modifier: {log:#?}");
}

// -- an unrevealed modifier ---------------------------------------------------

const WATCHING: &str = "Watching: after the step, hover the item in the game.";
const UNCHANGED: &str = "Watching: the item has not changed yet.";
const BONE: &str = "Can't tell what the bone did: grab the item after this step.";
const UNREVEALED: &str = "an unrevealed or fractured modifier";

fn says(text: &str) -> WatchLineView {
    WatchLineView {
        text: text.to_string(),
        warning: false,
    }
}

fn warns(text: &str) -> WatchLineView {
    WatchLineView {
        text: text.to_string(),
        warning: true,
    }
}

/// Unreadable for a reason the read brought: another hover may do.
fn hover_or_grab(why: &str) -> WatchLineView {
    warns(&format!(
        "Can't read the item ({why}): hover it without Alt, or grab it."
    ))
}

/// Unreadable because of the item itself.
fn grab_each_step(why: &str) -> WatchLineView {
    warns(&format!(
        "Can't read the item ({why}): grab the item after each step."
    ))
}

/// One state of the wand of `ch-engine`'s `caster-cast-speed` walk
/// (`crates/ch-engine/tests/items/jewels-weapons/caster-cast-speed/`): a bone
/// with no omen holds a slot, unrevealed, while an exalt adds two modifiers.
fn wand(name: &str) -> String {
    let path = app_root()
        .join("crates/ch-engine/tests/items/jewels-weapons/caster-cast-speed")
        .join(format!("{name}.txt"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// `text` with a modifier more, last in its copy.
fn with_mod(text: &str, header: &str, line: &str) -> String {
    format!("{}\n{header}\n{line}\n", text.trim_end())
}

/// `text` after a bone, as the game copies the unrevealed modifier it leaves.
fn boned(text: &str, side: &str) -> String {
    let name = match side {
        "Prefix" => "Veiled",
        _ => "of the Veil",
    };
    let header = format!("{{ {side} Modifier \"{name}\" }}");
    with_mod(text, &header, &format!("Desecrated {side}"))
}

/// A started, watched app guiding the wand `start`, then `grabs` grabbed, each
/// a step's result.
fn guiding_wand(
    dir: &Path,
    shell: &FakeShell,
    screen: &FakeScreen,
    start: &str,
    grabs: &[&str],
) -> (Arc<App>, Arc<AtomicU64>) {
    let (app, ms) = start_watching(dir, shell, screen);
    app.grab_text(Some(start));
    let target = |id: &str, floor| ch_app::ch_engine::Target::new(id, floor);
    app.set_targets(&[
        target("prefix-more-spell-damage", Some(4)),
        target("suffix-increased-critical-hit-chance-for-spells", Some(4)),
        target("desecrated-prefix-increased-elemental-damage", None),
    ]);
    app.choose_route("caster-cast-speed");
    let view = app.accept_craft();
    assert_eq!(view.craft.mode, CraftMode::Guiding, "{:?}", view.status);
    for grab in grabs {
        app.grab_text(Some(grab));
    }
    assert_eq!(guide(&app.get_view()).history.len(), grabs.len());
    (app, ms)
}

/// The ring's craft up to its bone, by grabs: the step uses Omen of Dextral
/// Necromancy, and both sides have room.
fn at_the_bone(dir: &Path, shell: &FakeShell, screen: &FakeScreen) -> (Arc<App>, Arc<AtomicU64>) {
    let (app, ms) = guiding(dir, shell, screen);
    for file in ["02-chaos-fire", "03-whittle-cold"] {
        app.grab_text(Some(&ring(file)));
    }
    assert_eq!(step(&app), ("desecrate".to_string(), 1));
    (app, ms)
}

/// The kept outcomes: the step, its result and where it was read.
fn outcomes(app: &App) -> Vec<(String, OutcomeWord, OutcomeSource)> {
    let view = app.get_view();
    let history = guide(&view).history.iter();
    history
        .map(|h| (h.step.clone(), h.result, h.source))
        .collect()
}

/// Baseline (1.0.7): with *Read the item from the screen* off nothing is read
/// at the bone's step nor at the reveal, and grabs drive the guide.
#[test]
fn a_bone_and_a_reveal_are_grabs_with_the_watch_off_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = at_the_bone(tmp.path(), &shell, &screen);
    app.update_settings(&json!({ "screen_watch": false }))
        .unwrap();
    for (file, last) in [("04-desecrated", "desecrate"), ("05-revealed-lightning", "reveal")] {
        screen.show(tooltip_of(&ring(file)));
        read_twice(&app, &ms);
        assert_eq!((screen.reads(), screen.looks().len()), (0, 0), "{file}");
        assert_eq!(
            watch(&app),
            says("Screen reading is off: grab the item after each step.")
        );
        assert_eq!(step(&app).0, last);
        app.grab_text(Some(&ring(file)));
        assert_eq!(
            outcomes(&app).last().unwrap(),
            &(last.to_string(), OutcomeWord::Hit, OutcomeSource::Grab)
        );
    }
    assert_eq!(guide(&app.get_view()).status, GuideStatusView::Done);
    app.shutdown();
}

/// Baseline (1.0.7): at a step that is neither a bone's nor a reveal no hover
/// reads an item that has an unrevealed modifier, and the line says so.
#[test]
fn an_unrevealed_modifier_at_any_other_step_is_a_grab_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let [start, filler, alloy, blocked] =
        ["0-start", "1-filler", "2-cast-speed", "3-blocked"].map(wand);
    let grabs = [filler.as_str(), alloy.as_str(), blocked.as_str()];
    let (app, ms) = guiding_wand(tmp.path(), &shell, &screen, &start, &grabs);
    assert_eq!(step(&app).0, "double-slam");
    assert_eq!(watch(&app), says(WATCHING));
    for file in ["3-blocked", "4-double-slam", "5-unblocked"] {
        screen.show(tooltip_of(&wand(file)));
        read_twice(&app, &ms);
        assert_eq!(watch(&app), grab_each_step(UNREVEALED), "{file}");
        assert_eq!(outcomes(&app).len(), 3, "{file}: nothing applied");
    }
    screen.show(TooltipRead::NoTooltip);
    app.tick_watch();
    assert_eq!(watch(&app), says(WATCHING));
    app.shutdown();
}

/// The bone's result is read as any step's is, on the side its omen names, and
/// the next step looks for the reveal window and labels its options: no grab.
#[test]
fn a_hover_after_the_bone_advances_the_guide() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = at_the_bone(tmp.path(), &shell, &screen);
    assert_eq!(watch(&app), says(WATCHING));

    // Before the bone.
    screen.show(tooltip_of(&ring("03-whittle-cold")));
    read_twice(&app, &ms);
    assert_eq!(watch(&app), says(UNCHANGED));
    assert_eq!(outcomes(&app).len(), 2);

    // Read once it is no result yet; read twice it is.
    screen.show(tooltip_of(&ring("04-desecrated")));
    app.tick_watch();
    assert_eq!(
        watch(&app),
        says("Checking the change: keep hovering the item.")
    );
    assert_eq!(outcomes(&app).len(), 2);
    later(&ms, 400);
    app.tick_watch();
    assert_eq!(
        outcomes(&app).last().unwrap(),
        &("desecrate".to_string(), OutcomeWord::Hit, OutcomeSource::Screen)
    );
    assert_eq!(step(&app), ("reveal".to_string(), 1));
    let view = app.get_view();
    let status = view.status.as_ref().unwrap();
    assert!(status.text.ends_with(". Read from the screen."), "{status:?}");
    let unrevealed = guide(&view).item.modifiers.iter().filter(|m| m.unrevealed);
    assert_eq!(unrevealed.count(), 1);

    // Still hovered, it is the item the reveal waits for.
    read_twice(&app, &ms);
    assert_eq!(watch(&app), says(UNCHANGED));
    assert_eq!(outcomes(&app).len(), 3);

    // Its reveal window is found, and its options read against that item.
    screen.open(Some(FakeReveal::of(&[
        "+33% to Lightning Resistance",
        "+12 to Dexterity",
    ])));
    read_twice(&app, &ms);
    let badges = app.get_view().reveal.expect("the options labelled").badges;
    assert_eq!(badges.len(), 2);
    assert_eq!(badges[0].fact.as_deref(), Some("target"), "{badges:?}");
    app.shutdown();
    let log = diag_lines(tmp.path());
    assert_eq!(
        count(&log, "craft: hit at desecrate (from the screen)"),
        1,
        "{log:?}"
    );
    assert_eq!(count(&log, "reveal: looking"), 1, "{log:?}");
}

/// The reveal's result is read as any step's is: from the item grabbed after
/// the bone and from the one read after it, a hit and a miss.
#[test]
fn a_hover_after_the_reveal_advances_the_guide() {
    for (bone_read, file, result, next) in [
        (false, "05-revealed-lightning", OutcomeWord::Hit, None),
        (true, "05-revealed-lightning", OutcomeWord::Hit, None),
        (false, "07-revealed-wrong", OutcomeWord::Miss, Some("whittle")),
        (true, "07-revealed-wrong", OutcomeWord::Miss, Some("whittle")),
    ] {
        let what = format!("{file}, the bone read: {bone_read}");
        let tmp = tempfile::tempdir().unwrap();
        let shell = FakeShell::default();
        let screen = FakeScreen::in_front();
        let (app, ms) = at_the_bone(tmp.path(), &shell, &screen);
        screen.show(tooltip_of(&ring("04-desecrated")));
        if bone_read {
            read_twice(&app, &ms);
        } else {
            app.grab_text(Some(&ring("04-desecrated")));
        }
        assert_eq!(step(&app).0, "reveal", "{what}");

        // The window is looked for first: with it open no hover is judged.
        screen.show(tooltip_of(&ring(file)));
        screen.open(Some(FakeReveal::of(&["+33% to Lightning Resistance"])));
        read_twice(&app, &ms);
        assert_eq!(outcomes(&app).len(), 3, "{what}");
        screen.open(None);

        // A hover before the reveal, and one in which OCR lost the note: the
        // latter may be read on another hover, and is said when it lasts.
        screen.show(tooltip_of(&ring("04-desecrated")));
        read_twice(&app, &ms);
        assert_eq!(watch(&app), says(UNCHANGED), "{what}");
        screen.show(tooltip_of(&ring("03-whittle-cold")));
        ticks(&app, &ms, 11);
        assert_eq!(watch(&app), hover_or_grab(UNREVEALED), "{what}");
        assert_eq!(outcomes(&app).len(), 3, "{what}");

        screen.show(tooltip_of(&ring(file)));
        read_twice(&app, &ms);
        assert_eq!(
            outcomes(&app).last().unwrap(),
            &("reveal".to_string(), result, OutcomeSource::Screen),
            "{what}"
        );
        let view = app.get_view();
        let now = guide(&view).step.as_ref().map(|s| s.step.id.as_str());
        assert_eq!(now, next, "{what}");

        // A grab of it replaces it and is no second outcome.
        let view = app.grab_text(Some(&ring(file)));
        assert_eq!(guide(&view).history.len(), 4, "{what}");
        let status = view.status.unwrap().text;
        assert!(status.contains("the screen read"), "{what}: {status}");
        app.shutdown();
        let log = watch_log(tmp.path());
        let word = if next.is_none() { "hit" } else { "miss" };
        let line = format!("craft: {word} at reveal (from the screen)");
        assert_eq!(count(&log, &line), 1, "{what}: {log:?}");
    }
}

/// Live 4 (2026-12-28) refused the untouched item at its bone, as reading more
/// than one way: its Rarity is worded alike as a prefix and as a suffix. A ring
/// that holds one reads at every step of its craft, before the step and after.
#[test]
fn a_held_rarity_reads_at_the_bone_and_at_a_chaos_orb() {
    let bare = without_mod(&ring("01-start"), "to maximum Mana");
    let bare = without_mod(&bare, "to Strength");
    let rarity =
        "{ Prefix Modifier \"Hoarder's\" (Tier: 1) }\n17(16-19)% increased Rarity of Items found\n";
    let strength =
        "{ Suffix Modifier \"of the Lion\" (Tier: 5) — Attribute }\n+18(17-20) to Strength\n";
    let dexterity =
        "{ Suffix Modifier \"of the Lynx\" (Tier: 7) — Attribute }\n+10(9-12) to Dexterity\n";
    let resistance = |mark: &str, name: &str, of: &str| {
        format!("{{ {mark}Suffix Modifier \"{name}\" (Tier: 3) — Elemental, {of}, Resistance }}\n+34(31-35)% to {of} Resistance\n")
    };
    let (fire, cold) = (
        resistance("", "of the Volcano", "Fire"),
        resistance("", "of the Polar Bear", "Cold"),
    );
    let lightning = resistance("Desecrated ", "of the Maelstrom", "Lightning");
    let with = |mods: &[&str]| format!("{}\n{rarity}{}", bare.trim_end(), mods.concat());

    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = start_watching(tmp.path(), &shell, &screen);
    let mut held = with(&[strength, dexterity]);
    app.grab_text(Some(&held));
    app.set_targets(&ring_targets());
    app.choose_route(WHITTLE);
    let view = app.accept_craft();
    assert_eq!(view.craft.mode, CraftMode::Guiding, "{:?}", view.status);

    let both = with(&[&fire, &cold]);
    for (n, (at, after)) in [
        ("chaos", with(&[dexterity, &fire])),
        ("whittle", both.clone()),
        ("desecrate", boned(&both, "Suffix")),
        ("reveal", with(&[&fire, &cold, &lightning])),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(step(&app).0, at);
        screen.show(tooltip_of(&held));
        read_twice(&app, &ms);
        assert_eq!(watch(&app), says(UNCHANGED), "{at}");
        assert_eq!(outcomes(&app).len(), n, "{at}");
        screen.show(tooltip_of(&after));
        read_twice(&app, &ms);
        let last = outcomes(&app).pop();
        let hit = (at.to_string(), OutcomeWord::Hit, OutcomeSource::Screen);
        assert_eq!(last, Some(hit));
        held = after;
    }
    app.shutdown();
    assert_eq!(refusals(tmp.path()), [""; 0]);
}

/// Where nothing says on which side the bone left its modifier the line asks
/// for a grab, before any hover and after one; so it does where the bone took a
/// modifier of a full item, and where one is gone from the tooltip. Told by the
/// item's room, the side needs no omen and the hover is read.
#[test]
fn a_bone_on_an_unknown_side_asks_for_a_grab() {
    const INTELLIGENCE: (&str, &str) = (
        "{ Suffix Modifier \"of the Savant\" (Tier: 2) — Attribute }",
        "+29(28-30) to Intelligence",
    );
    const MANA: (&str, &str) = (
        "{ Suffix Modifier \"of Euphoria\" (Tier: 2) — Mana }",
        "55(50-59)% increased Mana Regeneration Rate",
    );
    const CRITICAL: (&str, &str) = (
        "{ Suffix Modifier \"of Ruin\" (Tier: 2) — Caster, Critical }",
        "56(54-59)% increased Critical Hit Chance for Spells",
    );
    const FIRE: (&str, &str) = (
        "{ Prefix Modifier \"Zealot's\" (Tier: 3) — Damage, Elemental, Fire }",
        "Gain 23(22-24)% of Damage as Extra Fire Damage",
    );
    const COLD: (&str, &str) = (
        "{ Prefix Modifier \"Malicious\" (Tier: 3) — Damage, Elemental, Cold }",
        "Gain 23(22-24)% of Damage as Extra Cold Damage",
    );
    const LIGHTNING: (&str, &str) = (
        "{ Prefix Modifier \"Vorpal\" (Tier: 3) — Damage, Elemental, Lightning }",
        "Gain 23(22-24)% of Damage as Extra Lightning Damage",
    );
    let add = |text: String, m: (&str, &str)| with_mod(&text, m.0, m.1);
    // What the wand holds more than the walk's, and the modifier that stands in
    // for the alloy's own. The filler is taken for it.
    for (what, more, alloy, told) in [
        ("both sides free", vec![], INTELLIGENCE, false),
        ("full", vec![COLD, MANA, CRITICAL, INTELLIGENCE], LIGHTNING, false),
        ("the prefix side alone free", vec![MANA, CRITICAL], INTELLIGENCE, true),
    ] {
        let is_full = more.contains(&COLD);
        let start = more.into_iter().fold(wand("0-start"), add);
        let filler = add(start.clone(), FIRE);
        let before = add(start.clone(), alloy);
        let tmp = tempfile::tempdir().unwrap();
        let shell = FakeShell::default();
        let screen = FakeScreen::in_front();
        let (app, ms) = guiding_wand(tmp.path(), &shell, &screen, &start, &[&filler, &before]);
        assert_eq!(step(&app).0, "block", "{what}");
        let uses = guide(&app.get_view()).step.clone().unwrap().step.uses;
        assert!(!uses.iter().any(|u| u.contains("Omen")), "{what}: {uses:?}");
        let waiting = if told { says(WATCHING) } else { warns(BONE) };
        assert_eq!(watch(&app), waiting, "{what}");
        app.tick_watch();
        assert_eq!(watch(&app), waiting, "{what}");
        screen.show(tooltip_of(&before));
        read_twice(&app, &ms);
        assert_eq!(watch(&app), says(UNCHANGED), "{what}");

        // On a full item the bone's modifier takes another's place.
        let kept = if is_full { without_mod(&before, "Extra Cold Damage") } else { before };
        let after = boned(&kept, "Prefix");
        screen.show(tooltip_of(&after));
        read_twice(&app, &ms);
        assert_eq!(outcomes(&app).len(), if told { 3 } else { 2 }, "{what}");
        if !told {
            assert_eq!(watch(&app), warns(BONE), "{what}");
            screen.show(TooltipRead::NoTooltip);
            app.tick_watch();
            assert_eq!(watch(&app), warns(BONE), "{what}");
            app.grab_text(Some(&after));
        }
        let (at, result, source) = outcomes(&app).pop().unwrap();
        assert_eq!((at.as_str(), result), ("block", OutcomeWord::Hit), "{what}");
        assert_eq!(source == OutcomeSource::Screen, told, "{what}");
        app.shutdown();
    }

    // The side is told by the omen, and a modifier is gone from the tooltip:
    // the bone took it, or OCR lost its line.
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let screen = FakeScreen::in_front();
    let (app, ms) = at_the_bone(tmp.path(), &shell, &screen);
    assert_eq!(watch(&app), says(WATCHING));
    let after = ring("04-desecrated");
    screen.show(tooltip_of(&without_mod(&after, "to Cold Resistance")));
    read_twice(&app, &ms);
    assert_eq!(watch(&app), warns(BONE));
    screen.show(TooltipRead::NoTooltip);
    app.tick_watch();
    assert_eq!(watch(&app), warns(BONE), "still, with the tooltip gone");
    assert_eq!(outcomes(&app).len(), 2);
    // It was OCR: the whole tooltip is the result all the same.
    screen.show(tooltip_of(&after));
    read_twice(&app, &ms);
    assert_eq!(outcomes(&app).len(), 3);
    assert_eq!(watch(&app), says(WATCHING), "of the next step");
    app.shutdown();
}

/// The item grabbed after its bone was read is the item read, however its copy
/// words the unrevealed modifier; the craft goes on from the grabbed one.
#[test]
fn a_grab_after_a_read_bone_is_not_a_second_outcome() {
    let before = ring("03-whittle-cold");
    for grab in [ring("04-desecrated"), boned(&before, "Suffix")] {
        let tmp = tempfile::tempdir().unwrap();
        let shell = FakeShell::default();
        let screen = FakeScreen::in_front();
        let (app, ms) = at_the_bone(tmp.path(), &shell, &screen);
        screen.show(tooltip_of(&grab));
        read_twice(&app, &ms);
        let read = outcomes(&app);
        assert_eq!(read.len(), 3);

        let view = app.grab_text(Some(&grab));
        assert_eq!(outcomes(&app), read);
        assert_eq!(step(&app), ("reveal".to_string(), 1));
        let status = view.status.unwrap();
        assert_eq!(status.kind, StatusKind::Info);
        assert!(status.text.contains("the screen read"), "{}", status.text);
        // It took the read item's place: grabbed again it is unchanged.
        let view = app.grab_text(Some(&grab));
        assert_eq!(outcomes(&app), read);
        let status = view.status.unwrap().text;
        assert!(status.starts_with("This is the item the step was shown on"), "{status}");

        // The control: the item revealed is the next step's result.
        app.grab_text(Some(&ring("05-revealed-lightning")));
        assert_eq!(outcomes(&app).len(), 4);
        app.shutdown();
        let log = watch_log(tmp.path());
        assert_eq!(count(&log, "craft: grab matches the screen"), 1, "{log:?}");
    }
}

/// The omen was not active after all, and the bone's modifier is on the other
/// side, which the tooltip does not say: a grab does, also after the read, and
/// the craft is to be planned again from the grabbed item, as when it was
/// grabbed at once.
#[test]
fn a_grab_that_shows_the_other_side_corrects_a_read_bone() {
    let grab = boned(&ring("03-whittle-cold"), "Prefix");
    for read in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let shell = FakeShell::default();
        let screen = FakeScreen::in_front();
        let (app, ms) = at_the_bone(tmp.path(), &shell, &screen);
        if read {
            screen.show(tooltip_of(&grab));
            read_twice(&app, &ms);
            assert_eq!(outcomes(&app).last().unwrap().2, OutcomeSource::Screen);
        }
        let view = app.grab_text(Some(&grab));
        let g = guide(&view);
        assert_eq!(g.status, GuideStatusView::Replan, "{read}");
        let last = g.history.last().unwrap();
        assert_eq!(
            (last.result, last.source),
            (OutcomeWord::Unexpected, OutcomeSource::Grab)
        );
        let unrevealed = g.item.modifiers.iter().find(|m| m.unrevealed).unwrap();
        assert_eq!(unrevealed.side, ch_app::ModSide::Prefix, "{read}");
        app.shutdown();
    }
}
