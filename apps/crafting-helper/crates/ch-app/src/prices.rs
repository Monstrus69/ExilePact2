//! Prices from GGG's public Currency Exchange feed: the feed's id of each
//! catalogue item ([`price_ids`], from `data/price-ids.json`), one answer
//! read into a price per catalogue item ([`read_prices`]), and where the
//! open's prices stand in words. The rule itself is the shared crate
//! `ep-prices`, re-exported here under the names it had in this module: the
//! hour the app asks for ([`hour_to_ask`]) and what turns one hour's answer
//! into a price in Exalted Orbs ([`price_table`]). The `prices` test holds
//! it to the cases of `docs/models/crafting-cost-spec.md`.
//!
//! When the app asks: once per open, from [`crate::App::start`], and only
//! with the `show_cost` setting on at that moment; never on a timer, after a
//! failure, on a league change or when the switch is turned on mid-run (the
//! next open asks). The request runs on its own thread, through
//! [`crate::Shell::fetch_exchange_hour`]; `ep-net` sends it. The answer is
//! read for the Settings league of that moment, and the prices keep that
//! league and the hour ([`Prices`]): after a league change they say they
//! are the old league's until the next open.
//!
//! Every reason here names no league, so the log can carry it.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

pub use ep_prices::{
    hour_end_words, hour_to_ask, price_table, ItemPrice, NoPrice, PriceTable, Quotes,
    ASK_AFTER_END, FEED_FLOOR, FEED_HOUR, MAX_PRICE_BODY, NOT_THE_FEED, THIN_BELOW,
};

use crate::view::{PricesState, PricesView};

/// `apps/crafting-helper/data/price-ids.json`, embedded as the class data
/// is: one row per catalogue id with the feed's base item id, read from the
/// item's poe2db page, or the reason it has none.
pub const PRICE_IDS_JSON: &str = include_str!("../../../data/price-ids.json");

/// The three quote currencies, by catalogue id: every price is in Exalted
/// Orbs, and the Chaos and Divine Orb are worth what their own market
/// against the Exalted Orb traded at.
pub const EXALTED_ORB: &str = "exalted-orb";
pub const CHAOS_ORB: &str = "chaos-orb";
pub const DIVINE_ORB: &str = "divine-orb";

// ---------------------------------------------------------------------------
// The feed's id of each catalogue item.

#[derive(Debug, Deserialize)]
struct PriceIdFile {
    schema: u32,
    rows: Vec<PriceIdRow>,
}

/// One row of `price-ids.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct PriceIdRow {
    /// The catalogue id.
    pub id: String,
    /// The feed's base item id; `None` with [`PriceIdRow::why`].
    pub base_item: Option<String>,
    /// The poe2db page it was read from, and when.
    pub source: Option<String>,
    pub read: Option<String>,
    /// Whether it was a market key in the recorded hour; `None` when no
    /// hour was given.
    pub seen: Option<bool>,
    /// Why an item has no id.
    #[serde(default)]
    pub why: Option<String>,
}

/// Every row of `price-ids.json`, or why the file did not load.
pub fn price_ids() -> Result<&'static [PriceIdRow], &'static str> {
    static ROWS: OnceLock<Result<Vec<PriceIdRow>, String>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let file: PriceIdFile = serde_json::from_str(PRICE_IDS_JSON)
            .map_err(|e| format!("the helper's table of price ids did not load ({e})"))?;
        if file.schema != 1 {
            return Err("the helper's table of price ids has another schema".to_string());
        }
        Ok(file.rows)
    })
    .as_ref()
    .map(Vec::as_slice)
    .map_err(String::as_str)
}

/// The feed's id of a catalogue item, when it has one.
pub fn feed_id(catalogue_id: &str) -> Option<&'static str> {
    price_ids()
        .ok()?
        .iter()
        .find(|r| r.id == catalogue_id)
        .and_then(|r| r.base_item.as_deref())
}

// ---------------------------------------------------------------------------
// The app's prices.

/// One hour's prices for one league, by catalogue id: what the app keeps
/// from an answer (never the answer itself).
#[derive(Debug, Clone, PartialEq)]
pub struct Prices {
    /// The Settings league when the request was sent.
    pub league: String,
    /// The hour's id (the unix time it starts at).
    pub hour: u64,
    /// Every catalogue item with a feed id, by catalogue id; one without an
    /// id is absent (no price).
    pub items: BTreeMap<String, ItemPrice>,
    /// The league's markets in the hour, and how many traded.
    pub markets: usize,
    pub traded_markets: usize,
}

impl Prices {
    /// The league had a market with volume in the hour.
    pub fn traded(&self) -> bool {
        self.traded_markets > 0
    }

    /// How many catalogue items have a price.
    pub fn priced(&self) -> usize {
        self.items.values().filter(|p| p.price.is_some()).count()
    }
}

/// Reads one answer of the feed into the prices of every catalogue item
/// with a feed id, for `league` and `hour`, or says why it gives none,
/// naming no league: a status other than 200, a body over
/// [`MAX_PRICE_BODY`] or one that is not the feed's shape.
pub fn read_prices(status: u16, body: &[u8], league: &str, hour: u64) -> Result<Prices, String> {
    let answer = ep_prices::read_answer(status, body)?;
    let rows = price_ids().map_err(str::to_string)?;
    let quote = |id: &str| -> Result<&'static str, String> {
        feed_id(id).ok_or_else(|| format!("the helper has no price id for {id}"))
    };
    let quotes = Quotes {
        exalted: quote(EXALTED_ORB)?,
        chaos: quote(CHAOS_ORB)?,
        divine: quote(DIVINE_ORB)?,
    };
    let asked: Vec<(&str, &str)> = rows
        .iter()
        .filter_map(|r| r.base_item.as_deref().map(|b| (r.id.as_str(), b)))
        .collect();
    let feed_ids: Vec<&str> = asked.iter().map(|(_, b)| *b).collect();
    let table = price_table(&answer, league, &quotes, &feed_ids)?;
    let items = asked
        .iter()
        .filter_map(|(id, b)| table.items.get(*b).map(|p| (id.to_string(), p.clone())))
        .collect();
    Ok(Prices {
        league: league.to_string(),
        hour,
        items,
        markets: table.markets,
        traded_markets: table.traded_markets,
    })
}

/// Where this open's prices stand, in the app's state.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PriceState {
    /// *Show average cost* was off at start: nothing is asked this open.
    NotAsked,
    /// The request is out, for this league and hour.
    Asking { league: String, hour: u64 },
    /// The answer was read (a league with no trades in the hour included).
    Read(Prices),
    /// No prices, and why (naming no league); the hour when one was asked.
    Failed { reason: String, hour: Option<u64> },
}

/// The reason no request is sent when the clock reads a time before
/// [`FEED_FLOOR`].
pub const CLOCK_REASON: &str =
    "this computer's clock reads a time before the first hour the helper asks for";

/// The tail of every "No prices" line.
const ASKED_AGAIN: &str = "They are asked for again the next time the helper opens.";

impl PriceState {
    /// The prices read at this open, a league with no trades in the hour
    /// included; `None` while asking, after a failure or with nothing
    /// asked.
    pub(crate) fn read(&self) -> Option<&Prices> {
        match self {
            PriceState::Read(p) => Some(p),
            _ => None,
        }
    }

    /// The main view's part, with the switch `on` now and the Settings
    /// `league` now: `None` with the switch off or nothing asked this open.
    pub(crate) fn view(&self, on: bool, league: &str) -> Option<PricesView> {
        if !on {
            return None;
        }
        let changed = |asked: &str| {
            (asked != league)
                .then(|| format!(" (prices from {asked}; the next open asks for {league})"))
                .unwrap_or_default()
        };
        Some(match self {
            PriceState::NotAsked => return None,
            PriceState::Asking { league: asked, hour } => PricesView {
                state: PricesState::Asking,
                line: format!(
                    "Prices: asking GGG's exchange data for the hour to {}.",
                    hour_end_words(*hour)
                ),
                league: Some(asked.clone()),
                hour: Some(*hour),
                league_changed: asked != league,
                priced: 0,
            },
            PriceState::Read(p) if p.traded() => PricesView {
                state: PricesState::Ready,
                line: format!(
                    "Prices: {}, the hour to {}{}.",
                    p.league,
                    hour_end_words(p.hour),
                    changed(&p.league)
                ),
                league: Some(p.league.clone()),
                hour: Some(p.hour),
                league_changed: p.league != league,
                priced: u32::try_from(p.priced()).unwrap_or(u32::MAX),
            },
            PriceState::Read(p) => PricesView {
                state: PricesState::NoTrades,
                line: format!(
                    "No prices: there were no trades in {} in the hour to {}{}. {ASKED_AGAIN}",
                    p.league,
                    hour_end_words(p.hour),
                    changed(&p.league)
                ),
                league: Some(p.league.clone()),
                hour: Some(p.hour),
                league_changed: p.league != league,
                priced: 0,
            },
            PriceState::Failed { reason, hour } => PricesView {
                state: PricesState::None,
                line: format!("No prices: {reason}. {ASKED_AGAIN}"),
                league: None,
                hour: *hour,
                league_changed: false,
                priced: 0,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_of_an_hour_is_written_in_utc() {
        // 1797526800 is 2026-12-17 17:00 UTC.
        assert_eq!(hour_end_words(1_797_526_800), "18:00 UTC, 2026-12-17");
        assert_eq!(hour_end_words(1_797_526_800 + 6 * 3600), "00:00 UTC, 2026-12-18");
        assert_eq!(hour_end_words(0), "01:00 UTC, 1970-01-01");
        // A leap day.
        assert_eq!(hour_end_words(1_709_164_800), "01:00 UTC, 2024-02-29");
    }

    #[test]
    fn the_price_ids_load() {
        let rows = price_ids().unwrap();
        assert!(!rows.is_empty());
        for id in [EXALTED_ORB, CHAOS_ORB, DIVINE_ORB] {
            assert!(feed_id(id).is_some(), "{id}");
        }
        assert_eq!(feed_id("not-an-item"), None);
    }
}
