//! What `settings.json` holds and what the main window may change: the switch
//! *Label the combinations* (`enabled`, on unless saved as `false`), the
//! league ([`crate::league`]) and the theme (Exile unless saved as `claude`).
//!
//! A change comes as a patch of any of the three keys and nothing else, read
//! whole before anything changes ([`read_patch`]). Whether the league is one
//! that is offered is the app's to say, since only it knows the answer.

use serde_json::{json, Value};

use crate::league::{load_league, DEFAULT_LEAGUE};
use crate::store::SETTINGS_SCHEMA;
use crate::view::Theme;

/// The keys of a patch and of the file.
pub const ENABLED_KEY: &str = "enabled";
pub const LEAGUE_KEY: &str = "league";
pub const THEME_KEY: &str = "theme";
const KEYS: [&str; 3] = [ENABLED_KEY, LEAGUE_KEY, THEME_KEY];

/// The saved settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// *Label the combinations*. Off, the app does not look at the screen.
    pub enabled: bool,
    pub league: String,
    pub theme: Theme,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            enabled: true,
            league: DEFAULT_LEAGUE.to_string(),
            theme: Theme::Exile,
        }
    }
}

impl Settings {
    /// The settings a file holds; each value that does not fit is its default.
    pub fn load(file: &Value) -> Settings {
        Settings {
            enabled: file.get(ENABLED_KEY).and_then(Value::as_bool) != Some(false),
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
            LEAGUE_KEY: self.league,
            THEME_KEY: self.theme.name(),
        })
    }
}

/// A checked patch: what it changes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Patch {
    pub enabled: Option<bool>,
    /// As sent; the app checks that it is offered.
    pub league: Option<String>,
    pub theme: Option<Theme>,
}

/// Reads a patch. Anything but an object of the three keys with values of the
/// right shape is refused whole, with the reason.
pub fn read_patch(patch: &Value) -> Result<Patch, String> {
    let patch = patch.as_object().ok_or("the change is not an object")?;
    if let Some(key) = patch.keys().find(|k| !KEYS.contains(&k.as_str())) {
        return Err(format!("{key:?} is not a setting"));
    }
    if patch.is_empty() {
        return Err("the change names no setting".to_string());
    }
    let enabled = match patch.get(ENABLED_KEY) {
        None => None,
        Some(Value::Bool(on)) => Some(*on),
        Some(_) => return Err(format!("{ENABLED_KEY} is not true or false")),
    };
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
            league: "Standard".to_string(),
            theme: Theme::Claude,
        };
        assert_eq!(Settings::load(&set.to_file()), set);
        assert_eq!(Settings::load(&json!({})), Settings::default());
        let bad = json!({"enabled": "no", "league": 4, "theme": "steel", "more": 1});
        assert_eq!(Settings::load(&bad), Settings::default());
        assert!(Settings::default().enabled, "on by default");
    }

    #[test]
    fn a_patch_is_read_whole_or_refused() {
        let one = read_patch(&json!({"theme": "claude"})).unwrap();
        assert_eq!(
            (one.enabled, one.league, one.theme),
            (None, None, Some(Theme::Claude))
        );
        let all = json!({"enabled": false, "league": "A", "theme": "exile"});
        assert!(read_patch(&all).is_ok());
        for bad in [
            json!({}),
            json!([]),
            json!({"enabled": 1}),
            json!({"league": null}),
            json!({"theme": "Exile"}),
            json!({"enabled": true, "hotkey": "Ctrl+D"}),
        ] {
            assert!(read_patch(&bad).is_err(), "{bad}");
        }
    }
}
