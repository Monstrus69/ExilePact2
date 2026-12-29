//! What `settings.json` holds and what the main window may change: the switch
//! *Label the combinations* (`enabled`, on unless saved as `false`), the switch
//! *Get prices* (`prices`, off unless saved as `true`: it is the permission to
//! ask GGG, so only that word gives it), the switch *Automatically check for
//! updates* (`check_updates`, the same for GitHub), the league
//! ([`crate::league`]) and the theme (Exile unless saved as `claude`).
//!
//! A change comes as a patch of any of the five keys and nothing else, read
//! whole before anything changes ([`read_patch`]). Whether the league is one
//! that is offered is the app's to say, since only it knows the answer.

use serde_json::{json, Value};

use crate::league::{load_league, DEFAULT_LEAGUE};
use crate::store::SETTINGS_SCHEMA;
use crate::view::Theme;

/// The keys of a patch and of the file.
pub const ENABLED_KEY: &str = "enabled";
pub const PRICES_KEY: &str = "prices";
pub const CHECK_UPDATES_KEY: &str = "check_updates";
pub const LEAGUE_KEY: &str = "league";
pub const THEME_KEY: &str = "theme";
const KEYS: [&str; 5] = [
    ENABLED_KEY,
    PRICES_KEY,
    CHECK_UPDATES_KEY,
    LEAGUE_KEY,
    THEME_KEY,
];

/// The saved settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// *Label the combinations*. Off, the app does not look at the screen.
    pub enabled: bool,
    /// *Get prices*. Off, the app asks GGG nothing and uses no price.
    pub prices: bool,
    /// *Automatically check for updates*. Off, the app asks GitHub nothing by
    /// itself.
    pub check_updates: bool,
    pub league: String,
    pub theme: Theme,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            enabled: true,
            prices: false,
            check_updates: false,
            league: DEFAULT_LEAGUE.to_string(),
            theme: Theme::Exile,
        }
    }
}

impl Settings {
    /// The settings a file holds; each value that does not fit is its default.
    pub fn load(file: &Value) -> Settings {
        let switch = |key: &str| file.get(key).and_then(Value::as_bool);
        Settings {
            enabled: switch(ENABLED_KEY) != Some(false),
            prices: switch(PRICES_KEY) == Some(true),
            check_updates: switch(CHECK_UPDATES_KEY) == Some(true),
            league: load_league(file.get(LEAGUE_KEY)),
            theme: file
                .get(THEME_KEY)
                .and_then(Value::as_str)
                .and_then(Theme::from_name)
                .unwrap_or_default(),
        }
    }

    /// The file for these settings.
    pub fn to_file(&self) -> Value {
        json!({
            "schema": SETTINGS_SCHEMA,
            ENABLED_KEY: self.enabled,
            PRICES_KEY: self.prices,
            CHECK_UPDATES_KEY: self.check_updates,
            LEAGUE_KEY: self.league,
            THEME_KEY: self.theme.name(),
        })
    }
}

/// A checked patch: what it changes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Patch {
    pub enabled: Option<bool>,
    pub prices: Option<bool>,
    pub check_updates: Option<bool>,
    /// As sent; the app checks that it is offered.
    pub league: Option<String>,
    pub theme: Option<Theme>,
}

/// Reads a patch. Anything but an object of the five keys with values of the
/// right shape is refused whole, with the reason.
pub fn read_patch(patch: &Value) -> Result<Patch, String> {
    let patch = patch.as_object().ok_or("the change is not an object")?;
    if let Some(key) = patch.keys().find(|k| !KEYS.contains(&k.as_str())) {
        return Err(format!("{key:?} is not a setting"));
    }
    if patch.is_empty() {
        return Err("the change names no setting".to_string());
    }
    let switch = |key: &str| match patch.get(key) {
        None => Ok(None),
        Some(Value::Bool(on)) => Ok(Some(*on)),
        Some(_) => Err(format!("{key} is not true or false")),
    };
    let enabled = switch(ENABLED_KEY)?;
    let prices = switch(PRICES_KEY)?;
    let check_updates = switch(CHECK_UPDATES_KEY)?;
    let league = match patch.get(LEAGUE_KEY) {
        None => None,
        Some(Value::String(name)) => Some(name.clone()),
        Some(_) => return Err(format!("{LEAGUE_KEY} is not text")),
    };
    let theme = match patch.get(THEME_KEY) {
        None => None,
        Some(v) => Some(
            v.as_str()
                .and_then(Theme::from_name)
                .ok_or_else(|| format!("{THEME_KEY} must be exile or claude"))?,
        ),
    };
    Ok(Patch {
        enabled,
        prices,
        check_updates,
        league,
        theme,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_reads_back_and_a_bad_value_is_its_default() {
        let set = Settings {
            enabled: false,
            prices: true,
            check_updates: true,
            league: "Standard".to_string(),
            theme: Theme::Claude,
        };
        assert_eq!(Settings::load(&set.to_file()), set);
        assert_eq!(Settings::load(&json!({})), Settings::default());
        let bad = json!({
            "enabled": "no", "prices": "true", "check_updates": 1, "league": 4, "theme": "steel",
            "more": 1,
        });
        assert_eq!(Settings::load(&bad), Settings::default());
        assert!(Settings::default().enabled, "on by default");
        assert!(!Settings::default().prices, "off by default");
        assert!(!Settings::default().check_updates, "off by default");
    }

    #[test]
    fn a_patch_is_read_whole_or_refused() {
        let one = read_patch(&json!({"theme": "claude"})).unwrap();
        assert_eq!(
            (one.enabled, one.prices, one.check_updates, one.league),
            (None, None, None, None)
        );
        assert_eq!(one.theme, Some(Theme::Claude));
        let all = read_patch(&json!({
            "enabled": false, "prices": true, "check_updates": true, "league": "A",
            "theme": "exile",
        }))
        .unwrap();
        assert_eq!(
            (all.enabled, all.prices, all.check_updates),
            (Some(false), Some(true), Some(true))
        );
        for bad in [
            json!({}),
            json!([]),
            json!({"enabled": 1}),
            json!({"prices": "true"}),
            json!({"prices": null}),
            json!({"check_updates": "on"}),
            json!({"league": null}),
            json!({"theme": "Exile"}),
            json!({"enabled": true, "hotkey": "Ctrl+D"}),
        ] {
            assert!(read_patch(&bad).is_err(), "{bad}");
        }
    }
}
