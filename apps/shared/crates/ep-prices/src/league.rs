//! The league names one answer of the feed holds, and the ones left out.
//!
//! A league name is 1 to [`MAX_TRADE_LEAGUE_CHARS`] characters with no
//! control character ([`league_name_problem`]). Of an answer's names,
//! [`feed_leagues`] skips a private league (a name that ends in `(PL` and
//! digits `)`), the two `Early Access` names ([`LEFT_OUT_LEAGUES`]; what
//! they are is not established), and a name that is not a league name as it
//! stands (untrimmed, empty, too long or with a control character).
//! Duplicates collapse; the answer's order is kept. The answer is refused
//! whole for JSON that is not the exchange data's
//! (`{"markets": [{"league", ...}, ...]}`), more than [`MAX_TRADE_LEAGUES`]
//! leagues kept, or none kept once the others are skipped.
//!
//! The feed names a league only when it had a market in the hour asked for
//! (in the hour captured on 2026-12-17, Hardcore had none), so a league
//! missing from one answer has not thereby ended.

use serde_json::Value;

use crate::{read_answer, NOT_THE_FEED};

/// Names the exchange data held on 2026-12-17 that the trade site's own
/// list of that day did not: left out, since what they are is not
/// established.
pub const LEFT_OUT_LEAGUES: [&str; 2] = ["Early Access", "HC Early Access"];
/// The longest league name, in characters.
pub const MAX_TRADE_LEAGUE_CHARS: usize = 64;
/// The most leagues kept from one answer.
pub const MAX_TRADE_LEAGUES: usize = 50;

/// Why `name`, as it stands, is not a league name.
pub fn league_name_problem(name: &str) -> Option<String> {
    let chars = name.chars().count();
    if chars == 0 {
        return Some("the league name is empty".to_string());
    }
    if chars > MAX_TRADE_LEAGUE_CHARS {
        return Some(format!(
            "the league name is longer than {MAX_TRADE_LEAGUE_CHARS} characters"
        ));
    }
    if name.chars().any(char::is_control) {
        return Some("the league name holds a control character".to_string());
    }
    None
}

/// One answer's names: the leagues kept, in the answer's order, and how
/// many names were skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refreshed {
    pub leagues: Vec<String>,
    pub skipped: usize,
}

/// A private league's name: it ends in ` (PL` and digits `)`.
pub fn is_private_league(name: &str) -> bool {
    name.strip_suffix(')')
        .and_then(|n| n.rsplit_once("(PL"))
        .is_some_and(|(_, digits)| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

/// The leagues one answer of the feed names (its markets' `league`), in the
/// answer's order, each once, none left out; or [`NOT_THE_FEED`].
pub fn answer_leagues(answer: &Value) -> Result<Vec<&str>, String> {
    let markets = answer
        .get("markets")
        .and_then(Value::as_array)
        .ok_or_else(|| NOT_THE_FEED.to_string())?;
    let mut names: Vec<&str> = Vec::new();
    for m in markets {
        let name = m
            .get("league")
            .and_then(Value::as_str)
            .ok_or_else(|| NOT_THE_FEED.to_string())?;
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Ok(names)
}

/// The leagues kept of a parsed answer (see the module doc), or why it is
/// refused, naming no league.
pub fn feed_leagues(answer: &Value) -> Result<Refreshed, String> {
    let names = answer_leagues(answer)?;
    let mut leagues: Vec<String> = Vec::new();
    for name in &names {
        let kept = !is_private_league(name)
            && !LEFT_OUT_LEAGUES.contains(name)
            && name.trim() == *name
            && league_name_problem(name).is_none();
        if kept {
            leagues.push(name.to_string());
        }
    }
    if leagues.len() > MAX_TRADE_LEAGUES {
        return Err(format!(
            "the answer names more than {MAX_TRADE_LEAGUES} leagues"
        ));
    }
    if leagues.is_empty() {
        return Err("the answer names no public league".to_string());
    }
    Ok(Refreshed {
        skipped: names.len() - leagues.len(),
        leagues,
    })
}

/// [`feed_leagues`] of an answer as it came back ([`read_answer`]).
pub fn read_feed_leagues(status: u16, body: &[u8]) -> Result<Refreshed, String> {
    feed_leagues(&read_answer(status, body)?)
}
