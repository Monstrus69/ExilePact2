//! The rewards a Runeshape combination may name, from `data/rewards.json`
//! (written by `tools/expedition_helper/rewards.py`, described in
//! `docs/expedition-helper/rewards-data.md`): each distinct reward's name,
//! worded as the game's rows word it and without the quantity, its kind, and
//! the id GGG's exchange data knows it by, when it has one.

use std::sync::OnceLock;

use ep_prices::Quotes;
use serde::Deserialize;

use crate::row::Name;

/// The table as shipped, built into the app.
const SHIPPED: &str = include_str!("../../../data/rewards.json");
/// The table's format this crate reads.
const SCHEMA: u64 = 1;

/// What a reward is (`rewards-data.md` § "What a row says").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A named item. The only kind that can have an id.
    Item,
    /// A skill or support gem given as itself.
    Gem,
    /// A kind of unique item, such as `Unique Ring`: no one item.
    Unique,
    /// `Random Currency`: no one item.
    Random,
    /// A quest item.
    Quest,
}

/// One reward.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Reward {
    /// Its name as a row words it, without the quantity.
    pub name: String,
    pub kind: Kind,
    /// The id the exchange data knows it by; `None` when the table has none.
    #[serde(rename = "base_item")]
    pub id: Option<String>,
}

/// The whole table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rewards {
    rows: Vec<Reward>,
    /// Each row's name as a text is compared with it ([`crate::row`]).
    names: Vec<Name>,
}

#[derive(Deserialize)]
struct File {
    schema: u64,
    rows: Vec<Reward>,
}

impl Rewards {
    /// The table built into the app.
    ///
    /// # Panics
    /// When it does not parse, which the tests of this crate rule out for the
    /// file they were built with.
    pub fn shipped() -> &'static Rewards {
        static TABLE: OnceLock<Rewards> = OnceLock::new();
        TABLE.get_or_init(|| Rewards::parse(SHIPPED).expect("data/rewards.json"))
    }

    /// A table from its file's text, or why it is refused.
    pub fn parse(text: &str) -> Result<Rewards, String> {
        let file: File = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if file.schema != SCHEMA {
            return Err(format!("schema {} is not {SCHEMA}", file.schema));
        }
        let table = Rewards {
            names: file.rows.iter().map(|r| Name::of(&r.name)).collect(),
            rows: file.rows,
        };
        for name in ["Exalted Orb", "Chaos Orb", "Divine Orb"] {
            if table.id_of(name).is_none() {
                return Err(format!("{name} has no id, and prices are counted in it"));
            }
        }
        Ok(table)
    }

    /// Every reward, in the file's order.
    pub fn rows(&self) -> &[Reward] {
        &self.rows
    }

    pub(crate) fn names(&self) -> &[Name] {
        &self.names
    }

    /// The reward of exactly this name.
    pub fn named(&self, name: &str) -> Option<&Reward> {
        self.rows.iter().find(|r| r.name == name)
    }

    fn id_of(&self, name: &str) -> Option<&str> {
        self.named(name)?.id.as_deref()
    }

    /// The id of every reward that has one: what a price table is asked for.
    pub fn ids(&self) -> Vec<&str> {
        self.rows.iter().filter_map(|r| r.id.as_deref()).collect()
    }

    /// The three orbs prices are counted through.
    pub fn quotes(&self) -> Quotes<'_> {
        // `parse` refuses a table without the three.
        Quotes {
            exalted: self.id_of("Exalted Orb").unwrap_or_default(),
            chaos: self.id_of("Chaos Orb").unwrap_or_default(),
            divine: self.id_of("Divine Orb").unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_table_reads_whole() {
        let table = Rewards::parse(SHIPPED).expect("the shipped table");
        assert!(table.rows().len() > 200, "{}", table.rows().len());
        // Only a named item has an id, and each id is one reward's.
        let mut ids = table.ids();
        assert!(ids.len() > 150, "{}", ids.len());
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), table.ids().len(), "an id twice");
        for r in table.rows() {
            assert!(r.id.is_none() || r.kind == Kind::Item, "{}", r.name);
        }
        let quotes = table.quotes();
        assert_eq!(
            [quotes.exalted, quotes.chaos, quotes.divine],
            ["Exalted Orb", "Chaos Orb", "Divine Orb"].map(|n| table.id_of(n).unwrap())
        );
        assert_eq!(table.named("Random Currency").unwrap().kind, Kind::Random);
        assert!(
            table.named("random currency").is_none(),
            "names match as written"
        );
    }

    #[test]
    fn a_table_the_app_cannot_price_with_is_refused() {
        let orb =
            |name: &str| format!(r#"{{"name":"{name}","kind":"item","base_item":"id/{name}"}}"#);
        let file = |schema: u64, rows: &[String]| {
            format!(r#"{{"schema":{schema},"rows":[{}]}}"#, rows.join(","))
        };
        let three = ["Exalted Orb", "Chaos Orb", "Divine Orb"].map(orb);
        assert!(Rewards::parse(&file(1, &three)).is_ok(), "the control");
        assert!(Rewards::parse(&file(2, &three)).is_err(), "another schema");
        assert!(
            Rewards::parse(&file(1, &three[..2])).is_err(),
            "no Divine Orb"
        );
        assert!(Rewards::parse("[]").is_err());
    }
}
