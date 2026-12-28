//! The shared price rule on its own: the hour asked for, an answer taken or
//! refused, the reasons, and the price of an item by the feed's own id, held
//! to the same case file as Crafting Helper and the cost model
//! (`docs/models/crafting-cost-spec.md` § "From the answer to a price").
//! No test reaches the network.

use std::path::Path;

use ep_prices::{
    hour_end_words, hour_to_ask, price_table, read_answer, status_reason, NoPrice, Quotes,
    ASK_AFTER_END, FEED_FLOOR, FEED_HOUR, MAX_PRICE_BODY, NOT_THE_FEED, THIN_BELOW,
};
use serde_json::{json, Value};

/// 2026-12-17 17:00 UTC, a whole hour.
const HOUR: u64 = 1_797_526_800;

const EXALTED: &str = "Metadata/Items/Currency/CurrencyAddModToRare";
const CHAOS: &str = "Metadata/Items/Currency/CurrencyRerollRare";
const DIVINE: &str = "Metadata/Items/Currency/CurrencyModValues";
const QUOTES: Quotes<'static> = Quotes {
    exalted: EXALTED,
    chaos: CHAOS,
    divine: DIVINE,
};
/// An item of these tests only.
const ITEM: &str = "Metadata/Items/Currency/TestItem";

/// One market of `league`: `va` of `a` traded for `vb` of `b`.
fn market(league: &str, a: &str, b: &str, va: u64, vb: u64) -> Value {
    json!({ "league": league, "market_pair": [a, b], "volume_traded": { a: va, b: vb } })
}

#[test]
fn the_hour_asked_for_has_been_over_for_an_hour() {
    assert_eq!((FEED_HOUR, ASK_AFTER_END), (3600, 3600));
    // The margin's two sides: HOUR is asked for once it has been over for
    // an hour, two hours after it began.
    assert_eq!(hour_to_ask(HOUR + 2 * 3600 - 1), Some(HOUR - 3600));
    assert_eq!(hour_to_ask(HOUR + 2 * 3600), Some(HOUR));
    // Always a whole hour, over for an hour, and the latest such.
    for step in 0..4000 {
        let now = HOUR + step * 7;
        let hour = hour_to_ask(now).unwrap();
        assert_eq!(hour % FEED_HOUR, 0, "{now}");
        assert!(hour + FEED_HOUR + ASK_AFTER_END <= now, "{now}: {hour}");
        assert!(hour + 2 * FEED_HOUR + ASK_AFTER_END > now, "{now}: {hour}");
    }
    // Before the first hour measured nothing is asked for.
    assert_eq!(hour_to_ask(FEED_FLOOR + 2 * 3600), Some(FEED_FLOOR));
    for now in [FEED_FLOOR + 2 * 3600 - 1, 3600, 3599, 0] {
        assert_eq!(hour_to_ask(now), None, "{now}");
    }
}

#[test]
fn an_hour_is_named_by_its_end_in_utc() {
    assert_eq!(hour_end_words(HOUR), "18:00 UTC, 2026-12-17");
    assert_eq!(hour_end_words(HOUR + 6 * 3600), "00:00 UTC, 2026-12-18");
    // The year's end and a leap day.
    assert_eq!(hour_end_words(1_798_758_000), "00:00 UTC, 2027-01-01");
    assert_eq!(hour_end_words(1_709_164_800), "01:00 UTC, 2024-02-29");
}

#[test]
fn an_answer_is_read_or_refused_whole_with_its_reason() {
    let body = json!({ "markets": [market("Standard", ITEM, EXALTED, 1, 1)] });
    let bytes = serde_json::to_vec(&body).unwrap();
    assert_eq!(read_answer(200, &bytes), Ok(body));
    // Another status: its own reason, whatever the body holds.
    for (status, words) in [
        (
            429,
            "GGG's exchange data asked for fewer requests (it answered 429)",
        ),
        (
            404,
            "GGG's exchange data has no answer for that hour yet (it answered 404)",
        ),
        (302, "GGG's exchange data answered 302"),
        (500, "GGG's exchange data answered 500"),
    ] {
        assert_eq!(status_reason(status), words);
        assert_eq!(read_answer(status, &bytes), Err(words.to_string()));
    }
    // The size limit's two sides: the same answer, padded with spaces.
    let mut padded = bytes.clone();
    padded.resize(MAX_PRICE_BODY, b' ');
    assert!(read_answer(200, &padded).is_ok());
    padded.push(b' ');
    assert_eq!(
        read_answer(200, &padded),
        Err("the answer is larger than 16 MiB".to_string())
    );
    // Not JSON.
    for bad in ["", "<html>", "{\"markets\": ["] {
        assert_eq!(
            read_answer(200, bad.as_bytes()),
            Err(NOT_THE_FEED.to_string()),
            "{bad}"
        );
    }
}

#[test]
fn a_malformed_market_refuses_the_league_and_no_other() {
    let good = market("Standard", ITEM, EXALTED, 1, 1);
    for bad in [
        json!({ "league": "Standard" }),
        json!({ "league": "Standard", "market_pair": [ITEM], "volume_traded": {} }),
        json!({ "league": "Standard", "market_pair": [ITEM, ITEM], "volume_traded": {} }),
        json!({ "league": "Standard", "market_pair": [ITEM, 3], "volume_traded": {} }),
        json!({ "league": "Standard", "market_pair": [ITEM, EXALTED] }),
        json!({
            "league": "Standard", "market_pair": [ITEM, EXALTED], "volume_traded": { ITEM: -1 }
        }),
    ] {
        let answer = json!({ "markets": [good, bad] });
        assert_eq!(
            price_table(&answer, "Standard", &QUOTES, &[ITEM]),
            Err(NOT_THE_FEED.to_string()),
            "{bad}"
        );
        // Another league's markets are not read, so they refuse nothing.
        assert!(price_table(&answer, "Hardcore", &QUOTES, &[ITEM]).is_ok());
    }
    for answer in [json!([]), json!({}), json!({ "markets": {} })] {
        assert_eq!(
            price_table(&answer, "Standard", &QUOTES, &[ITEM]),
            Err(NOT_THE_FEED.to_string()),
            "{answer}"
        );
    }
}

#[test]
fn one_answer_prices_each_league_by_itself() {
    // What an app that keeps the answer does on a league change.
    let answer = json!({ "markets": [
        market("Standard", ITEM, EXALTED, 10, 50),
        market("Hardcore", EXALTED, ITEM, 14, 2),
        market("Standard (PL12)", ITEM, EXALTED, 10, 990),
    ] });
    let price = |league: &str| {
        price_table(&answer, league, &QUOTES, &[ITEM])
            .unwrap()
            .items
            .remove(ITEM)
            .unwrap()
    };
    assert_eq!(price("Standard").price, Some(5.0));
    // Exactly the limit is not thinly traded; under it is.
    assert_eq!(price("Standard").traded, Some(THIN_BELOW));
    assert!(!price("Standard").thin);
    assert_eq!(price("Hardcore").price, Some(7.0));
    assert!(price("Hardcore").thin);
    // A league the answer does not name traded nothing.
    let none = price("Early Access");
    assert_eq!(none.price, None);
    assert_eq!(none.reason, Some(NoPrice::LeagueNotTraded));
}

#[test]
fn prices_match_the_model_cases() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../crafting-helper/crates/ch-engine/tests/items/cost/price-cases.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let data: Value = serde_json::from_str(&text).unwrap();
    let id = |v: &Value| v.as_str().unwrap().to_string();
    let (exalted, chaos, divine) = (
        id(&data["quotes"]["exalted"]),
        id(&data["quotes"]["chaos"]),
        id(&data["quotes"]["divine"]),
    );
    let quotes = Quotes {
        exalted: &exalted,
        chaos: &chaos,
        divine: &divine,
    };
    let same = |got: Option<f64>, want: &Value| match (got, want.as_f64()) {
        (Some(g), Some(w)) => (g - w).abs() <= 1e-9,
        (None, None) => want.is_null(),
        _ => false,
    };
    let cases = data["cases"].as_array().unwrap();
    assert!(cases.len() >= 11, "{} cases", cases.len());
    let mut reasons = Vec::new();
    for case in cases {
        let name = &case["id"];
        let items: Vec<String> = case["items"].as_array().unwrap().iter().map(id).collect();
        let items: Vec<&str> = items.iter().map(String::as_str).collect();
        let answer = json!({ "markets": case["markets"] });
        let table = price_table(&answer, case["league"].as_str().unwrap(), &quotes, &items)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let want = &case["expect"];
        assert_eq!(json!(table.markets), want["markets"], "{name}");
        assert_eq!(
            json!(table.traded_markets),
            want["traded_markets"],
            "{name}"
        );
        assert!(same(table.chaos_rate, &want["rates"]["chaos"]), "{name}");
        assert!(same(table.divine_rate, &want["rates"]["divine"]), "{name}");
        let expected = want["items"].as_object().unwrap();
        assert_eq!(table.items.len(), expected.len(), "{name}");
        for (item, want) in expected {
            let got = &table.items[item];
            assert!(same(got.price, &want["price"]), "{name} {item}: {got:?}");
            assert_eq!(json!(got.traded), want["traded"], "{name} {item}");
            assert_eq!(json!(got.thin), want["thin"], "{name} {item}");
            assert_eq!(
                json!(got.reason.map(NoPrice::name)),
                want["reason"],
                "{name} {item}"
            );
            // A price or a reason, never both or neither, and never zero.
            assert_eq!(got.price.is_none(), got.reason.is_some(), "{name} {item}");
            assert!(got.price.is_none_or(|p| p > 0.0), "{name} {item}");
            reasons.extend(got.reason);
        }
    }
    // The cases reach every reason, so none above went unchecked.
    for reason in [
        NoPrice::LeagueNotTraded,
        NoPrice::NoMarket,
        NoPrice::NoVolume,
        NoPrice::NoRate,
    ] {
        assert!(reasons.contains(&reason), "{reason:?}");
    }
}
