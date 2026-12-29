//! The price request: when one is sent and when none is, what is made of its
//! answer, and what the main window says of it.

mod common;

use std::sync::Arc;

use common::{feed, lock, market, ok, prices_on, Reply, Rig, HOUR, HOUR_END, NOW};
use eh_app::{Answer, AskError};
use serde_json::{json, Value};

const DEFAULT: &str = "Conquerors of Wraeclast";
const OFF: &str = "Prices are off. Turn on \"Get prices\" for values and other leagues.";
/// From [`NOW`] to the first second at which a later hour is asked for.
const LATER: u64 = 2400;

/// A file from before there was a switch for the prices, as the first players
/// have it.
fn without_the_key() -> Option<Value> {
    Some(json!({ "schema": 1, "enabled": true, "league": DEFAULT, "theme": "exile" }))
}

fn switch(rig: &Rig, on: bool) {
    rig.set(json!({ "prices": on }));
}

fn asking(hour_end: &str) -> String {
    format!("Asking GGG's exchange data for the hour to {hour_end}.")
}

fn line(rig: &Rig) -> String {
    rig.app.view().prices.text
}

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
fn with_prices_off_nothing_is_asked() {
    let off = Some(json!({ "enabled": false, "prices": false }));
    for file in [None, without_the_key(), off] {
        let rig = Rig::with(NOW, file);
        rig.app.start();
        rig.app.start();
        let view = rig.app.view();
        assert!(!view.prices_on);
        assert_eq!(
            (view.prices.text.as_str(), view.prices.warning),
            (OFF, false)
        );
        assert_eq!(view.leagues, [DEFAULT], "the saved one alone");

        for patch in [
            json!({ "enabled": false }),
            json!({ "enabled": true }),
            json!({ "theme": "claude" }),
            json!({ "league": DEFAULT }),
            json!({ "prices": false }),
        ] {
            rig.set(patch);
        }
        for hour in 1..5 {
            rig.shell.set_now(NOW + hour * 3600);
            rig.app.tick();
        }
        assert_eq!(rig.app.prices(), None);
        assert!(rig.asked().is_empty());
        assert!(!rig.log().contains("prices: "), "none was even decided on");
        // The control: the same count sees what the switch sends.
        switch(&rig, true);
        assert_eq!(rig.asked(), [HOUR + 4 * 3600]);
    }
}

#[test]
fn prices_on_at_start_are_asked_for_once() {
    // The other switch says whether to look at the screen, not whether to ask.
    for enabled in [true, false] {
        let rig = Rig::with(NOW, Some(json!({ "enabled": enabled, "prices": true })));
        assert_eq!(line(&rig), asking(HOUR_END), "what it is about to do");
        assert!(rig.asked().is_empty(), "nothing before the start");
        rig.app.start();
        rig.app.start();
        let view = rig.app.view();
        assert!(view.prices_on);
        assert_eq!(view.prices.text, asking(HOUR_END));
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
        // Set to the value it has, the switch did not move.
        switch(&rig, true);
        assert_eq!(rig.asked(), [HOUR]);
    }
}

#[test]
fn switching_prices_on_asks_once() {
    for enabled in [true, false] {
        let rig = Rig::with(NOW, Some(json!({ "enabled": enabled })));
        rig.app.start();
        assert!(rig.asked().is_empty());
        switch(&rig, true);
        let view = rig.app.view();
        assert!(view.prices_on);
        assert_eq!(view.prices.text, asking(HOUR_END));
        assert_eq!(rig.shell.views().last(), Some(&view), "the pages were told");
        assert_eq!(rig.saved()["prices"], true);
        switch(&rig, true);
        rig.answer(&two_leagues());
        assert_eq!(divine(&rig), Some(400.0));
        switch(&rig, true);
        for hour in 1..5 {
            rig.shell.set_now(NOW + hour * 3600);
            rig.app.tick();
        }
        assert_eq!(rig.asked(), [HOUR]);
    }

    // The page may send its first change before the app has started.
    let rig = Rig::with(NOW, None);
    switch(&rig, true);
    assert_eq!(rig.asked(), [HOUR]);
    rig.app.start();
    rig.answer(&two_leagues());
    assert_eq!(rig.asked(), [HOUR], "the start sends no second one");
    let rig = Rig::with(NOW, None);
    switch(&rig, true);
    rig.reply(status(500, b""));
    rig.no_request_is_out();
    rig.app.start();
    assert_eq!(rig.asked(), [HOUR], "nor when that one has failed");
    let rig = Rig::new();
    switch(&rig, false);
    rig.app.start();
    assert!(rig.asked().is_empty());
}

#[test]
fn off_and_on_in_the_same_hour_shows_the_answer_held() {
    let rig = Rig::new();
    rig.app.start();
    rig.answer(&two_leagues());
    rig.set(json!({ "league": "Standard" }));
    rig.shell.set_now(NOW + LATER - 1);
    let before = rig.app.view();

    switch(&rig, false);
    let view = rig.app.view();
    assert_eq!(
        (view.prices.text.as_str(), view.prices.warning),
        (OFF, false)
    );
    assert_eq!(rig.app.prices(), None, "held, and not used");
    assert_eq!(view.leagues, ["Standard"], "the saved one alone");
    assert_eq!(rig.shell.views().last(), Some(&view), "the pages were told");
    let refused = rig.app.update_settings(&json!({ "league": DEFAULT }));
    assert!(refused.is_err(), "a league that is not offered");
    assert_eq!(rig.saved()["prices"], false);

    switch(&rig, true);
    assert_eq!(rig.app.view(), before);
    assert_eq!(divine(&rig), Some(900.0));
    assert_eq!(rig.asked(), [HOUR]);
}

#[test]
fn on_again_in_a_later_hour_asks_again() {
    for (passed, hour, hour_end) in [
        (LATER, HOUR + 3600, "17:00 UTC, 2026-12-28"),
        (5 * 3600, HOUR + 5 * 3600, "21:00 UTC, 2026-12-28"),
    ] {
        let rig = Rig::new();
        rig.app.start();
        rig.answer(&two_leagues());
        rig.shell.set_now(NOW + passed);
        rig.app.tick();
        assert_eq!(rig.asked(), [HOUR], "the hour alone sends nothing");
        switch(&rig, false);
        assert_eq!(rig.asked(), [HOUR]);
        switch(&rig, true);
        assert_eq!(rig.asked(), [HOUR, hour]);
        assert_eq!(line(&rig), asking(hour_end));
        assert_eq!(rig.app.prices(), None, "the older hour's are gone");
        let view = rig.answer(&two_leagues());
        assert!(view.prices.text.contains(hour_end), "{}", view.prices.text);
        assert_eq!(divine(&rig), Some(400.0));
        // From now on that is the answer held.
        switch(&rig, false);
        switch(&rig, true);
        assert_eq!(rig.asked(), [HOUR, hour]);
    }

    // A clock that was set back has no later hour to ask for.
    let rig = Rig::new();
    rig.app.start();
    rig.answer(&two_leagues());
    for back in [NOW - 3 * 3600, 0] {
        rig.shell.set_now(back);
        switch(&rig, false);
        switch(&rig, true);
        assert_eq!(divine(&rig), Some(400.0));
    }
    assert_eq!(rig.asked(), [HOUR]);
}

#[test]
fn off_while_the_request_is_out_shows_no_price_and_keeps_the_answer() {
    let rig = Rig::new();
    rig.app.start();
    assert_eq!(rig.asked(), [HOUR], "it is out");
    switch(&rig, false);
    assert_eq!(line(&rig), OFF);
    let sent = rig.shell.views().len();
    rig.reply(ok(&two_leagues()));
    rig.no_request_is_out();
    assert!(rig.log().contains("prices: status 200"), "{}", rig.log());
    assert_eq!(rig.shell.views().len(), sent, "nothing to tell the pages");
    assert_eq!(line(&rig), OFF);
    assert_eq!(rig.app.prices(), None);
    assert_eq!(rig.app.view().leagues, [DEFAULT]);

    switch(&rig, true);
    assert_eq!(divine(&rig), Some(400.0), "at once");
    assert_eq!(rig.asked(), [HOUR]);
}

#[test]
fn on_again_while_the_request_is_out_sends_no_second_one() {
    let rig = Rig::new();
    rig.app.start();
    assert_eq!(rig.asked(), [HOUR], "it is out");
    // Even in a later hour, for which the switch would ask otherwise.
    for passed in [0, LATER] {
        rig.shell.set_now(NOW + passed);
        switch(&rig, false);
        switch(&rig, true);
        assert_eq!(line(&rig), asking(HOUR_END), "the hour asked for");
        assert_eq!(rig.asked(), [HOUR]);
    }
    let view = rig.answer(&two_leagues());
    assert_eq!(
        view.prices.text,
        format!("Prices from the hour to {HOUR_END}, 2 hours old.")
    );
    assert_eq!(divine(&rig), Some(400.0));
    assert_eq!(rig.asked(), [HOUR]);
}

#[test]
fn switched_off_before_the_request_went_out_sends_nothing() {
    let rig = Rig::with(NOW, None);
    rig.app.start();
    let just_before = |happens: Box<dyn FnOnce() + Send>| {
        *lock(&rig.shell.before_the_request) = Some(happens);
        switch(&rig, true);
        rig.asked()
    };
    // Its thread runs, and the switch goes off right before it would send.
    let app = Arc::clone(&rig.app);
    let off = move || app.update_settings(&json!({ "prices": false })).unwrap();
    assert!(just_before(Box::new(off)).is_empty());
    rig.no_request_is_out();
    assert!(lock(&rig.shell.before_the_request).is_none(), "it happened");
    assert!(rig.shell.asks().is_empty());
    assert_eq!(line(&rig), OFF);

    // It gave up its place, so the switch asks anew; and off and on again in
    // that moment are still one request.
    let app = Arc::clone(&rig.app);
    let off_and_on = move || {
        for on in [false, true] {
            app.update_settings(&json!({ "prices": on })).unwrap();
        }
    };
    assert_eq!(just_before(Box::new(off_and_on)), [HOUR]);
    rig.answer(&two_leagues());
    rig.no_request_is_out();
    assert_eq!(divine(&rig), Some(400.0));
    assert_eq!(rig.asked(), [HOUR]);

    // Nor does an app that stops in that moment send anything.
    let rig = Rig::new();
    let app = Arc::clone(&rig.app);
    *lock(&rig.shell.before_the_request) = Some(Box::new(move || app.shutdown()));
    rig.app.start();
    rig.no_request_is_out();
    assert!(rig.app.stopped());
    assert!(rig.shell.asks().is_empty());
}

#[test]
fn many_switches_at_once_send_one_request() {
    let at_once = |rig: &Rig| {
        std::thread::scope(|s| {
            for k in 0..4 {
                let app = &rig.app;
                s.spawn(move || {
                    for n in 0..25 {
                        let patch = json!({ "prices": (n + k) % 2 == 0 });
                        app.update_settings(&patch).unwrap();
                        // One of them comes with the start.
                        app.start();
                    }
                });
            }
        });
        switch(rig, true);
    };
    for file in [None, prices_on()] {
        let rig = Rig::with(NOW, file);
        at_once(&rig);
        assert_eq!(rig.asked(), [HOUR], "while it is out");
        rig.answer(&two_leagues());
        at_once(&rig);
        assert_eq!(rig.asked(), [HOUR], "while its answer is held");
        assert_eq!(divine(&rig), Some(400.0));
        assert_eq!(rig.shell.views().last(), Some(&rig.app.view()));
        assert_eq!(rig.saved()["prices"], true);
    }
}

#[test]
fn only_a_request_without_an_answer_is_sent_again_in_its_hour() {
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
        let at_once = reason == "no answer from GGG";
        let rig = Rig::new();
        rig.app.start();
        rig.reply(reply);
        let view = rig.settled();
        let when = if at_once { "" } else { " in an hour" };
        let said = format!(
            "! No prices: {reason}. The app asks again at its next start, or when you turn \
             prices off and on{when}."
        );
        assert_eq!(view.prices.text, said, "{name}");
        assert!(view.prices.warning, "{name}");
        assert_eq!(rig.app.prices(), None, "{name}");
        assert_eq!(view.league, DEFAULT, "{name}");
        rig.shell.set_now(NOW + 5 * 3600);
        rig.app.tick();
        rig.set(json!({ "theme": "claude" }));
        assert_eq!(rig.asked(), [HOUR], "{name}: nothing but the switch asks");

        // Off and on in the hour it was sent in, up to its last second.
        rig.shell.set_now(NOW + LATER - 1);
        switch(&rig, false);
        assert_eq!(line(&rig), OFF, "{name}");
        switch(&rig, true);
        if at_once {
            assert_eq!(rig.asked(), [HOUR, HOUR], "{name}");
        } else {
            assert_eq!(rig.asked(), [HOUR], "{name}");
            assert_eq!(line(&rig), said, "{name}: the reason stays");
            // And in the next one.
            rig.shell.set_now(NOW + LATER);
            switch(&rig, false);
            switch(&rig, true);
            assert_eq!(rig.asked(), [HOUR, HOUR + 3600], "{name}");
        }
        rig.answer(&two_leagues());
        assert_eq!(divine(&rig), Some(400.0), "{name}");
    }
}

#[test]
fn a_league_change_sends_nothing() {
    let rig = Rig::new();
    rig.app.start();
    rig.answer(&two_leagues());
    // Not in the hour of the answer, nor in a later one.
    for passed in [0, 5 * 3600] {
        rig.shell.set_now(NOW + passed);
        for league in ["Standard", "Hardcore", DEFAULT] {
            rig.set(json!({ "league": league }));
            assert_eq!(rig.asked(), [HOUR], "{league}");
        }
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
        let file = json!({ "schema": 1, "league": saved, "prices": true });
        let rig = Rig::with(NOW, Some(file));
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
                 for it. If you play in another league, pick it above. The app asks again at its \
                 next start, or when you turn prices off and on in an hour."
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
        let rig = Rig::with(behind, prices_on());
        rig.app.start();
        let view = rig.app.view();
        assert_eq!(
            view.prices.text,
            "! No prices: this PC's clock is behind the first hour the app asks for. Set the \
             clock, then turn prices off and on."
        );
        assert!(view.prices.warning);
        assert!(rig.log().contains("clock"), "{}", rig.log());
        // The switch reads the clock again, which is still behind.
        switch(&rig, false);
        assert_eq!(line(&rig), OFF);
        switch(&rig, true);
        assert_eq!(rig.app.view().prices, view.prices);
        // Setting the clock alone does not make the app ask.
        rig.shell.set_now(NOW);
        rig.app.tick();
        assert!(rig.asked().is_empty(), "{behind}");
        assert_eq!(rig.app.view().prices, view.prices);
        switch(&rig, false);
        switch(&rig, true);
        assert_eq!(rig.asked(), [HOUR], "{behind}");
    }
    // The control: one second later it asks.
    let rig = Rig::with(first, prices_on());
    rig.app.start();
    rig.answer(&two_leagues());
    assert_eq!(rig.asked(), [eh_app::prices::FIRST_HOUR]);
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
fn the_log_names_the_switch_at_the_start_and_at_each_change() {
    let count = |rig: &Rig, words: &str| rig.log().matches(words).count();
    for on in [false, true] {
        let rig = Rig::with(NOW, Some(json!({ "prices": on })));
        rig.app.start();
        let named = if on { ", prices on," } else { ", prices off," };
        assert!(rig.log().lines().next().unwrap().contains(named));
        assert_eq!(count(&rig, "prices: switched"), 0);
        switch(&rig, on);
        rig.set(json!({ "theme": "claude" }));
        assert_eq!(count(&rig, "prices: switched"), 0, "it did not move");
        switch(&rig, !on);
        switch(&rig, on);
        assert_eq!(count(&rig, "prices: switched on"), 1);
        assert_eq!(count(&rig, "prices: switched off"), 1);
    }
    // And why a switch that went on sent nothing.
    let rig = Rig::new();
    rig.app.start();
    rig.answer(&two_leagues());
    switch(&rig, false);
    switch(&rig, true);
    let log = rig.log();
    assert_eq!(log.matches("prices: asking").count(), 1, "{log}");
    assert!(log.contains("prices: nothing was asked, "), "{log}");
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
