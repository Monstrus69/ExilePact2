//! The prices: one request a run, sent when the app starts, and what its
//! answer says for every league the app offers.
//!
//! **The request.** The hour is `ep_prices::hour_to_ask`'s, the one before the
//! last that ended, fixed when the app starts. One request is sent on a thread
//! of its own, whether the switch is on or not: it says whether to look at the
//! screen. Nothing asks again in the same run, not a failure, not a 429, not a
//! league change, not an hour that has passed; the next start does
//! (`docs/adr/0008-expedition-helper-prices.md`). A clock that reads a time
//! before the first hour there is asks nothing.
//!
//! **The answer** covers every league, so a price table is made for each
//! league offered and for the saved one, and the answer is dropped. A league
//! change then only reads another table.
//!
//! **What is said of it** is what the answer holds, never what was traded or
//! sold: whether one answer lists everything of its hour is not established
//! (`docs/expedition-helper/rewards-data.md`). The log names how many markets
//! it held, so that a cut could be seen later, and no league.

use std::collections::BTreeMap;

use eh_core::Rewards;
use ep_prices::{hour_end_words, price_table, PriceTable, FEED_HOUR};
use serde_json::Value;

use crate::glue::{Answer, AskError};
use crate::view::{Line, NoPrices, PricesState};

/// The first hour the app asks for: a clock that gives an earlier one asks
/// nothing.
pub const FIRST_HOUR: u64 = ep_prices::FEED_FLOOR;

/// Where the prices stand.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Prices {
    /// The request for this hour is out, or about to be.
    Asking {
        hour: u64,
    },
    Held(Held),
    /// No price in this run, for any league.
    Failed {
        hour: u64,
        why: NoPrices,
    },
    /// Nothing was sent.
    ClockBehind,
}

/// What one answer says.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Held {
    hour: u64,
    /// The leagues it names that the app offers, in its order.
    leagues: Vec<String>,
    /// Per league of `leagues`, and for the one that was saved when it came;
    /// `None` when that league's part of it is not the feed's shape.
    tables: BTreeMap<String, Option<PriceTable>>,
}

impl Prices {
    /// Which hour this run asks for, by the clock at its start.
    pub(crate) fn at_start(now: u64) -> Prices {
        match ep_prices::hour_to_ask(now) {
            Some(hour) => Prices::Asking { hour },
            None => Prices::ClockBehind,
        }
    }

    /// The prices of `league`, or why there are none. `Ok(None)`: not in yet.
    pub(crate) fn of(&self, league: &str) -> Result<Option<&PriceTable>, NoPrices> {
        match self {
            Prices::Asking { .. } => Ok(None),
            Prices::ClockBehind => Err(NoPrices::ClockBehind),
            Prices::Failed { why, .. } => Err(*why),
            Prices::Held(held) => match held.tables.get(league) {
                Some(Some(table)) if table.traded_markets > 0 => Ok(Some(table)),
                Some(Some(_)) => Err(NoPrices::NoneForLeague),
                Some(None) | None => Err(NoPrices::NotUnderstood),
            },
        }
    }

    /// The leagues the answer offers; none without one.
    pub(crate) fn leagues(&self) -> &[String] {
        match self {
            Prices::Held(held) => &held.leagues,
            _ => &[],
        }
    }

    /// The prices line for `league`, at `now`.
    pub(crate) fn line(&self, league: &str, now: u64) -> Line {
        let hour = match self {
            Prices::Asking { hour } | Prices::Failed { hour, .. } => *hour,
            Prices::Held(held) => held.hour,
            Prices::ClockBehind => 0,
        };
        let hour_end = &hour_end_words(hour);
        match self.of(league) {
            Ok(None) => PricesState::Asking { hour_end },
            Ok(Some(_)) => PricesState::In {
                hour_end,
                age: now.checked_sub(hour + FEED_HOUR),
            },
            Err(why) => PricesState::None {
                why,
                hour_end,
                league,
            },
        }
        .line()
    }
}

/// What the answer to the request for `hour` says, with the log's line about
/// it. `saved` is the league chosen now, which gets a table whether the answer
/// names it or not.
pub(crate) fn read_reply(
    hour: u64,
    reply: Result<Answer, AskError>,
    saved: &str,
    rewards: &Rewards,
) -> (Prices, String) {
    let failed = |why, log: String| (Prices::Failed { hour, why }, log);
    let answer = match reply {
        Ok(answer) => answer,
        Err(AskError::TooLarge) => {
            let log = "the answer is larger than any of the feed's";
            return failed(NoPrices::NotUnderstood, log.to_string());
        }
        Err(AskError::NoAnswer(error)) => {
            return failed(NoPrices::NoAnswer, format!("no answer: {error}"));
        }
    };
    let status = answer.status;
    match read_answer(hour, &answer, saved, rewards) {
        Ok((held, log)) => (Prices::Held(held), format!("status {status}, {log}")),
        Err(error) => {
            let why = match status {
                200 => NoPrices::NotUnderstood,
                429 => NoPrices::AskedToWait,
                _ => NoPrices::NoAnswer,
            };
            failed(why, format!("status {status}: {error}"))
        }
    }
}

/// Every table of a usable answer, or why it is not one, naming no league.
fn read_answer(
    hour: u64,
    answer: &Answer,
    saved: &str,
    rewards: &Rewards,
) -> Result<(Held, String), String> {
    let body = ep_prices::read_answer(answer.status, &answer.body)?;
    let named = ep_prices::answer_leagues(&body)?.len();
    // An hour without a public league is the feed's answer all the same: it
    // holds nothing for the league chosen, and that is what is said of it.
    let (leagues, note) = match ep_prices::feed_leagues(&body) {
        Ok(found) => (found.leagues, String::new()),
        Err(why) => (Vec::new(), format!(" ({why})")),
    };
    let (ids, quotes) = (rewards.ids(), rewards.quotes());
    let mut tables: BTreeMap<String, Option<PriceTable>> = BTreeMap::new();
    for league in leagues.iter().map(String::as_str).chain([saved]) {
        if !tables.contains_key(league) {
            let table = price_table(&body, league, &quotes, &ids).ok();
            tables.insert(league.to_string(), table);
        }
    }
    let markets = body
        .get("markets")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let ours = match tables.get(saved) {
        Some(Some(t)) => format!("{} of them in the league chosen", t.markets),
        _ => "the league chosen has one that does not read".to_string(),
    };
    let log = format!(
        "{markets} markets in the answer, {ours}; {} of {named} leagues offered{note}",
        leagues.len(),
    );
    Ok((
        Held {
            hour,
            leagues,
            tables,
        },
        log,
    ))
}
