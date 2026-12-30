//! What the options of the reveal window (the Well of Souls) are when nobody
//! told which item waits for the reveal: the tiers their own text allows.
//!
//! The window shows no class, base, level or side, only each option's lines.
//! The level is not needed: a tier is the one whose range holds the value
//! (`reveal.rs`). The rest makes a [`Home`]: one class, base variant and side,
//! whose reveal offers its own modifiers at its own tiers. The options of one
//! window belong to one hidden modifier, and are taken to be all of its side
//! (seen on four reveals, not established as a rule), so they have one home
//! between them.
//!
//! - [`read_without_item`] reads one option: every home whose reveal may offer
//!   this text at these values, with the modifier, the tier and how many there
//!   are ([`LooseRead::Fits`]), or [`LooseRead::Unread`]. It knows nothing of
//!   the other options, so an equal text gives an equal answer.
//! - [`tiers_without_item`] reads the set: only the homes that every option
//!   read fits are left, and an option's answers are its tiers there. Of
//!   several none is dropped.
//!
//! **An answer is no better than the data.** The true tier is among the
//! answers, and one answer alone is the tier, as long as the item's own home
//! fits every option read. For that the options must be read right, and the
//! data must give that home every modifier and tier the game offers there. That
//! it does is not established. A text or a roll that no home has is unread and
//! narrows nothing. But one that the own home lacks and another has still fits
//! that other, and the own home is out for the whole set. Then there is no
//! common home, or the tiers are another's: any option's answer, not that one's
//! alone, can be one tier and wrong, and nothing here can tell. A value misread
//! as one that only other homes have does the same.
//! [`crate::RevealPool`] knows its home from the item, so there such an option
//! is no fit and changes no other's read. Tests that draw their options from
//! this same data cannot show a gap in it.
//!
//! A text is matched as [`crate::RevealPool`] matches it, against the texts of
//! all homes at once, and never less strictly than the item's own pool would:
//! near a text and not exactly it, the option is unread as soon as another text
//! might be meant. That is one about as near ([`BEST_MARGIN`]) whose values fit
//! too, or that some home offers without this one, and one that has these very
//! words and one more. There is no "does not fit": without an item there is
//! nothing it could not fit.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use ch_engine::ch_data::{self, ClassData, DataMod, Kind, Section, Tier};
use ch_engine::ch_item::ItemClass;

use crate::matcher::{ranges_hold, BEST_MARGIN, LINE_THRESHOLD};
use crate::reveal::{
    alike, any_holds, every_text, known_words, most_alike, prepared, same_words, wordings, Rolls,
    UnreadOption, Wording,
};
use crate::text::Prepared;
use crate::OptionBox;

/// Where a hidden modifier can be: a class, one of its base variants, and the
/// side. A reveal's options are taken to be all of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Home {
    /// The class as the `Item Class:` line writes it.
    pub class: &'static str,
    pub variant: &'static str,
    pub side: Kind,
}

/// A modifier at one tier that a reveal in one home may offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fit {
    pub home: Home,
    /// The modifier's id in the class's data; ids repeat across classes.
    pub mod_id: &'static str,
    /// 1 is the best.
    pub tier: u32,
    /// How many tiers the modifier has in that home, whatever the item level.
    pub of: u32,
}

/// One option read with no item to read it against.
#[derive(Clone, Debug, PartialEq)]
pub enum LooseRead {
    /// Everything the option may be.
    Fits {
        /// The values, in the order the window shows them.
        values: Vec<f64>,
        /// Never empty.
        fits: Vec<Fit>,
    },
    /// The text cannot be trusted, or no reveal offers it.
    Unread,
}

impl LooseRead {
    /// Everything the option may be, nothing when it is unread.
    pub fn fits(&self) -> &[Fit] {
        match self {
            LooseRead::Fits { fits, .. } => fits,
            LooseRead::Unread => &[],
        }
    }
}

/// One tier an option may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TierOf {
    /// 1 is the best.
    pub tier: u32,
    /// How many tiers the modifier has.
    pub of: u32,
}

/// The tiers of a window's options, with no item known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetTiers {
    /// No option was read.
    NoneRead,
    /// Options were read, and by the data no one item can offer them all: one
    /// of them is misread, or of a modifier the data gives to fewer items than
    /// the game. Neither always ends here, since another item may fit them all.
    NoCommonItem,
    /// Each option's possible tiers by the data, in the set's order, the best
    /// first; none for an option that is unread. That the true one is among
    /// them rests on the data lacking nothing of the item's (the module's doc).
    Tiers(Vec<Vec<TierOf>>),
}

/// What `option` may be on any item. Its lines are taken in the order they
/// are given.
pub fn read_without_item(option: &OptionBox) -> LooseRead {
    judge(option).unwrap_or(LooseRead::Unread)
}

/// Why `option` reads as [`LooseRead::Unread`]; `None` when it does not.
pub fn why_unread_without_item(option: &OptionBox) -> Option<UnreadOption> {
    judge(option).err()
}

/// The tiers of a window's options, `reads` being all of them. One that is
/// unread narrows nothing. One the data does not give the item's own home, but
/// gives another, narrows to the wrong homes (the module's doc).
pub fn tiers_without_item(reads: &[LooseRead]) -> SetTiers {
    let mut read = reads.iter().map(LooseRead::fits).filter(|f| !f.is_empty());
    let Some(first) = read.next() else {
        return SetTiers::NoneRead;
    };
    let mut homes: Vec<Home> = first.iter().map(|f| f.home).collect();
    for fits in read {
        homes.retain(|h| fits.iter().any(|f| f.home == *h));
    }
    if homes.is_empty() {
        return SetTiers::NoCommonItem;
    }
    let tiers = |read: &LooseRead| {
        let mut tiers: Vec<TierOf> = read
            .fits()
            .iter()
            .filter(|f| homes.contains(&f.home))
            .map(|f| TierOf {
                tier: f.tier,
                of: f.of,
            })
            .collect();
        tiers.sort_unstable();
        tiers.dedup();
        tiers
    };
    SetTiers::Tiers(reads.iter().map(tiers).collect())
}

fn judge(option: &OptionBox) -> Result<LooseRead, UnreadOption> {
    let read = prepared(option)?;
    let text = text_meant(&read)?;
    let mut fits = Vec::new();
    for c in carriers(text) {
        let Some(values) = c.wording.data_order(&read.values) else {
            continue;
        };
        for (home, tiers) in &c.homes {
            let held = tiers.iter().filter(|t| ranges_hold(&t.values, &values));
            fits.extend(held.map(|t| Fit {
                home: *home,
                mod_id: &c.data.id,
                tier: t.tier,
                of: tiers.len() as u32,
            }));
        }
    }
    if !fits.is_empty() {
        return Ok(LooseRead::Fits {
            values: read.values,
            fits,
        });
    }
    let held = every_text()
        .get(text)
        .is_some_and(|rolls| any_holds(rolls, &read.values));
    Err(if held {
        UnreadOption::EssenceOnly
    } else {
        UnreadOption::RollNotInData
    })
}

/// The text of the data that `read` is: exactly, or word for word with no
/// other that might be meant.
fn text_meant(read: &Prepared) -> Result<&'static str, UnreadOption> {
    let texts = every_text();
    if let Some((text, _)) = texts.get_key_value(&read.masked) {
        return Ok(text);
    }
    // The likeliest first: once one is found, few of the rest can come as near
    // and need the comparison.
    let mut texts: Vec<_> = texts
        .iter()
        .map(|(text, rolls)| (most_alike(&read.masked, text), text.as_str(), rolls))
        .collect();
    texts.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut near: Vec<(f64, &'static str, &'static Rolls)> = Vec::new();
    let mut best = 0.0_f64;
    for (_, text, rolls) in texts {
        let least = LINE_THRESHOLD.max(best - BEST_MARGIN);
        let score = alike(&read.masked, text, least);
        if score >= least {
            best = best.max(score);
            near.push((score, text, rolls));
        }
    }
    let Some(&(_, meant, _)) = near.iter().find(|(score, ..)| *score == best) else {
        return Err(if known_words(&read.masked) {
            UnreadOption::NotInData
        } else {
            UnreadOption::Garbled
        });
    };
    // `Leech 9% of Physical Damage as Life` is near a text that says `Leeches`,
    // and is another one, of attack damage, that lost a word.
    let short = every_text().keys().any(|t| a_word_short(&read.masked, t));
    if short || !same_words(&read.masked, meant) {
        return Err(UnreadOption::NotWordForWord);
    }
    let another = near
        .iter()
        .filter(|(score, text, _)| *text != meant && *score >= best - BEST_MARGIN)
        .any(|(score, text, rolls)| {
            *score == best
                || any_holds(rolls, &read.values) && !other_order(meant, text)
                || !homes(text).all(|h| homes(meant).any(|m| m == h))
        });
    if another {
        return Err(UnreadOption::TwoModifiers);
    }
    Ok(meant)
}

/// Whether `read` is `text` with one of its words lost and nothing else.
fn a_word_short(read: &str, text: &str) -> bool {
    let (read, text): (Vec<&str>, Vec<&str>) =
        (read.split(' ').collect(), text.split(' ').collect());
    read.len() + 1 == text.len()
        && (0..text.len()).any(|at| read[..at] == text[..at] && read[at..] == text[at + 1..])
}

/// A modifier a reveal may offer, with one of its texts.
struct Carrier {
    data: &'static DataMod,
    wording: Wording,
    /// Every home it is offered in, with its tiers there, best first.
    homes: Vec<(Home, &'static [Tier])>,
}

/// The modifiers with this text that some reveal may offer.
fn carriers(text: &str) -> &'static [Carrier] {
    static OFFERED: OnceLock<BTreeMap<String, Vec<Carrier>>> = OnceLock::new();
    let offered = OFFERED.get_or_init(|| {
        let mut offered: BTreeMap<String, Vec<Carrier>> = BTreeMap::new();
        for class in ItemClass::ALL.iter().filter_map(ch_data::class_data) {
            let of_reveals = class.mods.iter().filter(|m| m.section != Section::Essence);
            for data in of_reveals {
                let homes = homes_of(class, data);
                for (n, wording) in wordings(&data.lines).into_iter().enumerate() {
                    let same = offered.entry(wording.masked.clone()).or_default();
                    // Lines that read alike both ways are one text.
                    if n > 0 && same.last().is_some_and(|c| std::ptr::eq(c.data, data)) {
                        continue;
                    }
                    same.push(Carrier {
                        data,
                        wording,
                        homes: homes.clone(),
                    });
                }
            }
        }
        offered
    });
    offered.get(text).map_or(&[], Vec::as_slice)
}

/// Every variant of the class with a base that `data` has tiers on.
fn homes_of(class: &'static ClassData, data: &'static DataMod) -> Vec<(Home, &'static [Tier])> {
    data.tiers
        .iter()
        .filter(|(variant, tiers)| {
            !tiers.is_empty() && class.bases.iter().any(|b| b.variant == **variant)
        })
        .map(|(variant, tiers)| {
            let home = Home {
                class: &class.class,
                variant,
                side: data.kind,
            };
            (home, tiers.as_slice())
        })
        .collect()
}

fn homes(text: &str) -> impl Iterator<Item = Home> {
    carriers(text)
        .iter()
        .flat_map(|c| c.homes.iter().map(|(home, _)| *home))
}

/// Whether `other` is `text` with its lines the other way round.
fn other_order(text: &str, other: &str) -> bool {
    let (own, others) = (carriers(text), carriers(other));
    let of_text = |c: &Carrier| own.iter().any(|o| std::ptr::eq(o.data, c.data));
    !others.is_empty() && others.iter().all(of_text)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a gap in the data does, which no option drawn from that data can
    /// show: were the amulets' Strength missing, the other option of an amulet
    /// would get one tier, and another item's. The module's doc says so.
    #[test]
    fn a_gap_in_the_items_own_home_can_give_one_wrong_tier() {
        let lines = [
            "+10 to Strength",
            "+6% to all Elemental Resistances",
            "11% increased Skill Effect Duration",
        ];
        let mut reads = lines.map(|l| read_without_item(&OptionBox::from_text(&[l])));
        let own = |f: &Fit| f.home.class == "Amulets";
        let fit = reads[1]
            .fits()
            .iter()
            .find(|f| own(f))
            .expect("an amulet's");
        let truth = TierOf {
            tier: fit.tier,
            of: fit.of,
        };
        let resistance = |reads: &[LooseRead]| match tiers_without_item(reads) {
            SetTiers::Tiers(tiers) => tiers[1].clone(),
            none => panic!("{none:?}"),
        };
        assert!(resistance(&reads).contains(&truth));

        let LooseRead::Fits { fits, .. } = &mut reads[0] else {
            panic!("Strength is unread");
        };
        fits.retain(|f| !own(f));
        let answers = resistance(&reads);
        assert_eq!(answers.len(), 1, "{answers:?}");
        assert_ne!(answers[0], truth);
    }
}
