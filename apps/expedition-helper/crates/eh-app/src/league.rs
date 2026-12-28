//! The league the prices are read for (`league` in the settings).
//!
//! What a league name is, and which leagues of an answer are left out (a
//! private league, the two `Early Access` names), is the shared crate
//! `ep-prices`' rule. The app offers the leagues of the answer and always the
//! saved one ([`offered`]), and never changes the saved one by itself: a
//! league missing from one hour has not thereby ended.

use serde_json::Value;

/// The league until the player picks another: Crafting Helper's default.
pub const DEFAULT_LEAGUE: &str = "Conquerors of Wraeclast";

/// The league a saved file holds: [`DEFAULT_LEAGUE`] unless it is a league
/// name once trimmed.
pub fn load_league(saved: Option<&Value>) -> String {
    saved
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| ep_prices::league_name_problem(name).is_none())
        .unwrap_or(DEFAULT_LEAGUE)
        .to_string()
}

/// What the main window offers: the answer's leagues in its order, then the
/// saved one when they lack it.
pub fn offered(answered: &[String], saved: &str) -> Vec<String> {
    let mut list = answered.to_vec();
    if !list.iter().any(|l| l == saved) {
        list.push(saved.to_string());
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_saved_league_is_kept_or_the_default() {
        assert_eq!(load_league(None), DEFAULT_LEAGUE);
        assert_eq!(load_league(Some(&json!(" Standard "))), "Standard");
        for bad in [json!(""), json!("a\nb"), json!("x".repeat(65)), json!(3)] {
            assert_eq!(load_league(Some(&bad)), DEFAULT_LEAGUE, "{bad}");
        }
    }

    #[test]
    fn the_saved_league_is_always_offered() {
        let answered = ["A", "B"].map(String::from);
        assert_eq!(offered(&answered, "B"), ["A", "B"]);
        assert_eq!(offered(&answered, "C"), ["A", "B", "C"]);
        assert_eq!(offered(&[], "C"), ["C"]);
    }
}
