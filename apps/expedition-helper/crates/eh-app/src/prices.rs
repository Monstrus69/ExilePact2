//! The prices: when GGG is asked for them, and what its answer says for every
//! league the app offers.
//!
//! **The request.** None without the switch *Get prices*, which is off until
//! the player turns it on. With it on, one is sent when the app starts and one
//! when the switch goes on, unless what the app has already says all there is
//! to know ([`Prices::ask_anew`]). Nothing else asks: not a failure, not a
//! league change, not a list, not an hour that has passed
//! (`docs/expedition-helper/ui-design.md` § "The prices switch"). At most one
//! is out at any time, on a thread of its own. The hour is
//! `ep_prices::hour_to_ask`'s, the one before the last that ended
//! (`docs/adr/0008-expedition-helper-prices.md`); a clock that reads a time
//! before the first hour there is asks nothing.
//!
//! **The switch over the answer.** What stands here is what the app holds, not
//! what it may use: with the switch off no price is used anywhere, and that is
//! seen to where the app reads it (`State::prices_now` in `app.rs`).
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

/// Where the prices stand, whether the switch is on or not.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Prices {
    /// Nothing was sent: the app has not started, the switch was never on, or
    /// it went off before the request did.
    NotAsked,
    /// The request for this hour is out, or about to be.
    Asking {
        hour: u64,
    },
    Held(Held),
    /// The request for this hour gave no price, for any league.
    Failed {
        hour: u64,
        why: NoPrices,
    },
    /// Nothing was sent, by the clock as it was then.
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
    /// Where they stand once they are asked for at `now`.
    fn asked_at(now: u64) -> Prices {
        match ep_prices::hour_to_ask(now) {
            Some(hour) => Prices::Asking { hour },
            None => Prices::ClockBehind,
        }
    }

    /// Whether to ask at `now`, when the app starts with the switch on or the
    /// switch goes on: the hour to send a request for, which counts as out from
    /// here on, or why none is sent.
    ///
    /// None is while one is out, nor for an hour that GGG has answered: the
    /// prices would be the same, and an answer that asked to wait or did not
    /// read is no reason to press. Only a request that got no answer is sent
    /// again in its own hour. A clock that was set back asks for no earlier
    /// hour.
    pub(crate) fn ask_anew(&mut self, now: u64) -> Result<u64, &'static str> {
        let next = ep_prices::hour_to_ask(now);
        let later_than = |had: u64| next.is_some_and(|hour| hour > had);
        match self {
            Prices::Asking { .. } => return Err("a request is out already"),
            Prices::Held(held) if !later_than(held.hour) => {
                return Err("the answer held is the latest there is")
            }
            Prices::Failed { hour, why } if *why != NoPrices::NoAnswer && !later_than(*hour) => {
                return Err(why.short())
            }
            _ => {}
        }
        *self = Prices::asked_at(now);
        next.ok_or("the clock is behind the first hour there is to ask for")
    }

    /// The prices of `league`, or why there are none. `Ok(None)`: not in yet.
    pub(crate) fn of(&self, league: &str) -> Result<Option<&PriceTable>, NoPrices> {
        match self {
            Prices::NotAsked | Prices::Asking { .. } => Ok(None),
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

    /// The prices line for `league`, at `now`, with the switch on.
    pub(crate) fn line(&self, league: &str, now: u64) -> Line {
        let hour = match self {
            // The app is about to start.
            Prices::NotAsked => return Prices::asked_at(now).line(league, now),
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
