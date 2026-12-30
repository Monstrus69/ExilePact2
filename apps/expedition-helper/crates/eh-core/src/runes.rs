//! Which rune each row of an open list passes on, and the app's own verdict on
//! passing it on: from the marks on the row's tiles, `data/combinations.json`
//! and `data/rune-ratings.json` (both described in
//! `docs/expedition-helper/rewards-data.md`).
//!
//! **A name comes from the table alone.** The row's reward and quantity name its
//! combination, that is its runes in order, and the marked tile picks one of
//! them. No tile is recognised by its glyph.
//!
//! **A patch can change a combination, so the picture has to agree with the
//! table** ([`Runes::passed_on`]). A name is given only when all of this holds:
//!
//! 1. the row has as many tiles as its combination has runes;
//! 2. every row has one fixed tile, all in one slot, and the table has one rune
//!    there for all of them; if not, no rune of the list is named;
//! 3. no tile of the picture speaks against the name of the carried one, by
//!    looking like it under another name or unlike it under the same name;
//! 4. the row has a gold frame in every slot where another row has one, as far
//!    as its tiles go.
//!
//! A failed check is a reason ([`WhyUnnamed`]), and some reasons say more than
//! that nothing is known: the picture contradicts the table
//! ([`WhyUnnamed::contradicts`]). Such a one outlasts its read: the memory of the
//! list ([`crate::memory`]) says how long.
//!
//! **What that does not catch**: a changed combination of the same length and
//! with the same fixed rune, whose new carried rune no other row shows.
//!
//! The verdicts are the project's own judgement, based on player guides and not
//! measured in the game. How far a rune is passed on, the game's own text says: to
//! all monsters unearthed after this Remnant. Nobody watched the effect, and the
//! app does not say it.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::rewards::Rewards;
use crate::row::RowRead;

/// The tables as shipped, built into the app.
const COMBINATIONS: &str = include_str!("../../../data/combinations.json");
const RATINGS: &str = include_str!("../../../data/rune-ratings.json");
/// The format of both that this crate reads.
const SCHEMA: u64 = 1;

/// The app's own judgement of passing a rune on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Take,
    Good,
    /// Bad for one kind of character: [`Rune::condition`].
    AvoidIf,
    Risky,
    /// The app is not sure, or knows nothing of it.
    #[serde(rename = "none")]
    NoVerdict,
}

/// One of the game's runes, by poe2db's name for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rune {
    pub name: String,
    pub verdict: Verdict,
    /// Who should avoid it, for [`Verdict::AvoidIf`] alone: `ranged`.
    pub condition: Option<String>,
    /// The same where there is little room, `leech` for `leeching`; there
    /// whenever `condition` is.
    pub short_condition: Option<String>,
    /// Why, in our words; `None` for [`Verdict::NoVerdict`] alone.
    pub reason: Option<String>,
}

/// Whether a tile has a mark. Unsure counts as neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    Yes,
    No,
    Unsure,
}

/// One rune's tile in a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tile {
    /// The gold frame: the rune is passed on.
    pub carried: Seen,
    /// The blue corners: the rune is the Remnant's fixed one.
    pub fixed: Seen,
}

/// One row of a read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowSeen<'r> {
    /// `None`: it did not read.
    pub read: Option<RowRead<'r>>,
    /// Left to right; none for a row the view cuts.
    pub tiles: Vec<Tile>,
}

/// A tile of a read, by its row's place among the rows and its own place in the
/// row, both from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileAt {
    pub row: usize,
    pub tile: usize,
}

/// A rune that a row passes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carried<'t> {
    pub rune: &'t Rune,
    /// It is the Remnant's fixed one too, so every row has it.
    pub fixed: bool,
}

/// Why a rune is not named. The log says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhyUnnamed {
    RowUnread,
    /// The view cuts the row.
    NoTiles,
    /// The table has none of this reward in this quantity.
    NoCombination,
    /// Check 1.
    TileCount,
    /// One of the row's tiles may have the gold frame or not.
    CarriedUnsure,
    /// Check 2, as the next three: a tile of the list may have the blue corners
    /// or not.
    FixedUnsure,
    /// A row has no fixed tile, or two.
    FixedNotOne,
    FixedSlots,
    FixedRunes,
    /// For the fixed rune alone: no row's combination fits its tiles.
    NoRowFits,
    /// Check 3.
    Glyph,
    /// Check 4.
    CarriedMissing,
}

/// What a picture that contradicts the table speaks against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contradicts {
    /// The names of one row.
    Row,
    /// Every name in the list: the second check is of all its rows together.
    List,
}

impl WhyUnnamed {
    /// What the picture contradicts the table about; `None` when a part of it
    /// was not seen, or the table has nothing to compare it with.
    pub fn contradicts(self) -> Option<Contradicts> {
        // No arm for the rest: a new reason has to say which it is.
        match self {
            WhyUnnamed::TileCount | WhyUnnamed::Glyph | WhyUnnamed::CarriedMissing => {
                Some(Contradicts::Row)
            }
            WhyUnnamed::FixedNotOne | WhyUnnamed::FixedSlots | WhyUnnamed::FixedRunes => {
                Some(Contradicts::List)
            }
            WhyUnnamed::RowUnread
            | WhyUnnamed::NoTiles
            | WhyUnnamed::NoCombination
            | WhyUnnamed::CarriedUnsure
            | WhyUnnamed::FixedUnsure
            | WhyUnnamed::NoRowFits => None,
        }
    }

    /// The app's own words for it.
    pub fn words(self) -> &'static str {
        match self {
            WhyUnnamed::RowUnread => "the row did not read",
            WhyUnnamed::NoTiles => "no tiles",
            WhyUnnamed::NoCombination => "no combination of this reward and quantity",
            WhyUnnamed::TileCount => "another number of tiles than the combination has",
            WhyUnnamed::CarriedUnsure => "an unsure gold frame",
            WhyUnnamed::FixedUnsure => "unsure blue corners in the list",
            WhyUnnamed::FixedNotOne => "a row without exactly one fixed tile in the list",
            WhyUnnamed::FixedSlots => "fixed tiles in different slots",
            WhyUnnamed::FixedRunes => "fixed runes that disagree",
            WhyUnnamed::NoRowFits => "no row to name it by",
            WhyUnnamed::Glyph => "a glyph that contradicts the name",
            WhyUnnamed::CarriedMissing => "no gold frame where another row has one",
        }
    }
}

/// What the rows of one read pass on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassedOn<'t> {
    /// For each row, in the order given: its carried runes, left to right, and
    /// none when it surely passes on none.
    pub rows: Vec<Result<Vec<Carried<'t>>, WhyUnnamed>>,
    /// The rune every row has, carried or not.
    pub fixed: Result<&'t Rune, WhyUnnamed>,
}

/// The runes, and which of them each combination has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Runes {
    runes: Vec<Rune>,
    combinations: Vec<Combination>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Combination {
    /// As in `rewards.json`.
    reward: String,
    /// `None` when the game words the reward without one.
    quantity: Option<u32>,
    /// Places in [`Runes::runes`], in the order of the tiles.
    runes: Vec<usize>,
}

#[derive(Deserialize)]
struct CombinationsFile {
    schema: u64,
    combinations: Vec<CombinationRow>,
}

#[derive(Deserialize)]
struct CombinationRow {
    reward: String,
    quantity: Option<u32>,
    runes: Vec<String>,
}

#[derive(Deserialize)]
struct RatingsFile {
    schema: u64,
    runes: Vec<RatingRow>,
}

#[derive(Deserialize)]
struct RatingRow {
    rune: String,
    verdict: Verdict,
    condition: Option<String>,
    short_condition: Option<String>,
    reason: Option<String>,
}

impl Runes {
    /// The tables built into the app.
    ///
    /// # Panics
    /// When they do not parse, which the tests of this crate rule out for the
    /// files they were built with.
    pub fn shipped() -> &'static Runes {
        static TABLE: OnceLock<Runes> = OnceLock::new();
        TABLE.get_or_init(|| {
            Runes::parse(COMBINATIONS, RATINGS, Rewards::shipped())
                .expect("data/combinations.json and data/rune-ratings.json")
        })
    }

    /// The tables from their files' texts, or why they are refused.
    pub fn parse(combinations: &str, ratings: &str, rewards: &Rewards) -> Result<Runes, String> {
        let file: CombinationsFile =
            serde_json::from_str(combinations).map_err(|e| e.to_string())?;
        let rated: RatingsFile = serde_json::from_str(ratings).map_err(|e| e.to_string())?;
        for schema in [file.schema, rated.schema] {
            if schema != SCHEMA {
                return Err(format!("schema {schema} is not {SCHEMA}"));
            }
        }
        let mut runes: Vec<Rune> = Vec::new();
        for r in rated.runes {
            if runes.iter().any(|other| other.name == r.rune) {
                return Err(format!("{} is rated twice", r.rune));
            }
            let conditional = r.verdict == Verdict::AvoidIf;
            if [&r.condition, &r.short_condition].map(Option::is_some) != [conditional; 2] {
                return Err(format!("{}: both conditions or none, for avoid_if", r.rune));
            }
            if r.reason.is_some() != (r.verdict != Verdict::NoVerdict) {
                return Err(format!("{}: every verdict has a reason", r.rune));
            }
            runes.push(Rune {
                name: r.rune,
                verdict: r.verdict,
                condition: r.condition,
                short_condition: r.short_condition,
                reason: r.reason,
            });
        }
        let mut known: Vec<Combination> = Vec::new();
        for c in file.combinations {
            let CombinationRow {
                reward, quantity, ..
            } = c;
            if rewards.named(&reward).is_none() {
                return Err(format!("{reward} is no reward"));
            }
            let mut same = known.iter().filter(|k| k.reward == reward);
            if same.any(|k| k.quantity == quantity) {
                return Err(format!(
                    "{reward}, {quantity:?} of it, has two combinations"
                ));
            }
            if c.runes.is_empty() {
                return Err(format!("{reward} has no runes"));
            }
            let place = |name: &String| {
                let place = runes.iter().position(|r| r.name == *name);
                place.ok_or_else(|| format!("{name} is no rune"))
            };
            known.push(Combination {
                runes: c.runes.iter().map(place).collect::<Result<_, _>>()?,
                reward,
                quantity,
            });
        }
        Ok(Runes {
            runes,
            combinations: known,
        })
    }

    /// The rune of exactly this name.
    pub fn rune(&self, name: &str) -> Option<&Rune> {
        self.runes.iter().find(|r| r.name == name)
    }

    /// The runes of what a row gives, in the order of its tiles. A row without
    /// a quantity names its combination when its reward has just one.
    fn combination(&self, row: &RowRead) -> Option<Vec<&Rune>> {
        let of_reward = || {
            let all = self.combinations.iter();
            all.filter(|c| c.reward == row.reward.name)
        };
        let only = || of_reward().next().filter(|_| of_reward().count() == 1);
        let exact = of_reward().find(|c| c.quantity == row.quantity);
        let found = exact.or_else(|| only().filter(|_| row.quantity.is_none()))?;
        Some(found.runes.iter().map(|k| &self.runes[*k]).collect())
    }

    /// What the rows of one read pass on, by the four checks of the module.
    /// `alike` says whether two tiles look alike, `None` when that is unsure;
    /// a rune's name never rests on it, it can only take one away.
    pub fn passed_on(
        &self,
        rows: &[RowSeen],
        alike: impl Fn(TileAt, TileAt) -> Option<bool>,
    ) -> PassedOn<'_> {
        let named: Vec<_> = rows.iter().map(|row| self.names(row)).collect();
        let fixed = fixed_tile(rows, &named);
        // Over all the rows, those that did not read too.
        let carried_slots: BTreeSet<usize> = rows
            .iter()
            .flat_map(|row| slots(row, |tile| tile.carried == Seen::Yes))
            .collect();
        let contradicted = |at: TileAt, rune: &Rune| {
            let fitting = named.iter().enumerate();
            let mut tiles = fitting.flat_map(|(row, names)| {
                let names = names.iter().flatten().enumerate();
                names.map(move |(tile, name)| (TileAt { row, tile }, *name))
            });
            tiles.any(|(other, name)| {
                other != at && alike(at, other).is_some_and(|alike| alike != (name == rune))
            })
        };
        let passes_on = |(k, row): (usize, &RowSeen)| {
            let names = named[k].as_ref().map_err(|why| *why)?;
            if row.tiles.iter().any(|t| t.carried == Seen::Unsure) {
                return Err(WhyUnnamed::CarriedUnsure);
            }
            let (fixed_slot, _) = fixed?;
            let carried: BTreeSet<usize> = slots(row, |t| t.carried == Seen::Yes).collect();
            if carried_slots
                .range(..names.len())
                .any(|slot| !carried.contains(slot))
            {
                return Err(WhyUnnamed::CarriedMissing);
            }
            let rune = |slot: usize| {
                let (at, rune) = (TileAt { row: k, tile: slot }, names[slot]);
                if contradicted(at, rune) {
                    return Err(WhyUnnamed::Glyph);
                }
                Ok(Carried {
                    rune,
                    fixed: slot == fixed_slot,
                })
            };
            carried.into_iter().map(rune).collect()
        };
        PassedOn {
            rows: rows.iter().enumerate().map(passes_on).collect(),
            fixed: fixed.and_then(|(tile, rune)| {
                let mut fitting = (0..rows.len()).filter(|row| named[*row].is_ok());
                match fitting.any(|row| contradicted(TileAt { row, tile }, rune)) {
                    true => Err(WhyUnnamed::Glyph),
                    false => Ok(rune),
                }
            }),
        }
    }

    /// The table's name for each tile of a row that fits its combination: the
    /// first check.
    fn names(&self, row: &RowSeen) -> Result<Vec<&Rune>, WhyUnnamed> {
        let read = row.read.as_ref().ok_or(WhyUnnamed::RowUnread)?;
        if row.tiles.is_empty() {
            return Err(WhyUnnamed::NoTiles);
        }
        let runes = self.combination(read).ok_or(WhyUnnamed::NoCombination)?;
        match runes.len() == row.tiles.len() {
            true => Ok(runes),
            false => Err(WhyUnnamed::TileCount),
        }
    }
}

/// The slots of a row whose tiles are so.
fn slots<'a>(
    row: &'a RowSeen,
    is: impl Fn(&Tile) -> bool + 'a,
) -> impl Iterator<Item = usize> + 'a {
    let tiles = row.tiles.iter().enumerate();
    tiles
        .filter(move |(_, tile)| is(tile))
        .map(|(slot, _)| slot)
}

/// The second check: the list's one fixed slot and the table's one rune there.
/// A row that did not read has its say about the slot; one the view cuts has no
/// tiles and none.
fn fixed_tile<'t>(
    rows: &[RowSeen],
    named: &[Result<Vec<&'t Rune>, WhyUnnamed>],
) -> Result<(usize, &'t Rune), WhyUnnamed> {
    let whole = || rows.iter().filter(|row| !row.tiles.is_empty());
    if whole().any(|row| row.tiles.iter().any(|t| t.fixed == Seen::Unsure)) {
        return Err(WhyUnnamed::FixedUnsure);
    }
    let mut fixed = BTreeSet::new();
    for row in whole() {
        let mut of_row = slots(row, |t| t.fixed == Seen::Yes);
        match (of_row.next(), of_row.next()) {
            (Some(slot), None) => fixed.insert(slot),
            _ => return Err(WhyUnnamed::FixedNotOne),
        };
    }
    if fixed.len() > 1 {
        return Err(WhyUnnamed::FixedSlots);
    }
    let slot = fixed.pop_first().ok_or(WhyUnnamed::NoRowFits)?;
    let mut runes = named.iter().flatten().map(|names| names[slot]);
    let rune = runes.next().ok_or(WhyUnnamed::NoRowFits)?;
    match runes.all(|other| other == rune) {
        true => Ok((slot, rune)),
        false => Err(WhyUnnamed::FixedRunes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row::read_row;

    /// A list as a picture shows it: each row's text and its glyphs in order. A
    /// glyph is written as the rune it is, whatever the table says; behind it
    /// `*` is the gold frame, `~` the blue corners, and `*?` and `~?` are unsure
    /// ones. A row the view cuts has no glyphs.
    type Picture = Vec<(&'static str, String)>;

    fn picture(rows: &[(&'static str, &str)]) -> Picture {
        rows.iter().map(|(t, g)| (*t, g.to_string())).collect()
    }

    fn seen(glyph: &str, mark: char) -> Seen {
        match glyph.split_once(mark) {
            None => Seen::No,
            Some((_, rest)) if rest.starts_with('?') => Seen::Unsure,
            Some(_) => Seen::Yes,
        }
    }

    fn rows_of(picture: &Picture) -> Vec<RowSeen<'static>> {
        let tile = |glyph: &str| Tile {
            carried: seen(glyph, '*'),
            fixed: seen(glyph, '~'),
        };
        let row = |(text, glyphs): &(&str, String)| RowSeen {
            read: read_row(Rewards::shipped(), text),
            tiles: glyphs.split_whitespace().map(tile).collect(),
        };
        picture.iter().map(row).collect()
    }

    fn glyph_at(picture: &Picture, at: TileAt) -> &str {
        let glyph = picture[at.row].1.split_whitespace().nth(at.tile);
        glyph.expect("a tile").trim_end_matches(['*', '~', '?'])
    }

    /// The answers for a picture whose glyphs are all told apart.
    fn answers(picture: &Picture) -> PassedOn<'static> {
        Runes::shipped().passed_on(&rows_of(picture), |a, b| {
            Some(glyph_at(picture, a) == glyph_at(picture, b))
        })
    }

    /// A row's answer in one string: its runes, each with `~` when it is fixed.
    fn said(row: &Result<Vec<Carried>, WhyUnnamed>) -> Result<String, WhyUnnamed> {
        let rune = |c: &Carried| format!("{}{}", c.rune.name, if c.fixed { "~" } else { "" });
        let runes = row.as_ref().map_err(|why| *why)?;
        Ok(runes.iter().map(rune).collect::<Vec<_>>().join(" "))
    }

    fn all_said(picture: &Picture) -> Vec<Result<String, WhyUnnamed>> {
        answers(picture).rows.iter().map(said).collect()
    }

    fn fixed_name(picture: &Picture) -> Result<&'static str, WhyUnnamed> {
        answers(picture).fixed.map(|rune| rune.name.as_str())
    }

    fn names(rows: &[&str]) -> Vec<Result<String, WhyUnnamed>> {
        rows.iter().map(|r| Ok(r.to_string())).collect()
    }

    // The owner's captures of the game, by number: their rows and marks as
    // transcribed from the pictures. The glyphs are poe2db's names, which the
    // pictures were measured not to contradict.

    fn capture_35() -> Picture {
        picture(&[
            ("1x Saqawal's Rune of the Sky", ""),
            (
                "1x Saqawal's Rune of Erosion",
                "Rebirth Sky~ Vision Time* Toxic",
            ),
            ("Verisium Pile", "Cyclonic Sky~ Ward"),
            ("Skill: Rain of Blades", "Arcane Sky~ Tempest"),
            ("Support: Runic Infusion", "Electrocuting Sky~ Tempest"),
            ("Support: Runic Extraction", "Rebirth Sky~ Cyclonic"),
            ("Support: Fist Of Kalguur", "Bloodletting Sky~ Rage"),
            ("Skill: Wardbound Minions", "Tempest Sky~ Cyclonic"),
            ("Skill: Voltaic Barrier", "Ward Sky~ Lightning"),
            ("Skill: Hollow Shell", "Arcane Sky~ Earth"),
            ("Skill: Explosive Transmutation", "Cold Sky~ Fire"),
            ("Skill: Animus Splinters", "Cold Sky~ Tempest"),
        ])
    }

    fn capture_42() -> Picture {
        picture(&[
            (
                "1x Perfect Orb of Transmutation",
                "Adaptive Death Sky~ Oath* Celestial",
            ),
            (
                "1x Perfect Orb of Augmentation",
                "Adaptive Time Sky~ Tidal* Rebirth",
            ),
            (
                "1x Masterwork Rune",
                "Prismatic Wisdom Sky~ Arcane* Rebirth",
            ),
        ])
    }

    fn capture_43() -> Picture {
        picture(&[
            ("1x Lesser Jeweller's Orb", "Prismatic Arcane*~ Cyclonic"),
            ("3x Regal Orb", "Earth Arcane*~ Tidal"),
            ("2x Exalted Orb", "Adaptive Arcane*~ Tidal"),
        ])
    }

    fn capture_44() -> Picture {
        picture(&[
            (
                "Skill Level 20: Conductive Runes",
                "Cyclonic*~ Lightning* Vision Vision Life",
            ),
            (
                "Skill Level 20: Repulsion",
                "Cyclonic*~ Earth* Protective Lightning Life",
            ),
            (
                "Skill Level 20: Frostflame Nova",
                "Cyclonic*~ Lightning* Fire Momentum Life",
            ),
            (
                "Skill Level 20: Fragments Of The Past",
                "Cyclonic*~ Tempest* Lightning Toxic Life",
            ),
            (
                "Skill Level 20: Eternal March",
                "Cyclonic*~ Prismatic* Protective Rebirth Life",
            ),
            (
                "Skill Level 20: Detonate Living",
                "Cyclonic*~ Volcanic* Celestial Fire Life",
            ),
            ("Verisium Pile", "Cyclonic*~ Sky* Ward"),
            ("Support: Concussive Runes", "Cyclonic*~ Prismatic* Moon"),
            ("Skill: Conductive Runes", "Cyclonic*~ Lightning* Vision"),
            ("Skill: Repulsion", "Cyclonic*~ Earth* Protective"),
            ("Skill: Frostflame Nova", "Cyclonic*~ Cold* Fire"),
            ("Skill: Fragments Of The Past", ""),
        ])
    }

    #[test]
    fn every_combination_has_one_key() {
        let (table, rewards) = (Runes::shipped(), Rewards::shipped());
        assert_eq!(table.combinations.len(), 324);
        assert_eq!(table.runes.len(), 34);
        let mut keys = BTreeSet::new();
        for c in &table.combinations {
            assert!(keys.insert((&c.reward, c.quantity)), "{} twice", c.reward);
            // And a row that gives it finds these runes.
            let row = RowRead {
                quantity: c.quantity,
                reward: rewards.named(&c.reward).expect("a reward"),
            };
            let runes: Vec<&Rune> = c.runes.iter().map(|k| &table.runes[*k]).collect();
            assert_eq!(table.combination(&row), Some(runes), "{}", row.words());
        }
        for r in rewards.rows() {
            let mut all = table.combinations.iter();
            assert!(all.any(|c| c.reward == r.name), "{} has none", r.name);
        }
    }

    #[test]
    fn a_reward_worded_without_a_quantity_finds_its_combination() {
        let table = Runes::shipped();
        let runes = |quantity, name| {
            let reward = Rewards::shipped().named(name).expect("a reward");
            let found = table.combination(&RowRead { quantity, reward })?;
            Some(found.iter().map(|r| r.name.as_str()).collect::<Vec<_>>())
        };
        let animus = Some(vec!["Cold", "Sky", "Tempest"]);
        assert_eq!(runes(None, "Skill: Animus Splinters"), animus);
        let ring = Some(vec!["Celestial", "Sky", "Cold", "Wisdom"]);
        assert_eq!(runes(None, "Unique Ring"), ring);
        let random = Some(vec!["Adaptive", "Opulent", "Death", "Tempest", "Tidal"]);
        assert_eq!(runes(None, "Random Currency"), random);
        // The one combination of a reward that is worded with one.
        assert_eq!(
            runes(None, "Masterwork Rune"),
            runes(Some(1), "Masterwork Rune")
        );
        assert!(runes(None, "Masterwork Rune").is_some());
        // Which of three it is cannot be known, and no other quantity stands in.
        assert_eq!(runes(None, "Regal Orb"), None);
        assert!(runes(Some(3), "Regal Orb").is_some(), "the control");
        assert_eq!(runes(Some(4), "Regal Orb"), None);
        assert_eq!(runes(Some(2), "Masterwork Rune"), None);
        assert_eq!(runes(Some(5), "Random Currency"), None);
    }

    #[test]
    fn a_row_names_the_runes_it_passes_on() {
        assert_eq!(all_said(&capture_42()), names(&["Oath", "Tidal", "Arcane"]));
        assert_eq!(fixed_name(&capture_42()), Ok("Sky"));

        // One long row with the gold frame, and shorter ones that end before it.
        let mut few = names(&["", "Time", "", "", "", "", "", "", "", "", "", ""]);
        few[0] = Err(WhyUnnamed::NoTiles);
        assert_eq!(all_said(&capture_35()), few);
        assert_eq!(fixed_name(&capture_35()), Ok("Sky"));

        // The verdict comes with the name.
        let answers = answers(&capture_42());
        let oath = answers.rows[0].as_ref().expect("named")[0].rune;
        assert_eq!((oath.verdict, &oath.condition), (Verdict::Good, &None));
        assert!(oath.reason.is_some());
    }

    #[test]
    fn a_fixed_rune_that_is_carried_is_both() {
        assert_eq!(all_said(&capture_43()), names(&["Arcane~"; 3]));
        assert_eq!(fixed_name(&capture_43()), Ok("Arcane"));

        let mut two = names(&[
            "Cyclonic~ Lightning",
            "Cyclonic~ Earth",
            "Cyclonic~ Lightning",
            "Cyclonic~ Tempest",
            "Cyclonic~ Prismatic",
            "Cyclonic~ Volcanic",
            "Cyclonic~ Sky",
            "Cyclonic~ Prismatic",
            "Cyclonic~ Lightning",
            "Cyclonic~ Earth",
            "Cyclonic~ Cold",
            "",
        ]);
        two[11] = Err(WhyUnnamed::NoTiles);
        assert_eq!(all_said(&capture_44()), two);
        // The same row with a letter misread: it does not read, and that takes
        // no name from the others.
        let mut list = capture_44();
        list[6].0 = "Verisium Pilc";
        two[6] = Err(WhyUnnamed::RowUnread);
        assert_eq!(all_said(&list), two);
        assert_eq!(fixed_name(&capture_44()), Ok("Cyclonic"));
    }

    #[test]
    fn a_count_that_does_not_fit_names_no_rune() {
        for glyphs in [
            "Adaptive Time Sky~ Tidal*",
            "Adaptive Time Sky~ Tidal* Rebirth Fire",
        ] {
            let mut list = capture_42();
            list[1].1 = glyphs.to_string();
            let mut expected = names(&["Oath", "", "Arcane"]);
            expected[1] = Err(WhyUnnamed::TileCount);
            assert_eq!(all_said(&list), expected, "{glyphs}");
        }
        // Nor does a row that seems to pass on none say so.
        let mut list = capture_35();
        list[3].1 = "Arcane Sky~".to_string();
        assert_eq!(all_said(&list)[3], Err(WhyUnnamed::TileCount));
        // A quantity the table does not know.
        let mut list = capture_43();
        list[1].0 = "4x Regal Orb";
        assert_eq!(all_said(&list)[1], Err(WhyUnnamed::NoCombination));
    }

    #[test]
    fn fixed_runes_that_disagree_name_none_in_the_list() {
        let refused = |list: &Picture, why| {
            assert_eq!(all_said(list), vec![Err(why); list.len()]);
            assert_eq!(fixed_name(list), Err(why));
        };
        // The table has Celestial in the second slot of two Regal Orbs. The
        // glyphs are as the table says, so nothing else speaks against it.
        let mut list = capture_43();
        list.push(("2x Regal Orb", "Cyclonic Celestial*~".to_string()));
        refused(&list, WhyUnnamed::FixedRunes);

        // Another slot, none, and two.
        for (glyphs, why) in [
            ("Earth~ Arcane* Tidal", WhyUnnamed::FixedSlots),
            ("Earth Arcane* Tidal", WhyUnnamed::FixedNotOne),
            ("Earth~ Arcane*~ Tidal", WhyUnnamed::FixedNotOne),
        ] {
            let mut list = capture_43();
            list[1].1 = glyphs.to_string();
            refused(&list, why);
        }

        // A row that did not read says where its fixed tile is all the same.
        let mut list = capture_35();
        list[2].1 = "Cyclonic~ Sky Ward".to_string();
        assert_eq!(all_said(&list)[1], Err(WhyUnnamed::FixedSlots));
    }

    #[test]
    fn a_glyph_that_contradicts_its_name_names_no_rune() {
        let with = |row: usize, glyphs: &str| {
            let mut list = capture_42();
            list[row].1 = glyphs.to_string();
            list
        };
        // The table says Oath, and the picture shows what is Tidal elsewhere:
        // both rows may be the wrong one.
        let list = with(0, "Adaptive Death Sky~ Tidal* Celestial");
        let mut expected = names(&["", "", "Arcane"]);
        expected[0] = Err(WhyUnnamed::Glyph);
        expected[1] = Err(WhyUnnamed::Glyph);
        assert_eq!(all_said(&list), expected);
        assert_eq!(fixed_name(&list), Ok("Sky"));

        // One name with two glyphs: Lightning is carried in three rows.
        let mut list = capture_44();
        list[0].1 = "Cyclonic*~ Rage* Vision Vision Life".to_string();
        let said = all_said(&list);
        for row in [0, 2, 8] {
            assert_eq!(said[row], Err(WhyUnnamed::Glyph), "row {row}");
        }
        assert_eq!(said[1], Ok("Cyclonic~ Earth".to_string()));

        // Within one row.
        let list = with(0, "Adaptive Oath Sky~ Oath* Celestial");
        assert_eq!(all_said(&list)[0], Err(WhyUnnamed::Glyph));

        // The fixed rune's glyph under another name.
        let list = with(0, "Adaptive Sky Sky~ Oath* Celestial");
        assert_eq!(fixed_name(&list), Err(WhyUnnamed::Glyph));
        assert_eq!(all_said(&list)[1], Ok("Tidal".to_string()));

        // What the module says is not caught: no other row shows either rune.
        let list = with(0, "Adaptive Death Sky~ Opulent* Celestial");
        assert_eq!(all_said(&list)[0], Ok("Oath".to_string()));

        // Two glyphs that are neither alike nor different contradict nothing.
        let list = capture_42();
        let unsure = Runes::shipped().passed_on(&rows_of(&list), |_, _| None);
        assert_eq!(unsure, answers(&list));
    }

    #[test]
    fn an_unsure_mark_names_no_rune() {
        for list in [capture_35(), capture_42(), capture_43(), capture_44()] {
            let sure = all_said(&list);
            for row in 0..list.len() {
                let glyphs: Vec<&str> = list[row].1.split_whitespace().collect();
                for tile in 0..glyphs.len() {
                    let marked = |mark: &str| {
                        let bare = glyphs[tile].replace(mark, "");
                        let mut glyphs = glyphs.clone();
                        let unsure = format!("{bare}{mark}?");
                        glyphs[tile] = &unsure;
                        let mut list = list.clone();
                        list[row].1 = glyphs.join(" ");
                        list
                    };
                    // The gold frame: this row is unsure, and no other row says
                    // anything it did not say before.
                    let said = all_said(&marked("*"));
                    assert!(said[row].is_err(), "{:?}", list[row]);
                    for (now, before) in said.iter().zip(&sure) {
                        assert!(now == before || now.is_err(), "{now:?}, not {before:?}");
                    }
                    // The blue corners: the second check has no answer.
                    let list = marked("~");
                    assert!(all_said(&list).iter().all(Result::is_err));
                    assert_eq!(fixed_name(&list), Err(WhyUnnamed::FixedUnsure));
                }
            }
        }
    }

    #[test]
    fn a_gold_slot_missing_in_one_long_row_is_unsure() {
        let mut list = capture_42();
        list[1].1 = "Adaptive Time Sky~ Tidal Rebirth".to_string();
        let mut expected = names(&["Oath", "", "Arcane"]);
        expected[1] = Err(WhyUnnamed::CarriedMissing);
        assert_eq!(all_said(&list), expected);

        // One of two is missing: the other one is not all it passes on.
        let mut list = capture_44();
        list[1].1 = "Cyclonic*~ Earth Protective Lightning Life".to_string();
        assert_eq!(all_said(&list)[1], Err(WhyUnnamed::CarriedMissing));

        // A row that did not read shows the slot all the same.
        let mut list = capture_35();
        list[2].1 = "Cyclonic Sky~ Ward*".to_string();
        assert_eq!(all_said(&list)[3], Err(WhyUnnamed::CarriedMissing));

        // Without a gold frame anywhere every row passes on none.
        let mut list = capture_42();
        for row in &mut list {
            row.1 = row.1.replace('*', "");
        }
        assert_eq!(all_said(&list), names(&["", "", ""]));
    }

    #[test]
    fn each_reason_says_whether_the_picture_contradicts_the_table() {
        for (why, about) in [
            (WhyUnnamed::TileCount, Some(Contradicts::Row)),
            (WhyUnnamed::Glyph, Some(Contradicts::Row)),
            (WhyUnnamed::CarriedMissing, Some(Contradicts::Row)),
            (WhyUnnamed::FixedNotOne, Some(Contradicts::List)),
            (WhyUnnamed::FixedSlots, Some(Contradicts::List)),
            (WhyUnnamed::FixedRunes, Some(Contradicts::List)),
            (WhyUnnamed::RowUnread, None),
            (WhyUnnamed::NoTiles, None),
            (WhyUnnamed::NoCombination, None),
            (WhyUnnamed::CarriedUnsure, None),
            (WhyUnnamed::FixedUnsure, None),
            (WhyUnnamed::NoRowFits, None),
        ] {
            assert_eq!(why.contradicts(), about, "{why:?}");
        }

        // A row can hide what the list as a whole contradicts: it gives its own
        // reason first, and only the fixed rune's answer has the other.
        let mut list = capture_43();
        for row in &mut list {
            row.1 = row.1.replace('*', "*?");
        }
        list.push(("2x Regal Orb", "Cyclonic Celestial*?~".to_string()));
        assert_eq!(all_said(&list), vec![Err(WhyUnnamed::CarriedUnsure); 4]);
        assert_eq!(fixed_name(&list), Err(WhyUnnamed::FixedRunes));
    }

    #[test]
    fn a_rune_without_a_verdict_says_so() {
        let table = Runes::shipped();
        let rune = |name| table.rune(name).expect("a rune");
        for name in [
            "Tidal", "Cyclonic", "Bait", "Arcane", "Earth", "Bond", "Life", "Rebirth",
        ] {
            let r = rune(name);
            let none = (Verdict::NoVerdict, &None, &None, &None);
            let of_r = (r.verdict, &r.condition, &r.short_condition, &r.reason);
            assert_eq!(of_r, none, "{name}");
        }
        for (name, verdict, condition) in [
            ("Power", Verdict::Take, None),
            ("Death", Verdict::Good, None),
            ("Protective", Verdict::AvoidIf, Some("ranged")),
            ("Toxic", Verdict::Risky, None),
        ] {
            let r = rune(name);
            assert_eq!((r.verdict, r.condition.as_deref()), (verdict, condition));
            assert_eq!(r.short_condition.is_some(), condition.is_some(), "{name}");
            assert!(r.reason.is_some(), "{name}");
        }
        assert!(table.rune("tidal").is_none(), "names match as written");
    }

    /// The owner's decision of 2026-12-30: the app speaks for itself, and claims
    /// no more than is known, so what a rune does it only `may` do.
    #[test]
    fn a_reason_is_the_apps_own() {
        let agreed = [
            (
                "Adaptive",
                "Monsters may adapt to the element that hits them hardest.",
            ),
            (
                "Bloodletting",
                "Its monsters may leech life, and you may not be able to leech from them.",
            ),
            (
                "Death",
                "Worth it with care: slain monsters may merge into stronger ones.",
            ),
            (
                "Moon",
                "A danger in the arena that you may have to walk around.",
            ),
            (
                "Oath",
                "Worth it if you can handle more: a monster that summons allies may appear.",
            ),
            (
                "Opulent",
                "The best one to pass on: it may make monsters rarer.",
            ),
            (
                "Power",
                "Second only to Opulent: it may strengthen the Remnant's other runes, and with \
                 them the danger.",
            ),
            (
                "Prismatic",
                "It may not suit a character that deals elemental damage.",
            ),
            (
                "Protective",
                "Its monsters may raise shields that a ranged character has to step inside of.",
            ),
            (
                "Soul",
                "Worth it with care: each kill may strengthen the rest of the pack.",
            ),
            (
                "Stone",
                "It may not suit a character that deals physical damage.",
            ),
            ("Time", "Worth it: it may go well together with Oath."),
            ("Toxic", "A danger: you may need good chaos defences."),
            ("Vision", "It may not suit a character that curses."),
            ("Ward", "It may stop culling."),
        ];
        let table = Runes::shipped();
        let with_one = table.runes.iter().filter_map(|r| {
            let reason = r.reason.as_deref()?;
            Some((r.name.as_str(), reason))
        });
        assert_eq!(with_one.collect::<Vec<_>>(), agreed);
        for (name, reason) in agreed {
            assert!(reason.contains(" may "), "{name}");
            assert!(!reason.to_lowercase().contains("guide"), "{name}");
        }
    }

    #[test]
    fn a_table_that_could_name_a_wrong_rune_is_refused() {
        let combination = |reward: &str, quantity: &str, runes: &str| {
            format!(r#"{{"reward":"{reward}","quantity":{quantity},"runes":[{runes}]}}"#)
        };
        let rating_with = |rune: &str, verdict: &str, conditions: [&str; 2], reason: &str| {
            let [condition, short] = conditions;
            format!(
                r#"{{"rune":"{rune}","verdict":"{verdict}","condition":{condition},"short_condition":{short},"reason":{reason},"sources":[]}}"#
            )
        };
        let rating = |rune: &str, verdict: &str, condition: &str, reason: &str| {
            rating_with(rune, verdict, [condition; 2], reason)
        };
        let parse = |schema: u64, combinations: &[String], ratings: &[String]| {
            let combinations = combinations.join(",");
            let ratings = ratings.join(",");
            Runes::parse(
                &format!(r#"{{"schema":{schema},"combinations":[{combinations}]}}"#),
                &format!(r#"{{"schema":1,"runes":[{ratings}]}}"#),
                Rewards::shipped(),
            )
        };
        let one = combination("Regal Orb", "1", r#""Moon""#);
        let moon = rating("Moon", "none", "null", "null");
        let rated = std::slice::from_ref(&moon);
        let two = combination("Regal Orb", "2", r#""Moon""#);
        assert!(parse(1, &[one.clone(), two], rated).is_ok(), "the control");
        let fire = rating("Fire", "avoid_if", r#""ranged""#, r#""why""#);
        let both = [moon.clone(), fire];
        assert!(
            parse(1, std::slice::from_ref(&one), &both).is_ok(),
            "the control"
        );
        assert!(parse(2, std::slice::from_ref(&one), rated).is_err());
        assert!(
            parse(1, &[one.clone(), one.clone()], rated).is_err(),
            "one key twice"
        );
        for wrong in [
            combination("Regal Orb", "1", ""),
            combination("Regal Orb", "1", r#""Mon""#),
            combination("Regal Ord", "1", r#""Moon""#),
        ] {
            assert!(
                parse(1, std::slice::from_ref(&wrong), rated).is_err(),
                "{wrong}"
            );
        }
        for wrong in [
            moon.clone(),
            rating("Fire", "best", "null", r#""why""#),
            rating("Fire", "disputed", "null", r#""why""#),
            rating_with("Fire", "avoid_if", [r#""ranged""#, "null"], r#""why""#),
            rating_with("Fire", "avoid_if", ["null", r#""ranged""#], r#""why""#),
            rating_with("Fire", "take", ["null", r#""ranged""#], r#""why""#),
            rating("Fire", "avoid_if", "null", r#""why""#),
            rating("Fire", "take", r#""ranged""#, r#""why""#),
            rating("Fire", "take", "null", "null"),
            rating("Fire", "none", "null", r#""why""#),
        ] {
            let ratings = [moon.clone(), wrong.clone()];
            assert!(
                parse(1, std::slice::from_ref(&one), &ratings).is_err(),
                "{wrong}"
            );
        }
    }
}
