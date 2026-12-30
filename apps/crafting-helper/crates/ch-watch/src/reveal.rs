//! What the options of the reveal window (the Well of Souls) offer: each
//! option's text matched to a modifier and its tier on the item that waits
//! for the reveal, and the item that revealing it would leave.
//!
//! An option is one modifier, so all of its text is one string: a long line
//! the window wraps, or a modifier of two lines in either order, needs no
//! case of its own. That string is compared with the whole text of every
//! modifier the reveal may offer ([`RevealPool`]), as the matcher compares a
//! tooltip's line (`text.rs`, [`LINE_THRESHOLD`], [`BEST_MARGIN`]), and, when
//! it is not exactly one of them, also word for word ([`same_words`]).
//!
//! The tier comes from the values alone: every tier on the variant whose
//! ranges hold them, whatever the item level, since an item can carry a tier
//! above the one its level allows (shot 03, measured). Two rules of the
//! matcher's do not apply. An offer has no header to read a tier from. And a
//! held modifier's old rolls, outside today's ranges, say nothing of a
//! modifier that is rolled now.
//!
//! As everywhere in this crate, unread is preferred to a guess. An option is
//!
//! - [`OptionRead::Settled`]: one modifier at one tier;
//! - [`OptionRead::Span`]: the words are one modifier's but the values fit
//!   several tiers. Eight texts of the data are an ordinary modifier's and an
//!   exclusive one's of the same side; where the values fit both, the span
//!   holds an offer of each, because only the name that the grab after the
//!   reveal shows tells them apart (`ch_data::join` needs it too);
//! - [`OptionRead::NoFit`]: clear text of a modifier the reveal cannot offer
//!   on this item (another side, class or variant, or a roll that only one of
//!   those has), so the window is probably another item's;
//! - [`OptionRead::Unread`]: everything else, a text the data does not hold
//!   among it, since nothing tells new words from garbled ones for sure.
//!   [`RevealPool::why_unread`] says which of the two it looks like, for a
//!   log: nothing decides anything by it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use ch_engine::ch_data::{self, DataMod, Section, Tier};
use ch_engine::ch_item::{Item, ItemClass};

use crate::matcher::{ranges_hold, unrevealed_one, with_revealed, BEST_MARGIN, LINE_THRESHOLD};
use crate::text::{prepare, prepare_template, similarity, Prepared};
use crate::OptionBox;

/// What one option of the reveal window offers.
#[derive(Clone, Debug, PartialEq)]
pub enum OptionRead {
    /// One modifier at one tier.
    Settled(Offer),
    /// The values fit more than one tier: every offer the option may be, the
    /// ordinary modifier's first, best tier first. Mostly tiers of one
    /// modifier; two modifiers with the same words are possible.
    Span(Vec<Offer>),
    /// The text cannot be trusted.
    Unread,
    /// Clear text, but of no modifier this item's reveal can offer.
    NoFit,
}

impl OptionRead {
    /// Every offer the option may be: one when settled, none when unread or
    /// no fit.
    pub fn offers(&self) -> &[Offer] {
        match self {
            OptionRead::Settled(offer) => std::slice::from_ref(offer),
            OptionRead::Span(offers) => offers,
            OptionRead::Unread | OptionRead::NoFit => &[],
        }
    }
}

/// Why an option is [`OptionRead::Unread`], or [`crate::LooseRead::Unread`]: a
/// fixed phrase each, never any of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnreadOption {
    /// No text, or not all of it, was read.
    NoText,
    /// Words the data does not use, near no modifier's text: most likely
    /// misread.
    Garbled,
    /// Near a modifier's text, but not word for word.
    NotWordForWord,
    /// Two modifiers fit about as well.
    TwoModifiers,
    /// Words the data uses, in a text no modifier of it has: most likely a
    /// modifier the data lacks.
    NotInData,
    /// A modifier's words, at a roll none of its tiers has.
    RollNotInData,
    /// A modifier that only an essence adds, which no reveal offers. Said only
    /// where no item is known ([`crate::read_without_item`]); on an item it is
    /// [`OptionRead::NoFit`].
    EssenceOnly,
}

impl UnreadOption {
    pub fn as_str(self) -> &'static str {
        match self {
            UnreadOption::NoText => "no text read",
            UnreadOption::Garbled => "garbled",
            UnreadOption::NotWordForWord => "not word for word",
            UnreadOption::TwoModifiers => "two modifiers fit",
            UnreadOption::NotInData => "not in the data",
            UnreadOption::RollNotInData => "roll not in the data",
            UnreadOption::EssenceOnly => "only an essence adds it",
        }
    }
}

/// A modifier offered, at one tier.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    /// The modifier's id in the class's data.
    pub mod_id: String,
    /// 1 is the best.
    pub tier: u32,
    /// How many tiers the modifier has on the item's variant, whatever the
    /// item level.
    pub of: u32,
    /// The values, in the order of the data's lines, also when the window
    /// shows the lines the other way round.
    pub values: Vec<f64>,
}

/// The modifiers the reveal of one item may offer: the ordinary and the
/// exclusive ones of its variant, on its unrevealed modifier's side, at every
/// tier. What an essence alone adds is not among them.
#[derive(Clone, Debug)]
pub struct RevealPool {
    item: Item,
    /// The unrevealed modifier's place in [`Item::modifiers`].
    at: usize,
    candidates: Vec<Candidate>,
}

#[derive(Clone, Debug)]
struct Candidate {
    data: &'static DataMod,
    /// Every tier on the item's variant, best first.
    tiers: &'static [Tier],
    wordings: Vec<Wording>,
}

impl RevealPool {
    /// The pool of an item grabbed before its reveal; `None` when it does not
    /// wait for exactly one, when its text does not say on which side, or
    /// when the data does not hold its base.
    pub fn of(item: &Item) -> Option<RevealPool> {
        let (at, side) = unrevealed_one(item)?;
        let (data, variant) = ch_data::variant_of(item).ok()?;
        let of_section = |section: Section| {
            data.mods
                .iter()
                .filter(move |m| m.section == section && m.kind == side)
                .filter(move |m| !m.tiers_on(variant).is_empty())
        };
        let candidates = of_section(Section::Normal)
            .chain(of_section(Section::Desecrated))
            .map(|m| Candidate {
                data: m,
                tiers: m.tiers_on(variant),
                wordings: wordings(&m.lines),
            })
            .collect();
        Some(RevealPool {
            item: item.clone(),
            at,
            candidates,
        })
    }

    /// What `option` offers. Its lines are taken in the order they are given.
    pub fn read(&self, option: &OptionBox) -> OptionRead {
        self.judge(option).unwrap_or(OptionRead::Unread)
    }

    /// Why `option` reads as [`OptionRead::Unread`]; `None` when it does not.
    pub fn why_unread(&self, option: &OptionBox) -> Option<UnreadOption> {
        self.judge(option).err()
    }

    fn judge(&self, option: &OptionBox) -> Result<OptionRead, UnreadOption> {
        self.read_text(&prepared(option)?)
    }

    fn read_text(&self, read: &Prepared) -> Result<OptionRead, UnreadOption> {
        // Exact words are those words. Otherwise each candidate in the line
        // order it is most alike in.
        let mut scored: Vec<(f64, &Candidate, &Wording)> = self
            .candidates
            .iter()
            .filter_map(|c| {
                let exact = c.wordings.iter().find(|w| w.masked == read.masked)?;
                Some((1.0, c, exact))
            })
            .collect();
        if scored.is_empty() {
            scored = self
                .candidates
                .iter()
                .filter_map(|c| {
                    let (score, wording) = c
                        .wordings
                        .iter()
                        .map(|w| (alike(&read.masked, &w.masked, LINE_THRESHOLD), w))
                        .reduce(|best, next| if next.0 > best.0 { next } else { best })?;
                    (score >= LINE_THRESHOLD).then_some((score, c, wording))
                })
                .collect();
        }
        let best = scored.iter().map(|(score, ..)| *score).fold(0.0, f64::max);

        // A text more like a modifier the reveal cannot offer than like any
        // it can is not this item's, clearly so or not.
        if best < 1.0 {
            if let Some((score, text, rolls)) = more_alike(&read.masked, best) {
                let clear =
                    score == 1.0 || score - best > BEST_MARGIN && same_words(&read.masked, text);
                return if !clear {
                    Err(UnreadOption::NotWordForWord)
                } else if any_holds(rolls, &read.values) {
                    Ok(OptionRead::NoFit)
                } else {
                    Err(UnreadOption::RollNotInData)
                };
            }
        }
        let Some((_, first, wording)) = scored.iter().find(|(score, ..)| *score == best) else {
            return Err(if known_words(&read.masked) {
                UnreadOption::NotInData
            } else {
                UnreadOption::Garbled
            });
        };
        if best < 1.0 && !same_words(&read.masked, &wording.masked) {
            return Err(UnreadOption::NotWordForWord);
        }

        // Other words about as near (`Cold` for `Fire`) must not fit the
        // values too, nor alone.
        let mut offers = Vec::new();
        for (_, c, w) in scored
            .iter()
            .filter(|(score, ..)| *score >= best - BEST_MARGIN)
        {
            let Some(values) = w.data_order(&read.values) else {
                continue;
            };
            for t in c.tiers.iter().filter(|t| ranges_hold(&t.values, &values)) {
                if !ch_data::same_lines(&c.data.lines, &first.data.lines) {
                    return Err(UnreadOption::TwoModifiers);
                }
                offers.push(Offer {
                    mod_id: c.data.id.clone(),
                    tier: t.tier,
                    of: c.tiers.len() as u32,
                    values: values.clone(),
                });
            }
        }
        if offers.len() > 1 {
            return Ok(OptionRead::Span(offers));
        }
        match offers.pop() {
            Some(offer) => Ok(OptionRead::Settled(offer)),
            // The right words at a roll no tier here has.
            None if every_text()
                .get(&wording.masked)
                .is_some_and(|ranges| any_holds(ranges, &read.values)) =>
            {
                Ok(OptionRead::NoFit)
            }
            None => Err(UnreadOption::RollNotInData),
        }
    }

    /// The item as a grab after the reveal of `offer` would parse, as far as
    /// the join and the engine read it: the offered modifier in the
    /// unrevealed one's place, marked desecrated whichever section it is from
    /// because the game's copy marks an ordinary one too. What only the
    /// copied text shows is left out: the modifier's tags, its roll ranges
    /// and its line numbers. `None` when `offer` is not one of this pool's.
    pub fn revealed(&self, offer: &Offer) -> Option<Item> {
        let c = self.candidates.iter().find(|c| c.data.id == offer.mod_id)?;
        let tier = c.tiers.iter().find(|t| t.tier == offer.tier)?;
        if !ranges_hold(&tier.values, &offer.values) {
            return None;
        }
        Some(with_revealed(
            &self.item,
            self.at,
            c.data,
            tier,
            &offer.values,
        ))
    }
}

/// All of the option's text as one, ready to compare.
pub(crate) fn prepared(option: &OptionBox) -> Result<Prepared, UnreadOption> {
    let text: Vec<&str> = option.lines.iter().map(|l| l.text.as_str()).collect();
    let read = prepare(&text.join(" "));
    if read.masked.is_empty() {
        return Err(UnreadOption::NoText);
    }
    Ok(read)
}

/// A modifier's whole text with its lines in one order, masked as
/// [`prepare`] masks the text read.
#[derive(Clone, Debug)]
pub(crate) struct Wording {
    pub(crate) masked: String,
    /// For each of the data's values, its place among this text's.
    places: Vec<usize>,
}

impl Wording {
    /// The values read off this text in the data's order; `None` when it
    /// takes another number of them.
    pub(crate) fn data_order(&self, read: &[f64]) -> Option<Vec<f64>> {
        (read.len() == self.places.len()).then(|| self.places.iter().map(|&p| read[p]).collect())
    }

    /// A tier's ranges in this text's order.
    fn text_order(&self, ranges: &[[f64; 2]]) -> Vec<[f64; 2]> {
        let mut out = ranges.to_vec();
        for (range, &p) in ranges.iter().zip(&self.places) {
            out[p] = *range;
        }
        out
    }
}

/// The modifier's text with its lines first to last, and last to first when
/// it has several.
pub(crate) fn wordings(lines: &[String]) -> Vec<Wording> {
    let first_to_last: Vec<usize> = (0..lines.len()).collect();
    let last_to_first: Vec<usize> = (0..lines.len()).rev().collect();
    let mut orders = vec![first_to_last];
    if lines.len() > 1 {
        orders.push(last_to_first);
    }
    let count = |n: usize| lines[n].matches('#').count();
    orders
        .iter()
        .map(|order| {
            let text: Vec<&str> = order.iter().map(|&n| lines[n].as_str()).collect();
            let mut starts = vec![0; lines.len()];
            let mut next = 0;
            for &n in order {
                starts[n] = next;
                next += count(n);
            }
            Wording {
                masked: prepare_template(&text.join(" ")).0,
                places: (0..lines.len())
                    .flat_map(|n| starts[n]..starts[n] + count(n))
                    .collect(),
            }
        })
        .collect()
}

/// [`similarity`], or 0 where the letters alone keep it under `least`
/// ([`most_alike`]). That spares most texts the comparison, which tries every
/// part.
pub(crate) fn alike(a: &str, b: &str, least: f64) -> f64 {
    let (shared, longer) = shared_letters(a, b);
    if ((2 * shared) as f64) < least * (longer + shared) as f64 {
        return 0.0;
    }
    similarity(a, b)
}

/// The most [`similarity`] can be by the letters alone: with `shared` letters
/// in common, a match ratio against the longer text is at most
/// `2 * shared / (longer + shared)`, whatever part of the shorter text is
/// taken.
pub(crate) fn most_alike(a: &str, b: &str) -> f64 {
    let (shared, longer) = shared_letters(a, b);
    (2 * shared) as f64 / (longer + shared).max(1) as f64
}

/// How many letters two texts have in common, and how many the longer has.
fn shared_letters(a: &str, b: &str) -> (usize, usize) {
    let (a, b) = (letters(a), letters(b));
    let shared = a.iter().zip(&b).map(|(x, y)| x.min(y)).sum();
    (shared, a.iter().sum::<usize>().max(b.iter().sum()))
}

/// Two words are the same one misread at this. Pinned by the tests: one wrong
/// letter in a word of four scores 0.75, `fire` against `life` 0.5.
const WORD_THRESHOLD: f64 = 0.6;

/// Whether the text read is `text` word for word: as many words, each alike
/// its own (one or two letters are too few to compare). A whole line is alike
/// another at [`LINE_THRESHOLD`] with a word lost, and `to Fire and
/// Resistances`, the `Chaos` in it unread, is then nearest the plain `to Fire
/// Resistance`. A tooltip's line has the item it is on to hold such a read
/// against; an option has nothing but its picture, whose words the locator
/// counts (`reveal_window.rs`). So the same letters with the spaces elsewhere
/// are not enough either: with one word lost and another taken apart there
/// are as many words as in the picture.
pub(crate) fn same_words(read: &str, text: &str) -> bool {
    let short = |w: &str| w.chars().count() <= 2;
    let (a, b): (Vec<&str>, Vec<&str>) = (read.split(' ').collect(), text.split(' ').collect());
    a.len() == b.len()
        && a.iter()
            .zip(&b)
            .all(|(x, y)| (short(x) && short(y)) || similarity(x, y) >= WORD_THRESHOLD)
}

/// How often each letter, digit and the space occurs; every other character
/// counts as one kind, which can only raise the bound [`alike`] takes.
fn letters(text: &str) -> [usize; 38] {
    let mut counts = [0; 38];
    for c in text.chars() {
        let kind = match c {
            'a'..='z' => c as usize - 'a' as usize,
            '0'..='9' => c as usize - '0' as usize + 26,
            ' ' => 36,
            _ => 37,
        };
        counts[kind] += 1;
    }
    counts
}

/// The roll ranges of every tier that has one text, each in the text's order.
pub(crate) type Rolls = Vec<Vec<[f64; 2]>>;

/// Every modifier's text in the data, of any class, side, section and
/// variant, with its lines in either order. Built when an option is first not
/// an exact text of its pool at a roll of its pool, or is first read without
/// an item: it takes every class's data.
pub(crate) fn every_text() -> &'static BTreeMap<String, Rolls> {
    static TEXTS: OnceLock<BTreeMap<String, Rolls>> = OnceLock::new();
    TEXTS.get_or_init(|| {
        let mut texts: BTreeMap<String, Rolls> = BTreeMap::new();
        for data in ItemClass::ALL.iter().filter_map(ch_data::class_data) {
            for m in &data.mods {
                for w in wordings(&m.lines) {
                    let rolls = texts.entry(w.masked.clone()).or_default();
                    for t in m.tiers.values().flatten() {
                        let ranges = w.text_order(&t.values);
                        if !rolls.contains(&ranges) {
                            rolls.push(ranges);
                        }
                    }
                }
            }
        }
        texts
    })
}

/// The text of [`every_text`] most alike `masked`, when it is alike it and
/// more so than `best`: its score, the text and its rolls.
fn more_alike(masked: &str, best: f64) -> Option<(f64, &'static str, &'static Rolls)> {
    let texts = every_text();
    if let Some((text, rolls)) = texts.get_key_value(masked) {
        return Some((1.0, text, rolls));
    }
    let mut found = None;
    let mut best = best;
    for (text, rolls) in texts {
        let score = alike(masked, text, best.max(LINE_THRESHOLD));
        if score >= LINE_THRESHOLD && score > best {
            best = score;
            found = Some((score, text.as_str(), rolls));
        }
    }
    found
}

/// Whether every word of `masked` is one the data's texts use.
pub(crate) fn known_words(masked: &str) -> bool {
    static WORDS: OnceLock<BTreeSet<&'static str>> = OnceLock::new();
    let words = WORDS.get_or_init(|| every_text().keys().flat_map(|t| t.split(' ')).collect());
    masked.split(' ').all(|w| words.contains(w))
}

pub(crate) fn any_holds(rolls: &Rolls, values: &[f64]) -> bool {
    rolls.iter().any(|ranges| ranges_hold(ranges, values))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_near_match_keeps_its_words() {
        assert!(same_words("to fjre resistance", "to fire resistance"));
        assert!(same_words("tc fire resistance", "to fire resistance"));
        assert!(!same_words("to life resistance", "to fire resistance"));
        assert!(!same_words("to fire and resistances", "to fire resistance"));
        assert!(!same_words("to fire", "to fire resistance"));
        // A space lost, or one read into a word.
        assert!(!same_words("tofire resistance", "to fire resistance"));
        assert!(!same_words("to fire resis tance", "to fire resistance"));
    }

    #[test]
    fn the_quick_bound_never_drops_a_match() {
        let texts: Vec<&String> = every_text().keys().collect();
        let mut alike_ones = 0;
        for pair in texts.windows(2) {
            let (a, b) = (pair[0].as_str(), pair[1].as_str());
            let whole = similarity(a, b);
            let quick = alike(a, b, LINE_THRESHOLD);
            assert!(quick == whole || (quick == 0.0 && whole < LINE_THRESHOLD));
            alike_ones += usize::from(whole >= LINE_THRESHOLD);
        }
        assert!(alike_ones > 20, "{alike_ones}");
    }

    #[test]
    fn each_line_order_keeps_every_value_its_own() {
        let lines = [
            "Adds # to # Fire Damage".to_string(),
            "+#% to Fire Resistance".to_string(),
        ];
        let [first, last] = wordings(&lines).try_into().expect("two orders");
        assert_eq!(
            first.data_order(&[1.0, 2.0, 3.0]),
            Some(vec![1.0, 2.0, 3.0])
        );
        assert_eq!(last.data_order(&[3.0, 1.0, 2.0]), Some(vec![1.0, 2.0, 3.0]));
        assert_eq!(last.data_order(&[3.0, 1.0]), None);
        assert_eq!(
            last.text_order(&[[1.0, 1.0], [2.0, 2.0], [3.0, 3.0]]),
            [[3.0, 3.0], [1.0, 1.0], [2.0, 2.0]]
        );
        assert_eq!(wordings(&lines[..1]).len(), 1);
    }
}
