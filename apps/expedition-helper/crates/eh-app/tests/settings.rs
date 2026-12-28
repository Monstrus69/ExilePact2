//! The settings: what is on at first, what is kept, and what is refused; the
//! log; and the order the views go out in.

mod common;

use common::{feed, market, Rig, NOW};
use eh_app::{Theme, View};
use serde_json::json;

const OFF: &str = "Off: the app is not looking at the screen.";

fn theme(view: &View) -> Theme {
    view.theme
}

#[test]
fn the_switch_is_on_and_the_theme_is_exile_at_first() {
    let rig = Rig::new();
    let view = rig.app.view();
    assert!(view.enabled);
    assert_eq!(theme(&view), Theme::Exile);
    assert_eq!(view.league, "Conquerors of Wraeclast");
    assert_eq!(view.version, "1.0.0");
    assert_eq!(view.labels, None);
    assert!(view.last.result.text.starts_with("None read yet."));
    assert_ne!(view.status.text, OFF);
}

#[test]
fn every_control_saves_itself_and_is_read_back() {
    let rig = Rig::new();
    rig.app.start();
    rig.answer(&feed(vec![market("Standard", "Divine Orb", 1, 9)]));
    rig.set(json!({ "enabled": false }));
    assert_eq!(rig.app.view().status.text, OFF);
    rig.set(json!({ "league": "Standard" }));
    rig.set(json!({ "theme": "claude" }));
    let sent = rig.shell.views();
    assert_eq!(sent.last(), Some(&rig.app.view()));
    rig.app.shutdown();

    let again = Rig::over(NOW, rig.dir);
    let view = again.app.view();
    assert!(!view.enabled);
    assert_eq!(view.status.text, OFF);
    assert_eq!(view.league, "Standard");
    assert_eq!(theme(&view), Theme::Claude);
}

#[test]
fn a_change_that_does_not_fit_is_refused_whole() {
    let rig = Rig::new();
    let before = rig.app.view();
    for bad in [
        json!({ "theme": "claude", "enabled": "no" }),
        json!({ "theme": "claude", "league": "Nowhere" }),
        json!({ "theme": "claude", "more": 1 }),
        json!(null),
    ] {
        assert!(rig.app.update_settings(&bad).is_err(), "{bad}");
        assert_eq!(rig.app.view(), before, "{bad}");
    }
    assert!(!rig.dir.path().join("settings.json").exists());
    // The control.
    rig.set(json!({ "theme": "claude" }));
    assert_eq!(theme(&rig.app.view()), Theme::Claude);
}

#[test]
fn a_file_that_does_not_read_is_said_in_the_log_and_the_app_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("settings.json"), "{not json").unwrap();
    let rig = Rig::over(NOW, dir);
    assert!(rig.app.view().enabled);
    rig.app.start();
    assert!(rig.log().contains("error: settings: "), "{}", rig.log());
}

#[test]
fn a_change_that_cannot_be_saved_holds_and_is_logged() {
    let rig = Rig::new();
    // A folder where the file belongs: the write fails as a locked one does.
    std::fs::create_dir(rig.dir.path().join("settings.json")).unwrap();
    rig.set(json!({ "theme": "claude" }));
    assert_eq!(theme(&rig.app.view()), Theme::Claude);
    assert!(rig.log().contains("error: settings: "), "{}", rig.log());
}

#[test]
fn without_a_folder_to_write_in_the_app_still_runs() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join(".git")).unwrap();
    let rig = Rig::over(NOW, dir);
    rig.app.start();
    rig.answer(&feed(vec![market("Standard", "Divine Orb", 1, 9)]));
    rig.set(json!({ "league": "Standard" }));
    assert_eq!(rig.app.prices().unwrap().divine_rate, Some(9.0));
    rig.app.shutdown();
    let left: Vec<_> = std::fs::read_dir(rig.dir.path()).unwrap().collect();
    assert_eq!(
        left.len(),
        1,
        "nothing is written into a checkout: {left:?}"
    );
}

#[test]
fn the_log_has_a_start_and_a_stop_line() {
    let rig = Rig::new();
    rig.app.start();
    rig.answer(&feed(vec![]));
    rig.app.shutdown();
    rig.app.shutdown();
    let log = rig.log();
    let lines: Vec<&str> = log.lines().collect();
    assert!(
        lines[0].contains(" start: Expedition Helper 1.0.0"),
        "{log}"
    );
    assert!(lines.last().unwrap().contains(" stop: after "), "{log}");
    assert_eq!(log.matches(" stop: ").count(), 1, "{log}");
}

#[test]
fn views_go_out_one_at_a_time_and_the_newest_last() {
    let rig = Rig::new();
    std::thread::scope(|s| {
        for k in 0..4 {
            let app = &rig.app;
            s.spawn(move || {
                for n in 0..25 {
                    let theme = if (n + k) % 2 == 0 { "claude" } else { "exile" };
                    let patch = json!({ "theme": theme, "enabled": n % 3 == 0 });
                    app.update_settings(&patch).unwrap();
                }
            });
        }
    });
    let views = rig.shell.views();
    assert!(views.len() > 1);
    assert_eq!(views.last(), Some(&rig.app.view()));
    assert!(!rig
        .shell
        .overlapped
        .load(std::sync::atomic::Ordering::SeqCst));
    // What was saved last is what is shown last.
    let saved = rig.saved();
    assert_eq!(saved["theme"], rig.app.view().theme.name());
    assert_eq!(saved["enabled"], rig.app.view().enabled);
}
