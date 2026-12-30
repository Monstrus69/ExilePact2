//! The view fixtures (`fixtures/views/*.json`), which the page tests and the
//! previews draw, read into the Rust view and back; and their lines are the
//! app's own words.

use std::collections::BTreeMap;
use std::path::PathBuf;

use eh_app::view::{NoPrices, PricesState, Status, Task};
use eh_app::View;
use serde_json::Value;

fn fixtures() -> BTreeMap<String, Value> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/views");
    let mut out = BTreeMap::new();
    for entry in std::fs::read_dir(&dir).expect("fixtures/views") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "json") {
            let text = std::fs::read_to_string(&path).unwrap();
            let value =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            out.insert(name, value);
        }
    }
    out
}

/// Why `value` is not a view as the app writes one.
fn round_trip(value: &Value) -> Result<(), String> {
    let view: View = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    let back = serde_json::to_value(&view).unwrap();
    if back != *value {
        return Err("it reads, and is written back otherwise".to_string());
    }
    Ok(())
}

#[test]
fn every_view_fixture_reads_into_the_view_and_back() {
    let all = fixtures();
    assert!(all.len() >= 40, "{} fixtures", all.len());
    for (name, value) in &all {
        assert_eq!(round_trip(value), Ok(()), "{name}.json");
    }

    // The control, on every fixture's own top level and one level in: a field
    // too many and a field too few are both seen.
    for (name, value) in &all {
        let mut more = value.clone();
        more["status"]["colour"] = Value::from("red");
        assert!(round_trip(&more).is_err(), "{name}: a field too many");
        for key in value.as_object().unwrap().keys() {
            let mut less = value.clone();
            less.as_object_mut().unwrap().remove(key);
            assert!(round_trip(&less).is_err(), "{name}: without {key}");
        }
    }
}

/// A fixture's labels stand in their window, and only a view that shows the
/// app at work has them.
#[test]
fn a_fixtures_labels_fill_their_window() {
    let (mut with_labels, mut with_runes) = (0, 0);
    for (name, value) in fixtures() {
        let view: View = serde_json::from_value(value).unwrap();
        assert!(view.leagues.contains(&view.league), "{name}");
        let Some(labels) = view.labels else {
            continue;
        };
        with_labels += 1;
        assert!(view.enabled, "{name}");
        assert!(!labels.items.is_empty(), "{name}");
        let (mut right, mut bottom) = (0, 0);
        let mut left = u32::MAX;
        for item in &labels.items {
            assert!(!item.lines.is_empty(), "{name}");
            assert_eq!(item.width, labels.items[0].width, "{name}: one width a set");
            assert_eq!(item.left, labels.items[0].left, "{name}: one column");
            left = left.min(item.left - item.notch.map_or(0, |n| n.depth));
            right = right.max(item.left + item.width);
            bottom = bottom.max(item.top + item.height);
        }
        // The rune labels stand right of the others, one column of one width.
        let values_end = right;
        for rune in &labels.runes {
            assert!(!rune.lines.is_empty(), "{name}");
            assert_eq!(rune.width, labels.runes[0].width, "{name}: runes' width");
            assert_eq!(rune.left, values_end + 4, "{name}: the runes' column");
            right = right.max(rune.left + rune.width);
            bottom = bottom.max(rune.top + rune.height);
        }
        with_runes += usize::from(!labels.runes.is_empty());
        assert_eq!(left, 0, "{name}");
        let tops = labels.items.iter().map(|i| i.top);
        let tops = tops.chain(labels.runes.iter().map(|r| r.top));
        assert_eq!(tops.min(), Some(0), "{name}");
        assert_eq!(
            (right, bottom),
            (labels.window.width, labels.window.height),
            "{name}"
        );
    }
    assert!(with_labels >= 12, "{with_labels}");
    assert!(with_runes >= 7, "{with_runes}");
}

/// The lines of the main window's fixtures are what [`eh_app::view`] writes
/// for their states, so a page is never tried with words the app has not.
#[test]
fn the_fixtures_speak_the_apps_words() {
    let all = fixtures();
    let view = |name: &str| -> View {
        let value = all.get(name).unwrap_or_else(|| panic!("no {name}.json"));
        serde_json::from_value(value.clone()).unwrap()
    };
    let hour_end = "15:00 UTC, 2026-12-28";
    let usual = PricesState::In {
        hour_end,
        age: Some(7200),
    };
    let none = |why| PricesState::None {
        why,
        hour_end,
        league: "Hardcore",
    };
    let labels = |count| Status::Labels { count };
    for (name, status, prices) in [
        ("window-empty", Status::Ready, usual.clone()),
        ("window-best", labels(5), usual.clone()),
        ("window-highest-known", labels(5), usual.clone()),
        ("window-equal-best", labels(3), usual.clone()),
        ("window-asking", labels(4), PricesState::Asking { hour_end }),
        ("window-failed", labels(4), none(NoPrices::NoAnswer)),
        (
            "window-league-empty",
            labels(4),
            none(NoPrices::NoneForLeague),
        ),
        ("window-off", Status::Off, usual.clone()),
        ("window-not-in-front", Status::NotInFront, usual.clone()),
        ("window-first-look", Status::FirstLook, usual.clone()),
        ("window-no-room", Status::NoRoom, usual.clone()),
        ("window-long-list", labels(7), usual.clone()),
        ("window-no-ocr", Status::NoEnglishOcr, usual.clone()),
        (
            "window-call-failed",
            Status::CallFailed {
                task: Task::SeeTheGame,
                call: "BitBlt".to_string(),
            },
            usual.clone(),
        ),
        ("window-black-copies", Status::BlackCopies, usual.clone()),
        ("window-list-no-rows", Status::NoRowsFound, usual.clone()),
        (
            "window-list-no-text",
            Status::NoTextRead { rows: 5 },
            usual.clone(),
        ),
        ("window-list-unsettled", Status::Unsettled, usual.clone()),
        ("window-prices-off", Status::Ready, none(NoPrices::Off)),
        ("window-prices-off-list", labels(4), none(NoPrices::Off)),
        ("window-runes", labels(7), usual.clone()),
    ] {
        let v = view(name);
        assert_eq!(v.prices_on, prices != none(NoPrices::Off), "{name}");
        assert_eq!(v.status, status.line(), "{name}");
        assert_eq!(v.prices, prices.line(), "{name}");
    }
}
