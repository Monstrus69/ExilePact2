//! The one price request: when it is sent, what is made of its answer, and
//! what the main window says of it.

mod common;

use common::{feed, market, ok, Reply, Rig, HOUR, HOUR_END, NOW};
use eh_app::{Answer, AskError};
use serde_json::json;

const DEFAULT: &str = "Conquerors of Wraeclast";

fn status(status: u16, body: &[u8]) -> Reply {
    Ok(Answer {
        status,
        body: body.to_vec(),
    })
}

/// Two leagues that price a Divine Orb apart, one the app leaves out and one
/// named without a trade.
fn two_leagues() -> serde_json::Value {
    feed(vec![
        market(DEFAULT, "Divine Orb", 10, 4000),
        market(DEFAULT, "Runic Alloy", 100, 500),
        market("Standard", "Divine Orb", 10, 9000),
        market("HC Early Access", "Divine Orb", 1, 7),
        market("Friends (PL123)", "Divine Orb", 1, 7),
        market("Hardcore", "Divine Orb", 0, 0),
    ])
}

fn divine(rig: &Rig) -> Option<f64> {
    rig.app.prices()?.divine_rate
}

#[test]
fn prices_are_asked_for_once_at_start() {
    // The switch says whether to look at the screen, not whether to ask.
    for enabled in [true, false] {
        let rig = Rig::with(NOW, Some(json!({ "enabled": enabled })));
        assert!(rig.shell.asks().is_empty(), "nothing before the start");
        rig.app.start();
        rig.app.start();
        let view = rig.app.view();
        assert_eq!(
            view.prices.text,
            format!("Asking GGG's exchange data for the hour to {HOUR_END}.")
        );
        assert!(!view.prices.warning);
        assert_eq!(rig.app.prices(), None, "no price while asking");
        // Only the saved league is known before the answer.
        assert_eq!(view.leagues, [DEFAULT]);

        let view = rig.answer(&two_leagues());
        assert_eq!(
            view.prices.text,
            format!("Prices from the hour to {HOUR_END}, 1 hour old.")
        );
        assert_eq!(view.leagues, [DEFAULT, "Standard", "Hardcore"]);
        assert_eq!(divine(&rig), Some(400.0));
        assert_eq!(rig.shell.views().last(), Some(&view), "the pages were told");

        for hour in 1..5 {
            rig.shell.set_now(NOW + hour * 3600);
            rig.app.tick();
        }
        rig.set(json!({ "enabled": !enabled }));
        rig.set(json!({ "enabled": enabled }));
        assert_eq!(rig.shell.asks(), [HOUR]);
    }
}

#[test]
fn no_second_request_after_a_failure_or_a_league_change() {
    let too_large = Err(AskError::TooLarge);
    let offline = Err(AskError::NoAnswer(
        "the server cannot be reached".to_string(),
    ));
    let cases: Vec<(&str, Reply, &str)> = vec![
        ("offline", offline, "no answer from GGG"),
        ("429", status(429, b"{}"), "GGG asked to wait"),
        ("404", status(404, b""), "no answer from GGG"),
        ("500", status(500, b"oops"), "no answer from GGG"),
        ("not JSON", status(200, b"<html>"), "answer not understood"),
        (
            "another shape",
            ok(&json!({ "trades": [] })),
            "answer not understood",
        ),
        (
            "a market without a league",
            ok(&json!({ "markets": [{ "market_pair": ["a", "b"] }] })),
            "answer not understood",
        ),
        (
            "a market of the league without its volumes",
            ok(&json!({ "markets": [{ "league": DEFAULT, "market_pair": ["a", "b"] }] })),
            "answer not understood",
        ),
        ("too large", too_large, "answer not understood"),
    ];
    for (name, reply, reason) in cases {
        let rig = Rig::new();
        rig.app.start();
        rig.reply(reply);
        let view = rig.settled();
        assert_eq!(
            view.prices.text,
            format!("! No prices: {reason}. The app asks again the next time it starts."),
            "{name}"
        );
        assert!(view.prices.warning, "{name}");
        assert_eq!(rig.app.prices(), None, "{name}");
        assert_eq!(view.league, DEFAULT, "{name}");
        rig.shell.set_now(NOW + 5 * 3600);
        rig.app.tick();
        rig.set(json!({ "theme": "claude" }));
        assert_eq!(rig.shell.asks(), [HOUR], "{name}");
    }

    let rig = Rig::new();
    rig.app.start();
    rig.answer(&two_leagues());
    for league in ["Standard", "Hardcore", DEFAULT] {
        rig.set(json!({ "league": league }));
        assert_eq!(rig.shell.asks(), [HOUR], "{league}");
    }
}

#[test]
fn a_league_change_reads_the_answer_already_held() {
    let rig = Rig::new();
    rig.app.start();
    rig.answer(&two_leagues());
    assert_eq!(divine(&rig), Some(400.0));

    rig.set(json!({ "league": "Standard" }));
    assert_eq!(divine(&rig), Some(900.0));
    let view = rig.app.view();
    assert_eq!(view.league, "Standard");
    assert!(!view.prices.warning, "{}", view.prices.text);
    assert_eq!(rig.shell.views().last(), Some(&view), "the pages were told");
    assert_eq!(rig.saved()["league"], "Standard");

    // Named by the answer without a trade: no value, and it says so.
    rig.set(json!({ "league": "Hardcore" }));
    assert_eq!(rig.app.prices(), None);
    assert!(rig
        .app
        .view()
        .prices
        .text
        .starts_with("! No prices for Hardcore: "));

    rig.set(json!({ "league": DEFAULT }));
    assert_eq!(divine(&rig), Some(400.0));

    // A league the answer named and the app leaves out is not taken, nor is
    // one it never named: the app could not say what the answer holds for it.
    for left_out in ["HC Early Access", "Friends (PL123)", "Elsewhere", ""] {
        let refused = rig.app.update_settings(&json!({ "league": left_out }));
        assert!(refused.is_err(), "{left_out:?}");
        assert_eq!(rig.app.view().league, DEFAULT);
    }
}

#[test]
fn old_prices_say_their_hour_and_age() {
    let rig = Rig::new();
    rig.app.start();
    rig.answer(&two_leagues());
    let sent = rig.shell.views().len();

    // Within the hour nothing changes, so nothing is sent.
    rig.shell.set_now(NOW + 600);
    rig.app.tick();
    assert_eq!(rig.shell.views().len(), sent);

    // 17:20 is one hour and twenty minutes past the hour's end at 16:00.
    for (hours, age) in [
        (1, "2 hours old"),
        (22, "23 hours old"),
        (23, "1 day old"),
        (50, "2 days old"),
    ] {
        rig.shell.set_now(NOW + hours * 3600);
        rig.app.tick();
        let views = rig.shell.views();
        let line = &views.last().unwrap().prices;
        assert_eq!(
            line.text,
            format!("Prices from the hour to {HOUR_END}, {age}.")
        );
        assert!(!line.warning, "old prices are still prices");
    }
    assert_eq!(rig.shell.views().len(), sent + 4);
    assert_eq!(divine(&rig), Some(400.0), "the prices are kept");
    assert_eq!(rig.shell.asks(), [HOUR]);
}

#[test]
fn a_saved_league_without_trades_is_not_replaced() {
    // One the answer does not name, one it names without a trade, and any
    // league in an hour without a single market.
    let empty = feed(vec![]);
    for (saved, body) in [
        ("Forbidden Rites", two_leagues()),
        ("Hardcore", two_leagues()),
        ("Standard", empty),
    ] {
        let rig = Rig::with(NOW, Some(json!({ "schema": 1, "league": saved })));
        rig.app.start();
        let view = rig.answer(&body);
        assert_eq!(view.league, saved);
        assert!(
            view.leagues.contains(&saved.to_string()),
            "{:?}",
            view.leagues
        );
        assert_eq!(
            view.prices.text,
            format!(
                "! No prices for {saved}: GGG's data for the hour to {HOUR_END} holds no trades \
                 for it. The app asks again the next time it starts. If you play in another \
                 league, pick it above."
            )
        );
        assert!(view.prices.warning);
        assert_eq!(rig.app.prices(), None);
        assert_eq!(rig.saved()["league"], saved, "the file still names it");
        assert!(!rig.log().contains(saved), "the log names no league");
    }
}

#[test]
fn a_clock_before_the_first_hour_asks_nothing_and_says_so() {
    // The first hour there is to ask for can be asked two hours after it
    // starts, and not a second earlier.
    let first = eh_app::prices::FIRST_HOUR + 2 * 3600;
    for behind in [0, 1_000_000_000, first - 1] {
        let rig = Rig::with(behind, None);
        rig.app.start();
        let view = rig.app.view();
        assert_eq!(
            view.prices.text,
            "! No prices: this PC's clock is behind the first hour the app asks for. Set the \
             clock, then start the app again."
        );
        assert!(view.prices.warning);
        // Setting the clock does not make this run ask.
        rig.shell.set_now(NOW);
        rig.app.tick();
        assert!(rig.shell.asks().is_empty(), "{behind}");
        assert_eq!(rig.app.view().prices, view.prices);
        assert!(rig.log().contains("clock"), "{}", rig.log());
    }
    // The control: one second later it asks.
    let rig = Rig::with(first, None);
    rig.app.start();
    rig.answer(&two_leagues());
    assert_eq!(rig.shell.asks(), [eh_app::prices::FIRST_HOUR]);
}

#[test]
fn the_log_says_how_many_markets_the_answer_held() {
    let rig = Rig::new();
    rig.app.start();
    rig.answer(&two_leagues());
    let log = rig.log();
    let line = log
        .lines()
        .find(|l| l.contains("prices: status 200"))
        .unwrap_or_else(|| panic!("{log}"));
    assert!(line.contains("6 markets in the answer"), "{line}");
    for word in ["traded", "sold", DEFAULT, "Standard"] {
        assert!(!line.contains(word), "{word} in {line}");
    }

    let rig = Rig::new();
    rig.app.start();
    rig.reply(status(429, b""));
    rig.settled();
    assert!(rig.log().contains("prices: status 429"), "{}", rig.log());
}

#[test]
fn an_answer_after_the_app_stopped_changes_nothing() {
    let rig = Rig::new();
    rig.app.start();
    while rig.shell.asks().is_empty() {
        std::thread::yield_now();
    }
    rig.app.shutdown();
    let (views, log) = (rig.shell.views().len(), rig.log());
    rig.reply(ok(&two_leagues()));
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(rig.shell.views().len(), views);
    assert_eq!(rig.log(), log, "the stop line is the last");
}
