//! The price rule the apps share, kept once: which hour of GGG's public
//! Currency Exchange feed to ask for ([`hour_to_ask`]), whether what came
//! back is the feed's answer ([`read_answer`]), what an item is worth in
//! Exalted Orbs by it ([`price_table`], our rule, written out in
//! `docs/models/crafting-cost-spec.md` § "From the answer to a price" and
//! held to that spec's cases by the `prices` test), and which leagues it
//! names ([`league`]).
//!
//! Nothing here talks to the network, and nothing here is `unsafe`: `ep-net`
//! sends the request, from each app's glue, and the app decides when. An
//! item is known by the feed's own base item id alone; which items an app
//! prices, the ids it knows them by, its settings and its words stay in the
//! app. One answer holds every league, so an app can read it for another
//! league without asking again.
//!
//! Every reason here names no league, so a log can carry it.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use serde_json::Value;

pub mod league;

pub use league::{
    answer_leagues, feed_leagues, is_private_league, league_name_problem, read_feed_leagues,
    Refreshed, LEFT_OUT_LEAGUES, MAX_TRADE_LEAGUES, MAX_TRADE_LEAGUE_CHARS,
};

/// An hour of the feed, in seconds: an hour's id is the unix time it
/// starts at, a multiple of this.
pub const FEED_HOUR: u64 = 3600;

/// How long after an hour ends the app waits before asking for it.
///
/// The rule is `docs/crafting-helper/price-feed-research.md` § "The hour
/// the app asks for": the app asks for the hour before the last ended one,
/// the latest hour that ended at least this long ago (one hour), so the
/// hour asked for is one to two hours past its end. The probe did not
/// decide between that and the last ended hour, so the app keeps the rule
/// fixed for that case: the same margin `price_feed.py` keeps
/// (`SETTLE_SECONDS`) and `ep-net` holds where the request is built
/// (`EXCHANGE_SETTLE`). Our margin, not a time GGG states.
pub const ASK_AFTER_END: u64 = FEED_HOUR;

/// The earliest hour the app asks for: 2026-12-13 18:00 UTC, the earliest
/// hour this project measured the feed to answer (our floor, not GGG's). A
/// clock that gives an earlier hour asks nothing.
pub const FEED_FLOOR: u64 = 1_797_184_800;

/// An item with fewer than this many traded in the hour is thinly traded
/// (the planner's default; the mark changes no number).
pub const THIN_BELOW: u64 = 10;

/// The largest answer read, decompressed: `ep-net`'s cap on the feed,
/// checked again here.
pub const MAX_PRICE_BODY: usize = 16 * 1024 * 1024;

/// The hour the app asks for at `now` (UTC, unix seconds): the hour before
/// the last ended one, the latest hour that ended at least
/// [`ASK_AFTER_END`] (an hour) ago, never the running one, or `None` before
/// [`FEED_FLOOR`] (`docs/crafting-helper/price-feed-research.md` § "The
/// hour the app asks for").
pub fn hour_to_ask(now: u64) -> Option<u64> {
    let ended_by = now.checked_sub(ASK_AFTER_END)?;
    let end = ended_by - ended_by % FEED_HOUR;
    let hour = end.checked_sub(FEED_HOUR)?;
    (hour >= FEED_FLOOR).then_some(hour)
}

/// `hh:00 UTC, yyyy-mm-dd` of the end of the hour starting at `hour`: the
/// words "the hour to" go before it.
pub fn hour_end_words(hour: u64) -> String {
    let end = hour.saturating_add(FEED_HOUR);
    let days = end / 86_400;
    let hh = (end % 86_400) / 3600;
    let (y, m, d) = civil_from_days(days);
    format!("{hh:02}:00 UTC, {y:04}-{m:02}-{d:02}")
}

/// The calendar date `days` after 1970-01-01 (proleptic Gregorian).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    // Howard Hinnant's days-to-civil, for days on or after the epoch.
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + u64::from(m <= 2);
    (y, m, d)
}

// ---------------------------------------------------------------------------
// The answer.

/// What every malformed answer is called. Names no league.
pub const NOT_THE_FEED: &str = "the answer is not GGG's exchange data";

/// The reason of an answer that is not a usable one, by its status: a 429
/// is a reason like any other, never a retry.
pub fn status_reason(status: u16) -> String {
    match status {
        429 => "GGG's exchange data asked for fewer requests (it answered 429)".to_string(),
        404 => "GGG's exchange data has no answer for that hour yet (it answered 404)".to_string(),
        s => format!("GGG's exchange data answered {s}"),
    }
}

/// One answer of the feed, parsed, or why it is refused: a status other
/// than 200, a body over [`MAX_PRICE_BODY`] or one that is not JSON. What is
/// in it is checked where it is read ([`price_table`], [`answer_leagues`]).
pub fn read_answer(status: u16, body: &[u8]) -> Result<Value, String> {
    if status != 200 {
        return Err(status_reason(status));
    }
    if body.len() > MAX_PRICE_BODY {
        return Err(format!(
            "the answer is larger than {} MiB",
            MAX_PRICE_BODY / (1024 * 1024)
        ));
    }
    serde_json::from_slice(body).map_err(|_| NOT_THE_FEED.to_string())
}

// ---------------------------------------------------------------------------
// From one answer to a price (our rule).

/// The feed ids of the three quote currencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quotes<'a> {
    pub exalted: &'a str,
    pub chaos: &'a str,
    pub divine: &'a str,
}

/// Why an item has no price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoPrice {
    /// The league traded nothing in the hour: nothing has a price.
    LeagueNotTraded,
    /// No market of the league pairs it with a quote.
    NoMarket,
    /// Its markets with the quotes are listed, none with volume.
    NoVolume,
    /// It traded only against a quote that has no rate.
    NoRate,
}

impl NoPrice {
    /// The spec's name for it (the case files' `reason`).
    pub fn name(self) -> &'static str {
        match self {
            NoPrice::LeagueNotTraded => "league-not-traded",
            NoPrice::NoMarket => "no-market",
            NoPrice::NoVolume => "no-volume",
            NoPrice::NoRate => "no-rate",
        }
    }
}

/// One item's price in Exalted Orbs, or why it has none.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemPrice {
    /// Never zero: no volume is no price.
    pub price: Option<f64>,
    /// The units of the item its price is built from (for the Chaos and
    /// Divine Orb, their units in their market with the Exalted Orb);
    /// `None` for the Exalted Orb itself.
    pub traded: Option<u64>,
    /// Fewer than [`THIN_BELOW`] traded.
    pub thin: bool,
    pub reason: Option<NoPrice>,
}

impl ItemPrice {
    fn none(reason: NoPrice) -> ItemPrice {
        ItemPrice {
            price: None,
            traded: Some(0),
            thin: false,
            reason: Some(reason),
        }
    }

    fn priced(price: f64, traded: u64) -> ItemPrice {
        ItemPrice {
            price: Some(price),
            traded: Some(traded),
            thin: traded < THIN_BELOW,
            reason: None,
        }
    }
}

/// What [`price_table`] read from one answer for one league.
#[derive(Debug, Clone, PartialEq)]
pub struct PriceTable {
    /// The league's markets, and how many of them traded (both sides with
    /// volume).
    pub markets: usize,
    pub traded_markets: usize,
    /// The Chaos and Divine Orb's rates in Exalted Orbs; `None` without one.
    pub chaos_rate: Option<f64>,
    pub divine_rate: Option<f64>,
    /// Per item asked about, by the id it was asked by.
    pub items: BTreeMap<String, ItemPrice>,
}

/// One market of the league: its pair and the units of each side traded.
struct Volume<'a> {
    a: &'a str,
    b: &'a str,
    va: u64,
    vb: u64,
}

fn volume(market: &Value) -> Result<Volume<'_>, String> {
    let bad = || NOT_THE_FEED.to_string();
    let pair = market
        .get("market_pair")
        .and_then(Value::as_array)
        .ok_or_else(bad)?;
    let volumes = market
        .get("volume_traded")
        .and_then(Value::as_object)
        .ok_or_else(bad)?;
    let [a, b] = pair.as_slice() else {
        return Err(bad());
    };
    let (Some(a), Some(b)) = (a.as_str(), b.as_str()) else {
        return Err(bad());
    };
    if a == b {
        return Err(bad());
    }
    let units = |id: &str| -> Result<u64, String> {
        match volumes.get(id) {
            None => Ok(0),
            Some(n) => n.as_u64().ok_or_else(bad),
        }
    };
    Ok(Volume {
        a,
        b,
        va: units(a)?,
        vb: units(b)?,
    })
}

/// The prices of `items` (feed ids) in Exalted Orbs from one answer of the
/// feed, reading the markets of `league` alone, compared character for
/// character (spec § "From the answer to a price"). A body that is not an
/// object with a list of `markets`, or a market of the league that is not a
/// pair with volumes, is refused whole with [`NOT_THE_FEED`].
pub fn price_table(
    answer: &Value,
    league: &str,
    quotes: &Quotes<'_>,
    items: &[&str],
) -> Result<PriceTable, String> {
    let markets = answer
        .get("markets")
        .and_then(Value::as_array)
        .ok_or_else(|| NOT_THE_FEED.to_string())?;
    let mine: Vec<Volume<'_>> = markets
        .iter()
        .filter(|m| m.get("league").and_then(Value::as_str) == Some(league))
        .map(volume)
        .collect::<Result<_, _>>()?;
    let traded: Vec<&Volume<'_>> = mine.iter().filter(|m| m.va > 0 && m.vb > 0).collect();

    // The units of `item` and of `other` over the rows that pair them.
    let against = |item: &str, other: &str, rows: &[&Volume<'_>]| -> (u64, u64) {
        rows.iter().fold((0, 0), |(mine, theirs), m| {
            if (m.a, m.b) == (item, other) {
                (mine + m.va, theirs + m.vb)
            } else if (m.b, m.a) == (item, other) {
                (mine + m.vb, theirs + m.va)
            } else {
                (mine, theirs)
            }
        })
    };
    let listed = |item: &str, other: &str| {
        mine.iter()
            .any(|m| (m.a == item && m.b == other) || (m.b == item && m.a == other))
    };

    // Each quote's rate in Exalted Orbs, and its units in its market with
    // the Exalted Orb.
    let rate_of = |quote: &str| -> (Option<f64>, u64) {
        let (units, exalted) = against(quote, quotes.exalted, &traded);
        ((units > 0).then(|| exalted as f64 / units as f64), units)
    };
    let (chaos_rate, chaos_units) = rate_of(quotes.chaos);
    let (divine_rate, divine_units) = rate_of(quotes.divine);
    let rates = [
        (quotes.exalted, Some(1.0)),
        (quotes.chaos, chaos_rate),
        (quotes.divine, divine_rate),
    ];

    let mut out = BTreeMap::new();
    for &item in items {
        let price = if traded.is_empty() {
            ItemPrice::none(NoPrice::LeagueNotTraded)
        } else if item == quotes.exalted {
            ItemPrice {
                price: Some(1.0),
                traded: None,
                thin: false,
                reason: None,
            }
        } else if item == quotes.chaos || item == quotes.divine {
            let (rate, units) = if item == quotes.chaos {
                (chaos_rate, chaos_units)
            } else {
                (divine_rate, divine_units)
            };
            match rate {
                Some(rate) => ItemPrice::priced(rate, units),
                None if listed(item, quotes.exalted) => ItemPrice::none(NoPrice::NoVolume),
                None => ItemPrice::none(NoPrice::NoMarket),
            }
        } else {
            let (mut value, mut units) = (0.0_f64, 0_u64);
            let (mut seen, mut had_volume) = (false, false);
            for (quote, rate) in rates {
                seen = seen || listed(item, quote);
                let (n, paid) = against(item, quote, &traded);
                had_volume = had_volume || n > 0;
                if let Some(rate) = rate {
                    value += paid as f64 * rate;
                    units += n;
                }
            }
            if units > 0 {
                ItemPrice::priced(value / units as f64, units)
            } else if had_volume {
                ItemPrice::none(NoPrice::NoRate)
            } else if seen {
                ItemPrice::none(NoPrice::NoVolume)
            } else {
                ItemPrice::none(NoPrice::NoMarket)
            }
        };
        out.insert(item.to_string(), price);
    }
    Ok(PriceTable {
        markets: mine.len(),
        traded_markets: traded.len(),
        chaos_rate,
        divine_rate,
        items: out,
    })
}
