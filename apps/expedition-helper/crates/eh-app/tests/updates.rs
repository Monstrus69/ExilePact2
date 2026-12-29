//! The update check and the install: what the app sends and when, through a
//! GitHub that counts ([`common::github`]) beside the count of price requests.
//!
//! [`sent`] is the one instrument here. The first test asks it after everything
//! a player can do but the three things that ask, and it says nothing went out;
//! the second does each of those three, and it says which request that was.

mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use common::github::{self, a_newer_one, payload, releases, signing, status, NEWER, RUNNING};
use common::{lock, prices_on, until, Game, Rig, HOUR, NOW, RUNNING_EXE};
use eh_app::eh_watch::Unseen;
use eh_app::ep_update::{
    AppSettingsView, AssetKind, InstallState, TransportError, UpdateState, Version,
    EXPEDITION_HELPER,
};
use eh_app::{UpdateSetup, TICK_EVERY};
use serde_json::{json, Value};

const AN_HOUR: Duration = Duration::from_secs(3600);
const A_DAY: Duration = Duration::from_secs(24 * 3600);
const LIST: &[&str] = &["lx Swift Alloy", "10x Divine Orb"];
const WHOLE: (Unseen, Unseen) = (Unseen::No, Unseen::No);

fn checks_on() -> Option<Value> {
    Some(json!({ "check_updates": true }))
}

/// The requests sent: for prices, for the release list and for a file of a
/// release. Waits first until every check the log says was begun has sent its
/// request or was taken back.
fn sent(rig: &Rig) -> (usize, usize, usize) {
    until("every check begun is sent or taken back", || {
        begun(rig) == rig.github.lists() + taken_back(rig)
    });
    (
        rig.asked().len(),
        rig.github.lists(),
        rig.github.downloads().len(),
    )
}

fn begun(rig: &Rig) -> usize {
    let log = rig.log_of_this_run();
    log.matches("updates: check started").count()
}

fn taken_back(rig: &Rig) -> usize {
    let log = rig.log_of_this_run();
    log.matches("updates: not sent, automatic checks were turned off first")
        .count()
}

fn switch(rig: &Rig, on: bool) {
    rig.set(json!({ "check_updates": on }));
}

/// Moves the switch once the next check has begun and before its request can go
/// out. On threads of their own, since the window is told one thing at a time.
fn once_begun(rig: &Rig, moves: &'static [bool]) {
    let app = Arc::clone(&rig.app);
    *lock(&rig.shell.as_a_check_begins) = Some(Box::new(move || {
        for on in moves {
            let mover = Arc::clone(&app);
            let patch = json!({ "check_updates": on });
            std::thread::spawn(move || mover.update_settings(&patch).unwrap());
            until("the switch moves", || {
                app.app_settings().check_updates == *on
            });
        }
    }));
}

/// Whether what [`once_begun`] was told to do was done.
fn it_happened(rig: &Rig) -> bool {
    lock(&rig.shell.as_a_check_begins).is_none()
}

/// What the section shows, once the check that runs is over and the window was
/// told.
fn rest(rig: &Rig) -> AppSettingsView {
    until("the check ends", || {
        let now = rig.app.app_settings();
        let told = rig.shell.app_settings().pop().is_none_or(|v| v == now);
        now.update.state != UpdateState::Checking && told
    });
    rig.app.app_settings()
}

/// The slow tick, at this time on the clock.
fn tick_at(rig: &Rig, time: Duration) {
    rig.shell.set_clock(time);
    rig.app.tick();
    rest(rig);
}

/// Every slow tick after `from` and up to `to`.
fn ticks(rig: &Rig, from: Duration, to: Duration) {
    let mut time = from + TICK_EVERY;
    while time <= to {
        tick_at(rig, time);
        time += TICK_EVERY;
    }
}

/// An app that runs, its clock at 0.
fn started(settings: Option<Value>) -> Rig {
    let rig = Rig::with(NOW, settings);
    rig.shell.set_clock(Duration::ZERO);
    rig.app.start();
    rig
}

/// One that found a newer version, by hand.
fn with_a_newer_one() -> Rig {
    let rig = started(None);
    *lock(&rig.github.usual) = a_newer_one();
    rig.app.check_for_updates();
    assert_eq!(rest(&rig).install.state, InstallState::Ready);
    rig
}

fn lines(rig: &Rig) -> Vec<String> {
    let log = rig.log();
    let of_updates = |l: &str| l.find("updates: ").map(|at| l[at..].to_string());
    log.lines().filter_map(of_updates).collect()
}

fn folder(rig: &Rig) -> Vec<String> {
    let files = std::fs::read_dir(rig.exe.parent().unwrap()).unwrap();
    let mut names: Vec<String> = files
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn exe(rig: &Rig) -> Vec<u8> {
    std::fs::read(&rig.exe).unwrap()
}

fn quits(rig: &Rig) -> usize {
    rig.shell.quits.load(Ordering::SeqCst)
}

fn until_install(rig: &Rig, state: InstallState) -> AppSettingsView {
    let holds = |v: &AppSettingsView| v.install.state == state;
    until("the install gets there", || {
        rig.shell.app_settings().last().is_some_and(holds)
    });
    rig.app.app_settings()
}

// ---------------------------------------------------------------------------
// Nothing without permission.

#[test]
fn nothing_is_sent_with_both_settings_off() {
    let before_there_were_switches = json!({
        "schema": 1, "enabled": true, "league": "Conquerors of Wraeclast", "theme": "exile",
    });
    let both_off = json!({ "prices": false, "check_updates": false });
    for file in [None, Some(before_there_were_switches), Some(both_off)] {
        let mut game = Game::before_the_prices(NOW, file);
        let _ = (game.view(), game.rig.app.app_settings());
        for patch in [
            json!({ "enabled": false }),
            json!({ "enabled": true }),
            json!({ "theme": "claude" }),
            json!({ "league": "Conquerors of Wraeclast" }),
            // Set to what they are, which is no permission.
            json!({ "prices": false, "check_updates": false }),
        ] {
            game.rig.set(patch);
        }
        game.settle(LIST, WHOLE);
        assert!(game.up(), "the list is labelled");
        game.close();
        game.look();
        assert!(!game.up());
        let refused = game.rig.app.install_update();
        assert_eq!(refused.unwrap_err(), "no newer version is known");
        game.rig.app.cancel_update();

        for tick in 1..=48 * 60 {
            game.rig.shell.set_now(NOW + tick * TICK_EVERY.as_secs());
            game.pass(TICK_EVERY);
            game.rig.app.tick();
        }
        let rig = &game.rig;
        assert_eq!(sent(rig), (0, 0, 0));
        assert_eq!(rig.app.app_settings().update.text, "Not checked yet.");
        assert!(rig.shell.app_settings().is_empty(), "nothing to tell");
        assert_eq!(
            lines(rig),
            ["updates: install refused: no newer version is known"]
        );
        rig.app.shutdown();
        assert_eq!(sent(rig), (0, 0, 0));
    }
}

/// The control of the test above, by the same count.
#[test]
fn each_switch_sends_its_own_request_and_no_other() {
    for (switched, want) in [
        (Some("prices"), (1, 0, 0)),
        (Some("check_updates"), (0, 1, 0)),
        (None, (0, 1, 0)),
    ] {
        let mut game = Game::before_the_prices(NOW, None);
        assert_eq!(sent(&game.rig), (0, 0, 0));
        match switched {
            Some(key) => game.rig.set(json!({ key: true })),
            None => game.rig.app.check_for_updates(),
        }
        assert_eq!(sent(&game.rig), want);
        // What the first test does sends nothing more.
        game.rig.set(json!({ "enabled": false }));
        game.rig.set(json!({ "enabled": true, "theme": "claude" }));
        game.settle(LIST, WHOLE);
        game.close();
        game.look();
        rest(&game.rig);
        for _ in 0..60 {
            game.pass(TICK_EVERY);
            game.rig.app.tick();
        }
        assert_eq!(sent(&game.rig), want);
    }

    // Saved as on, each asks at the start, for itself alone.
    let both = json!({ "prices": true, "check_updates": true });
    for (file, want) in [
        (prices_on(), (1, 0, 0)),
        (checks_on(), (0, 1, 0)),
        (Some(both), (1, 1, 0)),
    ] {
        let rig = Rig::with(NOW, file);
        assert_eq!(sent(&rig), (0, 0, 0), "not before it");
        rig.app.start();
        rig.app.start();
        assert_eq!(sent(&rig), want);
        assert_eq!(rig.shell.asks().first().copied().unwrap_or(HOUR), HOUR);
    }
}

// ---------------------------------------------------------------------------
// The switch and the checks.

#[test]
fn check_updates_is_off_by_default_and_saved() {
    for file in [
        None,
        Some(json!({ "schema": 1 })),
        // Only `true` is a permission.
        Some(json!({ "check_updates": "true" })),
        Some(json!({ "check_updates": 1 })),
        Some(json!({ "check_updates": null })),
    ] {
        let rig = started(file.clone());
        assert!(!rig.app.app_settings().check_updates, "{file:?}");
        assert_eq!(sent(&rig), (0, 0, 0), "{file:?}");
        assert!(rig.log().contains(", update checks off,"), "{}", rig.log());
    }

    let rig = started(None);
    for bad in [
        json!({ "check_updates": "yes" }),
        json!({ "check_updates": true, "more": 1 }),
        json!({ "check_updates": true, "league": "Nowhere" }),
    ] {
        assert!(rig.app.update_settings(&bad).is_err(), "{bad}");
    }
    assert!(!rig.app.app_settings().check_updates);
    switch(&rig, true);
    assert!(rest(&rig).check_updates);
    assert_eq!(rig.saved()["check_updates"], true);
    assert_eq!(rig.saved()["prices"], false, "the other one is as it was");
    rig.app.shutdown();

    let again = Rig::over(NOW, rig.dir);
    assert!(again.app.app_settings().check_updates);
    switch(&again, false);
    assert_eq!(again.saved()["check_updates"], false);
    assert!(!again.shell.app_settings().pop().unwrap().check_updates);
    again.app.start();
    assert_eq!(sent(&again), (0, 0, 0));
    let log = again.log();
    for said in ["automatic checks turned on", "automatic checks turned off"] {
        assert_eq!(log.matches(said).count(), 1, "{log}");
    }

    // Without a word from the glue there is no way to GitHub at all.
    let unset = UpdateSetup::default();
    assert_eq!(unset.product, EXPEDITION_HELPER);
    assert!(unset.config.transport.is_none() && unset.config.public_key.is_none());
}

#[test]
fn a_check_asked_for_by_hand_sends_one_request() {
    let rig = started(None);
    *lock(&rig.github.usual) = a_newer_one();
    rig.github.hold_lists(true);
    rig.app.check_for_updates();
    let checking = rig.app.app_settings();
    assert_eq!(checking.update.state, UpdateState::Checking);
    assert_eq!(rig.shell.app_settings(), std::slice::from_ref(&checking));
    // Another press while it is out, and an install, which waits for it.
    rig.app.check_for_updates();
    let refused = rig.app.install_update();
    assert_eq!(refused.unwrap_err(), "a check is running");
    rig.github.hold_lists(false);

    let found = rest(&rig);
    assert_eq!(sent(&rig), (0, 1, 0));
    assert_eq!(
        found.update.text,
        "Expedition Helper 1.3.0 is available. You have 1.0.0."
    );
    assert_eq!(found.update.newer.as_deref(), Some("1.3.0"));
    assert_eq!(found.install.text, "Install 1.3.0 and restart");
    assert!(!found.check_updates, "the switch stays as it was");
    assert_eq!(rig.shell.app_settings(), [checking, found]);
    assert_eq!(
        lines(&rig),
        [
            "updates: check started (manual)",
            "updates: install refused: a check is running",
            "updates: 1.3.0 available (running 1.0.0)",
        ]
    );
    // It is no permission for a next one, nor for the download.
    ticks(&rig, Duration::ZERO, 2 * A_DAY);
    assert_eq!(sent(&rig), (0, 1, 0));
    // Each press is one more.
    rig.app.check_for_updates();
    rest(&rig);
    assert_eq!(sent(&rig), (0, 2, 0));
}

#[test]
fn automatic_checks_run_at_once_then_daily() {
    let at_the_start = started(checks_on());
    let at_the_switch = started(None);
    switch(&at_the_switch, true);
    for rig in [at_the_start, at_the_switch] {
        rest(&rig);
        assert_eq!(sent(&rig), (0, 1, 0), "at once");
        assert_eq!(
            lines(&rig)[lines(&rig).len() - 2..],
            [
                "updates: check started (automatic)",
                "updates: up to date (running 1.0.0, latest 1.0.0)",
            ]
        );
        let mut from = Duration::ZERO;
        for day in 1..=2 {
            let due = day * A_DAY;
            ticks(&rig, from, due - TICK_EVERY);
            assert_eq!(sent(&rig), (0, day as usize, 0), "not before it is due");
            tick_at(&rig, due);
            assert_eq!(sent(&rig), (0, day as usize + 1, 0), "day {day}");
            from = due;
        }
        assert_eq!(rig.app.app_settings().update.state, UpdateState::UpToDate);
    }
}

#[test]
fn a_failed_automatic_check_is_tried_again_after_an_hour() {
    let rig = started(None);
    *lock(&rig.github.usual) = Err(TransportError::Unreachable);
    switch(&rig, true);
    assert_eq!(
        rest(&rig).update.text,
        "Could not check for updates: GitHub could not be reached."
    );
    for tries in 1..=3 {
        let last = (tries - 1) * AN_HOUR;
        ticks(&rig, last, last + AN_HOUR - TICK_EVERY);
        assert_eq!(sent(&rig), (0, tries as usize, 0), "not before the hour");
        tick_at(&rig, last + AN_HOUR);
        assert_eq!(sent(&rig), (0, tries as usize + 1, 0));
    }
    // One that works is followed by the day.
    *lock(&rig.github.usual) = releases(&[RUNNING], true);
    tick_at(&rig, 4 * AN_HOUR);
    assert_eq!(sent(&rig), (0, 5, 0));
    ticks(&rig, 4 * AN_HOUR, 4 * AN_HOUR + A_DAY - TICK_EVERY);
    assert_eq!(sent(&rig), (0, 5, 0));
    // And one by hand that fails does not bring the next one forward.
    let by_hand = 4 * AN_HOUR + A_DAY - TICK_EVERY;
    *lock(&rig.github.usual) = status(500);
    rig.app.check_for_updates();
    rest(&rig);
    ticks(&rig, by_hand, by_hand + 3 * AN_HOUR);
    assert_eq!(sent(&rig), (0, 6, 0));
    tick_at(&rig, by_hand + A_DAY);
    assert_eq!(sent(&rig), (0, 7, 0));
}

#[test]
fn switching_on_sends_nothing_when_a_check_already_started_in_this_run() {
    // By hand, and while it is still out; then the switch itself, off and on.
    let rig = started(None);
    rig.github.hold_lists(true);
    rig.app.check_for_updates();
    switch(&rig, true);
    rig.github.hold_lists(false);
    assert!(rest(&rig).check_updates);
    for on in [false, true, false, true] {
        switch(&rig, on);
        rest(&rig);
    }
    assert_eq!(sent(&rig), (0, 1, 0));
    ticks(&rig, Duration::ZERO, A_DAY - TICK_EVERY);
    assert_eq!(sent(&rig), (0, 1, 0));
    tick_at(&rig, A_DAY);
    assert_eq!(sent(&rig), (0, 2, 0), "a day after the one by hand");
    // The next run knows nothing of it.
    rig.app.shutdown();
    let again = Rig::over(NOW, rig.dir);
    again.app.start();
    until("the check at its start", || again.github.lists() == 1);
}

#[test]
fn switching_updates_off_stops_the_automatic_checks() {
    let rig = started(checks_on());
    rest(&rig);
    switch(&rig, false);
    ticks(&rig, Duration::ZERO, 3 * A_DAY);
    assert_eq!(sent(&rig), (0, 1, 0));
    // The control: on again, the one that is due by now goes out.
    switch(&rig, true);
    rest(&rig);
    assert_eq!(sent(&rig), (0, 2, 0));

    // Off while one is out: it ends, and none follows, not even the one an
    // hour after a failure.
    rig.github.hold_lists(true);
    lock(&rig.github.next).push_back(status(500));
    rig.shell.set_clock(4 * A_DAY);
    rig.app.tick();
    assert_eq!(sent(&rig), (0, 3, 0));
    switch(&rig, false);
    rig.github.hold_lists(false);
    let view = rest(&rig);
    assert_eq!(
        (view.update.state, view.check_updates),
        (UpdateState::Failed, false)
    );
    ticks(&rig, 4 * A_DAY, 6 * A_DAY);
    assert_eq!(sent(&rig), (0, 3, 0));
}

#[test]
fn a_check_switched_off_before_its_request_sends_nothing() {
    let rig = started(None);
    once_begun(&rig, &[false]);
    switch(&rig, true);
    assert_eq!(sent(&rig), (0, 0, 0));
    assert!(it_happened(&rig));
    // The section is as if the check had not run: no wait, and no failure.
    let view = rest(&rig);
    assert_eq!(view.update.text, "Not checked yet.");
    assert!(!view.check_updates);
    let log = rig.log();
    assert!(!log.contains("check failed"), "{log}");
    assert_eq!((begun(&rig), taken_back(&rig)), (1, 1), "{log}");
    ticks(&rig, Duration::ZERO, 2 * AN_HOUR);
    assert_eq!(sent(&rig), (0, 0, 0));
}

#[test]
fn switched_on_again_after_that_checks_at_once() {
    let rig = started(None);
    once_begun(&rig, &[false]);
    switch(&rig, true);
    assert_eq!(sent(&rig), (0, 0, 0));
    switch(&rig, true);
    assert_eq!(rest(&rig).update.state, UpdateState::UpToDate);
    assert_eq!(sent(&rig), (0, 1, 0));

    // The one a day later, the same: what the last check found stays, and the
    // day it waited is not waited again.
    rig.shell.set_clock(A_DAY);
    once_begun(&rig, &[false]);
    rig.app.tick();
    assert_eq!(sent(&rig), (0, 1, 0));
    assert_eq!(rest(&rig).update.state, UpdateState::UpToDate);
    switch(&rig, true);
    rest(&rig);
    assert_eq!(sent(&rig), (0, 2, 0));

    // Off and on again within that moment are the one check that had begun.
    rig.shell.set_clock(2 * A_DAY);
    once_begun(&rig, &[false, true]);
    rig.app.tick();
    assert!(rest(&rig).check_updates);
    assert_eq!(sent(&rig), (0, 3, 0));
    assert!(it_happened(&rig));
    assert_eq!((begun(&rig), taken_back(&rig)), (5, 2), "{}", rig.log());
}

#[test]
fn a_check_by_hand_goes_out_whatever_the_switch_does_meanwhile() {
    let moves: [&'static [bool]; 3] = [&[], &[true], &[true, false]];
    for moves in moves {
        let rig = started(None);
        once_begun(&rig, moves);
        rig.app.check_for_updates();
        assert_eq!(rest(&rig).update.state, UpdateState::UpToDate);
        assert!(it_happened(&rig));
        assert_eq!(sent(&rig), (0, 1, 0), "{moves:?}");
        assert_eq!(taken_back(&rig), 0);
    }
}

#[test]
fn an_automatic_check_of_an_app_that_stops_first_sends_nothing() {
    let rig = started(None);
    let app = Arc::clone(&rig.app);
    *lock(&rig.shell.as_a_check_begins) = Some(Box::new(move || app.shutdown()));
    switch(&rig, true);
    // The slow tick's thread and the check's each hold the app weakly.
    until("the check's thread ends", || Arc::weak_count(&rig.app) == 0);
    assert_eq!((begun(&rig), rig.github.lists()), (1, 0));
    assert_eq!(rig.app.app_settings().update.state, UpdateState::Idle);
    let log = rig.log();
    assert!(
        log.lines().last().unwrap().contains(" stop: after "),
        "{log}"
    );
}

#[test]
fn many_moves_of_the_switch_at_once_are_one_check() {
    let rig = Rig::with(NOW, None);
    rig.shell.set_clock(Duration::ZERO);
    std::thread::scope(|s| {
        for k in 0..4 {
            let app = &rig.app;
            s.spawn(move || {
                for n in 0..25 {
                    let patch = json!({ "check_updates": (n + k) % 2 == 0 });
                    app.update_settings(&patch).unwrap();
                    app.start();
                    app.tick();
                }
            });
        }
    });
    switch(&rig, true);
    let shown = rest(&rig);
    assert_eq!(sent(&rig), (0, 1, 0));
    assert_eq!(
        rig.shell.app_settings().pop(),
        Some(shown),
        "the newest last"
    );
    assert_eq!(rig.saved()["check_updates"], true);
}

#[test]
fn an_answer_after_the_app_stopped_changes_nothing() {
    let rig = started(None);
    rig.github.hold_lists(true);
    rig.app.check_for_updates();
    assert_eq!(sent(&rig), (0, 1, 0));
    rig.app.shutdown();
    let (told, log) = (rig.shell.app_settings().len(), rig.log());
    rig.github.hold_lists(false);
    rig.app.check_for_updates();
    rig.app.tick();
    assert!(rig.app.install_update().is_err());
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(rig.shell.app_settings().len(), told);
    assert_eq!(rig.github.lists(), 1);
    assert!(rig.log().starts_with(&log));
    assert!(!rig.log().contains("updates: up to date"), "{}", rig.log());
}

// ---------------------------------------------------------------------------
// The install.

#[test]
fn an_install_starts_only_from_its_command() {
    let rig = started(checks_on());
    *lock(&rig.github.usual) = a_newer_one();
    // Known from the start on, through two days of checks, one by hand and
    // every other command.
    ticks(&rig, Duration::ZERO, 2 * A_DAY);
    rig.app.check_for_updates();
    rest(&rig);
    switch(&rig, false);
    switch(&rig, true);
    rig.app.cancel_update();
    let known = rest(&rig);
    assert_eq!(known.install.state, InstallState::Ready);
    let checks = rig.github.lists();
    assert_eq!(sent(&rig), (0, checks, 0));
    assert_eq!((exe(&rig), folder(&rig).len()), (RUNNING_EXE.to_vec(), 1));

    rig.github.hold_the_exe_at(Some(0));
    rig.app.install_update().unwrap();
    until("the download", || rig.github.waiting.load(Ordering::SeqCst));
    // While it runs no check goes out, however long, and no second install.
    rig.app.check_for_updates();
    tick_at(&rig, 9 * A_DAY);
    let refused = rig.app.install_update();
    assert_eq!(refused.unwrap_err(), "an install is running");
    assert_eq!(sent(&rig), (0, checks, 2));
    assert_eq!(
        rig.github.downloads(),
        [AssetKind::Signature, AssetKind::Exe]
    );
    assert_eq!(exe(&rig), RUNNING_EXE, "not before all of it came");

    // *Cancel*: as before, and the button is there again.
    rig.app.cancel_update();
    until_install(&rig, InstallState::Ready);
    until("the partial download goes", || folder(&rig).len() == 1);
    assert_eq!((exe(&rig), quits(&rig)), (RUNNING_EXE.to_vec(), 0));
    assert_eq!(lines(&rig).last().unwrap(), "updates: install cancelled");
}

#[test]
fn an_install_restarts_through_the_quit_path() {
    let rig = with_a_newer_one();
    assert!(!rig.app.restart_requested());
    rig.app.install_update().unwrap();
    until("the app quits", || quits(&rig) == 1);
    assert!(rig.app.restart_requested());
    assert_eq!(exe(&rig), payload());
    assert_eq!(
        folder(&rig),
        ["Expedition Helper.exe", "Expedition Helper.exe.old"]
    );
    let old = rig.exe.with_file_name("Expedition Helper.exe.old");
    assert_eq!(std::fs::read(old).unwrap(), RUNNING_EXE);
    let shown: Vec<InstallState> = rig
        .shell
        .app_settings()
        .iter()
        .map(|v| v.install.state)
        .collect();
    let mut order = shown[shown
        .iter()
        .position(|s| *s == InstallState::Ready)
        .unwrap()..]
        .to_vec();
    order.dedup();
    assert_eq!(
        order,
        [
            InstallState::Ready,
            InstallState::Downloading,
            InstallState::Verifying,
            InstallState::Restarting,
        ]
    );
    // Nothing more starts, and the app quits once.
    let before = sent(&rig);
    rig.app.check_for_updates();
    tick_at(&rig, 9 * A_DAY);
    let refused = rig.app.install_update();
    assert_eq!(refused.unwrap_err(), "the app is restarting");
    assert_eq!((sent(&rig), quits(&rig)), (before, 1));

    // The way out is the usual one: what was set is saved, and the log closed.
    switch(&rig, true);
    rig.app.shutdown();
    assert!(rig.app.restart_requested(), "still, for the glue to see");
    assert_eq!(rig.saved()["check_updates"], true);
    let log = rig.log();
    let steps = [
        "updates: install of 1.3.0 started",
        "updates: signature of 1.3.0 checked",
        "updates: replaced the running exe with 1.3.0, restarting",
        " stop: after ",
    ];
    let at = steps.map(|step| log.find(step).unwrap_or_else(|| panic!("{step} in {log}")));
    assert!(at.is_sorted(), "{log}");
}

#[test]
fn a_failed_install_leaves_the_exe_and_offers_try_again() {
    let rig = with_a_newer_one();
    *lock(&rig.github.signature) = "another-key.minisig";
    rig.app.install_update().unwrap();
    let failed = until_install(&rig, InstallState::Failed);
    assert_eq!(
        failed.install.text,
        "Could not install Expedition Helper 1.3.0: the update is signed with another key."
    );
    assert_eq!(failed.update.newer.as_deref(), Some("1.3.0"));
    assert_eq!((exe(&rig), folder(&rig).len()), (RUNNING_EXE.to_vec(), 1));
    assert_eq!((quits(&rig), rig.app.restart_requested()), (0, false));

    // *Try again* is the same command.
    *lock(&rig.github.signature) = "payload.bin.minisig";
    rig.app.install_update().unwrap();
    until("the app quits", || quits(&rig) == 1);
    assert_eq!(exe(&rig), payload());
}

#[test]
fn closing_the_app_does_not_wait_for_an_install() {
    let rig = with_a_newer_one();
    rig.github.hold_the_exe_at(Some(8 * 1024));
    rig.app.install_update().unwrap();
    until("the download", || rig.github.waiting.load(Ordering::SeqCst));
    assert_eq!(folder(&rig).len(), 2, "the download, beside the exe");
    let told = rig.shell.app_settings().len();
    rig.app.shutdown();
    until("the partial download goes", || folder(&rig).len() == 1);
    assert_eq!(rig.shell.app_settings().len(), told);
    assert_eq!((exe(&rig), quits(&rig)), (RUNNING_EXE.to_vec(), 0));
    assert!(rig.log().lines().last().unwrap().contains(" stop: after "));
}

// ---------------------------------------------------------------------------
// The fixtures the page tests and the previews draw.

/// What the window is sent in each state, by the name of its fixture; those of
/// an install begin with `install-`.
fn states() -> Vec<(&'static str, AppSettingsView)> {
    let rig = started(None);
    let mut out = vec![("idle", rig.app.app_settings())];
    rig.github.hold_lists(true);
    rig.app.check_for_updates();
    out.push(("checking", rig.app.app_settings()));
    lock(&rig.github.next).push_back(a_newer_one());
    rig.github.hold_lists(false);
    rest(&rig);
    switch(&rig, true);
    out.push(("available", rig.app.app_settings()));
    for (name, answer) in [
        ("failed", status(500)),
        (
            "up-to-date",
            releases(&[RUNNING, Version::new(0, 9, 0)], true),
        ),
        ("no-release", releases(&[], true)),
        ("install-unsigned", releases(&[NEWER], false)),
    ] {
        lock(&rig.github.next).push_back(answer);
        rig.app.check_for_updates();
        out.push((name, rest(&rig)));
    }

    let rig = with_a_newer_one();
    rig.github.hold_the_exe_at(Some(24 * 1024));
    rig.app.install_update().unwrap();
    until("the download", || rig.github.waiting.load(Ordering::SeqCst));
    out.push(("install-downloading", rig.app.app_settings()));
    rig.github.hold_the_exe_at(None);
    until("the app quits", || quits(&rig) == 1);
    let told = rig.shell.app_settings();
    let verifying = |v: &&AppSettingsView| v.install.state == InstallState::Verifying;
    out.push((
        "install-verifying",
        told.iter().find(verifying).unwrap().clone(),
    ));
    out.push(("install-restarting", rig.app.app_settings()));

    let rig = with_a_newer_one();
    *lock(&rig.github.signature) = "another-key.minisig";
    rig.app.install_update().unwrap();
    out.push(("install-failed", until_install(&rig, InstallState::Failed)));
    out
}

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/app-settings")
}

fn json_files(dir: &Path) -> Vec<String> {
    let files = std::fs::read_dir(dir).expect("fixtures/app-settings");
    let mut names: Vec<String> = files
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".json"))
        .collect();
    names.sort();
    names
}

/// `EH_UPDATE_FIXTURES=1` writes them; read the difference afterwards.
#[test]
fn app_settings_fixtures_are_what_the_app_sends() {
    let states = states();
    if std::env::var("EH_UPDATE_FIXTURES").is_ok_and(|v| v == "1") {
        std::fs::create_dir_all(dir()).unwrap();
        for (name, view) in &states {
            let text = serde_json::to_string_pretty(&serde_json::to_value(view).unwrap()).unwrap();
            std::fs::write(dir().join(format!("{name}.json")), text + "\n").unwrap();
        }
    }
    let mut names: Vec<String> = states.iter().map(|(n, _)| format!("{n}.json")).collect();
    names.sort();
    assert_eq!(names.len(), 11);
    assert_eq!(json_files(&dir()), names, "one file for each state");
    for (name, view) in &states {
        // Each is the state it is named for.
        let state = match name.strip_prefix("install-") {
            Some(state) => (state, json!(view.install.state)),
            None => (*name, json!(view.update.state)),
        };
        assert_eq!(state.1, state.0, "{name}");
        let text = std::fs::read_to_string(dir().join(format!("{name}.json"))).unwrap();
        let fixture: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(fixture, serde_json::to_value(view).unwrap(), "{name}.json");
        assert!(!text.contains("://"), "{name}.json names an address");
    }
    let progress = states[7].1.install.progress.unwrap();
    let size = signing(github::PRODUCT.exe_name).len() as u64;
    assert_eq!((progress.bytes, progress.total), (24 * 1024, Some(size)));
}
