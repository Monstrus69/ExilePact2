//! The league names one answer holds, and the ones left out: private
//! leagues, the two `Early Access` names and names that are not league
//! names. No test reaches the network.

use ep_prices::{
    answer_leagues, feed_leagues, is_private_league, league_name_problem, read_feed_leagues,
    Refreshed, LEFT_OUT_LEAGUES, MAX_TRADE_LEAGUES, MAX_TRADE_LEAGUE_CHARS, NOT_THE_FEED,
};
use serde_json::{json, Value};

fn answer(leagues: &[&str]) -> Value {
    let markets: Vec<Value> = leagues.iter().map(|l| json!({ "league": l })).collect();
    json!({ "markets": markets })
}

#[test]
fn the_names_are_read_once_each_in_the_answers_order() {
    let a = answer(&["Standard", "B", "Standard", "A", "B"]);
    assert_eq!(answer_leagues(&a).unwrap(), ["Standard", "B", "A"]);
    let want = Refreshed {
        leagues: vec!["Standard".to_string(), "B".to_string(), "A".to_string()],
        skipped: 0,
    };
    assert_eq!(feed_leagues(&a), Ok(want.clone()));
    assert_eq!(read_feed_leagues(200, a.to_string().as_bytes()), Ok(want));
    for bad in [
        json!([]),
        json!({ "markets": 1 }),
        json!({ "markets": [{ "league": "Standard" }, {}] }),
        json!({ "markets": [{ "league": 3 }] }),
    ] {
        assert_eq!(answer_leagues(&bad), Err(NOT_THE_FEED.to_string()), "{bad}");
        assert_eq!(feed_leagues(&bad), Err(NOT_THE_FEED.to_string()), "{bad}");
    }
}

#[test]
fn private_early_access_and_bad_names_are_left_out() {
    let long = "x".repeat(MAX_TRADE_LEAGUE_CHARS + 1);
    let a = answer(&[
        "Conquerors of Wraeclast (PL12345)",
        LEFT_OUT_LEAGUES[0],
        "Conquerors of Wraeclast",
        LEFT_OUT_LEAGUES[1],
        " Standard",
        "",
        "a\nb",
        &long,
    ]);
    assert_eq!(
        feed_leagues(&a),
        Ok(Refreshed {
            leagues: vec!["Conquerors of Wraeclast".to_string()],
            skipped: 7,
        })
    );
    // With none left the answer is refused, and no reason names a league.
    assert_eq!(
        feed_leagues(&answer(&LEFT_OUT_LEAGUES)),
        Err("the answer names no public league".to_string())
    );
    assert_eq!(
        feed_leagues(&answer(&[])),
        Err("the answer names no public league".to_string())
    );
}

#[test]
fn more_leagues_than_the_limit_are_refused() {
    let names: Vec<String> = (0..=MAX_TRADE_LEAGUES).map(|n| format!("L{n}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let kept = feed_leagues(&answer(&names[..MAX_TRADE_LEAGUES])).unwrap();
    assert_eq!(kept.leagues.len(), MAX_TRADE_LEAGUES);
    assert_eq!(
        feed_leagues(&answer(&names)),
        Err("the answer names more than 50 leagues".to_string())
    );
}

#[test]
fn a_league_name_is_checked_as_it_stands() {
    assert_eq!(league_name_problem("Standard"), None);
    assert_eq!(
        league_name_problem(&"x".repeat(MAX_TRADE_LEAGUE_CHARS)),
        None
    );
    for (name, why) in [
        ("", "the league name is empty"),
        (
            &"x".repeat(MAX_TRADE_LEAGUE_CHARS + 1),
            "the league name is longer than 64 characters",
        ),
        ("a\u{7}b", "the league name holds a control character"),
    ] {
        assert_eq!(league_name_problem(name).as_deref(), Some(why));
    }
    for private in ["Conquerors of Wraeclast (PL12345)", "(PL7)"] {
        assert!(is_private_league(private), "{private}");
    }
    for public in [
        "Conquerors of Wraeclast",
        "x (PL)",
        "x (PL12a)",
        "x (PL12) ",
    ] {
        assert!(!is_private_league(public), "{public}");
    }
}

#[test]
fn a_bad_status_or_body_gives_no_names() {
    let good = answer(&["Standard"]).to_string();
    assert!(read_feed_leagues(200, good.as_bytes()).is_ok());
    assert_eq!(
        read_feed_leagues(503, good.as_bytes()),
        Err("GGG's exchange data answered 503".to_string())
    );
    assert_eq!(read_feed_leagues(200, b"{"), Err(NOT_THE_FEED.to_string()));
}
