//! A row's text to what the row gives: a quantity and a reward of the app's
//! own data, or nothing.
//!
//! **A row that is not sure is not read** ([`read_row`] gives `None`): the
//! price of another reward beside a row is the worst this app could show, an
//! unread row only says so, and the log says why ([`WhyUnread`]). Four rules
//! follow.
//!
//! - **A quantity is digits, then `x`**, with the look-alikes the OCR gives
//!   for the digits 1 and 0 (`lx` is what it reads in every `1x`). Nothing
//!   else is one, and a reward with a price id is unread without one, never one
//!   of it: the OCR may have lost a `3x`.
//!   Skills and supports are worded without (seen in screenshots). So are
//!   uniques, by the app's log of one session alone; a row of `Random Currency`
//!   has not been seen in the game. None of these ever has a price a quantity
//!   could change.
//! - **An item or a quest reward without a price id reads from its name alone**,
//!   since no value can come out wrong. The game writes some of them without a
//!   quantity: `Uncut Skill Gem` and `Verisium Pile` were seen so. The name has
//!   to be the row's whole text and exact, as [`Name`] compares: a near one
//!   could be what the OCR left of a quantity.
//! - **The nearest name has to be near, and nearer than every other by a
//!   clear step** ([`CLEARLY`]), by the quest tracker's fuzzy match asked both
//!   ways round: one way, `Rune of the Hunt` is found whole in `Farrul's Rune
//!   of the Hunt`.
//! - **`Lesser`, `Greater`, `Perfect` and every word with a digit in it match
//!   exactly**, once the nearest name is known. Asked before, a misread
//!   `Greater` would leave its reward out and hand the row to the plain one.
//!   Nor may the row have a word more than the name: it could be what is left
//!   of a `Lesser`.

use qt_screen::{fuzzy_score, normalize, MATCH_THRESHOLD};

use crate::rewards::{Kind, Reward, Rewards};

/// How much better the nearest name has to match than any other. Our choice:
/// a letter in a name of 20. Without it a changed letter can make a tie
/// (`Storn Rune` is as near to `Stone Rune` as to `Storm Rune`).
pub const CLEARLY: f64 = 0.05;

/// The words that tell rewards of one name apart.
const TIERS: [&str; 3] = ["lesser", "greater", "perfect"];

/// What a row that read gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowRead<'r> {
    /// `None` when the row is worded without one.
    pub quantity: Option<u32>,
    pub reward: &'r Reward,
}

impl RowRead<'_> {
    /// `2x Runic Alloy`, from the app's data.
    pub fn words(&self) -> String {
        match self.quantity {
            Some(n) => format!("{n}x {}", self.reward.name),
            None => self.reward.name.clone(),
        }
    }
}

/// Why a row did not read. The log says it, so it holds nothing of the row's
/// text, which is private.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhyUnread {
    NoText,
    /// The nearest name is of a kind that is worded with one, and it has a
    /// price id or is not exactly the row's whole text. Said before any other
    /// fault of the name: what the OCR made of the quantity is still in front of
    /// it, and would pass for an extra word.
    NoQuantity,
    /// Does not tell why: the OCR may have misread the name, or the table may
    /// lack the reward.
    NoNameNear,
    /// The nearest name is not nearer than every other by [`CLEARLY`].
    TwoNamesNear,
    /// The row's tier is not the nearest name's, or only one of them has any.
    /// No other name is tried, here and for the next two.
    Tier,
    Number,
    /// The row has more words than the nearest name.
    ExtraWord,
}

impl WhyUnread {
    /// The app's own words for it.
    pub fn words(self) -> &'static str {
        match self {
            WhyUnread::NoText => "no text",
            WhyUnread::NoQuantity => "no quantity",
            WhyUnread::NoNameNear => "no name near enough",
            WhyUnread::TwoNamesNear => "two names too close",
            WhyUnread::Tier => "a tier that does not fit",
            WhyUnread::Number => "a number that does not fit",
            WhyUnread::ExtraWord => "an extra word",
        }
    }
}

/// What `text`, a row as the OCR read it, gives; `None`: it did not read.
pub fn read_row<'r>(rewards: &'r Rewards, text: &str) -> Option<RowRead<'r>> {
    read_or_why(rewards, text).ok()
}

/// What `text`, a row as the OCR read it, gives, or why it did not read.
pub fn read_or_why<'r>(rewards: &'r Rewards, text: &str) -> Result<RowRead<'r>, WhyUnread> {
    let text = text.trim();
    if text.is_empty() {
        return Err(WhyUnread::NoText);
    }
    let (quantity, name) = match split_quantity(text) {
        Some((quantity, name)) => (Some(quantity), name),
        None => (None, text),
    };
    let (reward, why) = nearest(rewards, name).ok_or(WhyUnread::NoNameNear)?;
    let worded_without = match reward.kind {
        Kind::Gem | Kind::Unique | Kind::Random => true,
        Kind::Item | Kind::Quest => {
            reward.id.is_none() && Name::of(name).text == Name::of(&reward.name).text
        }
    };
    if quantity.is_none() && !worded_without {
        return Err(WhyUnread::NoQuantity);
    }
    why.map_or(Ok(RowRead { quantity, reward }), Err)
}

/// The quantity `text` starts with, and what follows its `x`.
fn split_quantity(text: &str) -> Option<(u32, &str)> {
    let (digits, name) = text.split_once(['x', 'X'])?;
    let digits: String = digits.chars().map(digit).collect::<Option<_>>()?;
    // No row gives none of a thing or writes `01x`.
    let quantity = digits.parse().ok().filter(|_| !digits.starts_with('0'))?;
    Some((quantity, name))
}

/// The digit `c` stands for in a quantity.
fn digit(c: char) -> Option<char> {
    match c {
        '0'..='9' => Some(c),
        'l' | 'I' | 'i' | '|' => Some('1'),
        'O' | 'o' => Some('0'),
        _ => None,
    }
}

/// The reward whose name is nearest to `text`, if one is near enough, and why
/// `text` does not name it all the same; `None` for that when it does.
fn nearest<'r>(rewards: &'r Rewards, text: &str) -> Option<(&'r Reward, Option<WhyUnread>)> {
    let text = Name::of(text);
    let names = rewards.names();
    let reward = |k: usize| &rewards.rows()[k];
    if let Some(k) = names.iter().position(|n| n.text == text.text) {
        return Some((reward(k), None));
    }
    // The likeliest first, and no name that cannot come within reach of the
    // nearest so far: the match itself is slow.
    let bounds = names.iter().map(|name| name.at_best(&text));
    let mut likeliest: Vec<(usize, f64)> = bounds.enumerate().collect();
    likeliest.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut scores: Vec<(usize, f64)> = Vec::new();
    let (mut nearest, mut score) = (0, 0.0);
    for (k, bound) in likeliest {
        if bound < f64::max(score, MATCH_THRESHOLD) - CLEARLY {
            break;
        }
        let this = names[k].score(&text);
        scores.push((k, this));
        if this > score {
            (nearest, score) = (k, this);
        }
    }
    if score < MATCH_THRESHOLD {
        return None;
    }
    let name = &names[nearest];
    // A name that differs in its numbers alone is ruled out by them.
    let others = scores
        .iter()
        .filter(|(k, _)| names[*k].without_numbers != name.without_numbers);
    let next = others.map(|(_, s)| *s).fold(0.0, f64::max);
    let why = if !name.tiers().eq(text.tiers()) {
        Some(WhyUnread::Tier)
    } else if name.exact != text.exact {
        Some(WhyUnread::Number)
    } else if name.words < text.words {
        Some(WhyUnread::ExtraWord)
    } else if score - next < CLEARLY {
        Some(WhyUnread::TwoNamesNear)
    } else {
        None
    };
    Some((reward(nearest), why))
}

/// A name or a row's text as it is compared: its letters, digits and spaces,
/// in lower case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Name {
    text: String,
    words: usize,
    /// Its words that match exactly or not at all, in order.
    exact: Vec<String>,
    without_numbers: String,
    /// How often it holds each letter, each digit, a space and anything else.
    letters: [u16; 38],
}

impl Name {
    pub(crate) fn of(text: &str) -> Name {
        let text = normalize(text);
        let numbered = |word: &str| word.contains(|c: char| c.is_ascii_digit());
        let words = || text.split(' ');
        let exact = words().filter(|w| numbered(w) || TIERS.contains(w));
        let without_numbers: Vec<&str> = words().filter(|w| !numbered(w)).collect();
        let mut letters = [0; 38];
        for c in text.chars() {
            let at = match c {
                'a'..='z' => c as usize - 'a' as usize,
                '0'..='9' => 26 + c as usize - '0' as usize,
                ' ' => 36,
                _ => 37,
            };
            letters[at] += 1;
        }
        Name {
            exact: exact.map(str::to_string).collect(),
            without_numbers: without_numbers.join(" "),
            letters,
            words: words().count(),
            text,
        }
    }

    /// Its words of [`TIERS`], in order.
    fn tiers(&self) -> impl Iterator<Item = &String> {
        self.exact.iter().filter(|w| TIERS.contains(&w.as_str()))
    }

    /// How well the two match, 0..=1: the worse of the two ways to ask.
    fn score(&self, other: &Name) -> f64 {
        fuzzy_score(&self.text, &other.text).min(fuzzy_score(&other.text, &self.text))
    }

    /// No less than [`Name::score`]'s answer, and cheap. The match is twice the
    /// letters it finds in both over the letters it compares; asked with the
    /// longer text, those are all of that one and at least as many of the
    /// other as it finds.
    fn at_best(&self, other: &Name) -> f64 {
        let both = self.letters.iter().zip(&other.letters);
        let shared: u16 = both.map(|(a, b)| a.min(b)).sum();
        let length = |n: &Name| n.letters.iter().sum::<u16>();
        let longer = length(self).max(length(other));
        2.0 * f64::from(shared) / f64::from((longer + shared).max(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Option<(Option<u32>, &'static str)> {
        let row = read_row(Rewards::shipped(), text)?;
        Some((row.quantity, row.reward.name.as_str()))
    }

    #[test]
    fn a_row_reads_to_its_quantity_and_reward() {
        for (text, quantity, reward) in [
            // As the OCR read them in the owner's client.
            ("lx Swift Alloy", 1, "Swift Alloy"),
            ("lx The Runefather's Alloy", 1, "The Runefather's Alloy"),
            ("2x Runic Alloy", 2, "Runic Alloy"),
            (
                "3x Perfect Orb of Transmutation",
                3,
                "Perfect Orb of Transmutation",
            ),
            // Misread by a letter, and by its apostrophe.
            ("2x Runlc Alloy", 2, "Runic Alloy"),
            ("1x The Runebinders Alloy", 1, "The Runebinder's Alloy"),
            (
                " 12x  Farrul's Rune of the Hunt ",
                12,
                "Farrul's Rune of the Hunt",
            ),
            ("1x Rune of the Hunt", 1, "Rune of the Hunt"),
            ("1x Medved's Boon", 1, "Medved's Boon"),
        ] {
            assert_eq!(read(text), Some((Some(quantity), reward)), "{text}");
        }
        let row = read_row(Rewards::shipped(), "lOx divine orb").unwrap();
        assert_eq!(row.words(), "10x Divine Orb", "in the app's own words");
    }

    #[test]
    fn one_and_ten_read_through_their_look_alikes() {
        for one in ["1", "l", "I", "i", "|"] {
            assert_eq!(
                read(&format!("{one}x Chaos Orb")),
                Some((Some(1), "Chaos Orb"))
            );
            for zero in ["0", "O", "o"] {
                let text = format!("{one}{zero}X Chaos Orb");
                assert_eq!(read(&text), Some((Some(10), "Chaos Orb")), "{text}");
            }
        }
        // Nothing else stands for a digit.
        for other in [
            "S",
            "Z",
            "B",
            "!",
            "t",
            "?",
            "1 ",
            "1.",
            "-1",
            "0",
            "O1",
            "99999999999",
        ] {
            assert_eq!(read(&format!("{other}x Chaos Orb")), None, "{other}x");
        }
    }

    #[test]
    fn a_row_without_a_quantity_is_unread() {
        for text in [
            "Swift Alloy",
            "x Swift Alloy",
            "1 Swift Alloy",
            "Exalted Orb",
            "Expansive Alloy",
            "1x",
            "",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
        // Worded without one, and never priced.
        for name in [
            "Skill Level 20: Leylines",
            "Support: Runic Infusion",
            "Unique Ring",
        ] {
            assert_eq!(read(name), Some((None, name)));
        }
        let row = read_row(Rewards::shipped(), "Random Currency").unwrap();
        assert_eq!(row.words(), "Random Currency");
    }

    /// The names of the table's items and quest rewards, without an id or with.
    fn counted(with_id: bool) -> Vec<&'static str> {
        let rows = Rewards::shipped().rows().iter();
        let counted = rows.filter(|r| matches!(r.kind, Kind::Item | Kind::Quest));
        let wanted = counted.filter(|r| r.id.is_some() == with_id);
        wanted.map(|r| r.name.as_str()).collect()
    }

    #[test]
    fn a_reward_without_a_price_id_reads_without_its_quantity() {
        let names = counted(false);
        assert_eq!(
            names,
            [
                "Krillson's Bay Key",
                "Medved's Boon",
                "Olroth's Boon",
                "Uhtred's Boon",
                "Uncut Skill Gem",
                "Uncut Spirit Gem",
                "Uncut Support Gem",
                "Verisium Pile",
                "Vorana's Boon",
            ]
        );
        for name in names {
            assert_eq!(read(name), Some((None, name)));
            let row = read_row(Rewards::shipped(), name).unwrap();
            assert_eq!(row.words(), name, "no quantity is made up");
            // With one it reads as before.
            assert_eq!(read(&format!("lx {name}")), Some((Some(1), name)));
        }
        // As names are compared: no matter the case, the ends, an apostrophe.
        assert_eq!(read(" uncut  skill gem "), Some((None, "Uncut Skill Gem")));
        assert_eq!(read("Medveds Boon"), Some((None, "Medved's Boon")));
    }

    #[test]
    fn a_reward_with_a_price_id_and_no_quantity_stays_unread() {
        let names = counted(true);
        assert_eq!(names.len(), 200);
        for name in names {
            let why = read_or_why(Rewards::shipped(), name);
            assert_eq!(why, Err(WhyUnread::NoQuantity), "{name}");
        }
        // Its level is what tells it from the gem that has no id.
        let level = "Uncut Skill Gem (Level 19)";
        assert_eq!(read(level), None);
        assert_eq!(read(&format!("1x {level}")), Some((Some(1), level)));
    }

    #[test]
    fn a_near_name_without_a_quantity_stays_unread() {
        // With a quantity in front of it such a name reads: the control.
        let (mut near, mut read_with_one) = (0, 0);
        for name in counted(false).into_iter().chain(["Swift Alloy"]) {
            for text in one_letter_changes(name) {
                // A space put in at an end, or a letter for its own capital.
                if normalize(&text) == normalize(name) {
                    continue;
                }
                assert_eq!(read(&text), None, "{text}");
                near += 1;
                read_with_one += usize::from(read(&format!("1x {text}")).is_some());
            }
            // What the OCR may leave of a quantity.
            for left in ["1 ", "Sx ", "x ", "l ", "1. ", "0x ", "2 x "] {
                let text = format!("{left}{name}");
                assert_eq!(read(&text), None, "{text}");
            }
        }
        assert!(read_with_one * 10 > near * 9, "{read_with_one} of {near}");
        let why = |text| read_or_why(Rewards::shipped(), text);
        for text in ["Uncut Skil Gem", "1 Uncut Skill Gem", "Sx Verisium Pile"] {
            assert_eq!(why(text), Err(WhyUnread::NoQuantity), "{text}");
        }
    }

    #[test]
    fn a_number_in_a_name_must_match_exactly() {
        let flux = |level: &str| read(&format!("1x Thaumaturgic Flux (Level {level})"));
        assert_eq!(flux("12"), Some((Some(1), "Thaumaturgic Flux (Level 12)")));
        // The rest of the name may be misread all the same.
        assert_eq!(
            read("1x Thaumaturgc Flux (Level 12)"),
            Some((Some(1), "Thaumaturgic Flux (Level 12)"))
        );
        for level in ["4", "21", "1", "l2", "1O", "IO", "ll", ""] {
            assert_eq!(flux(level), None, "level {level}");
        }
        // A level the table lacks is not the gem without a level.
        assert!(read("1x Uncut Skill Gem").is_some(), "the control");
        assert_eq!(read("1x Uncut Skill Gem (Level 18)"), None);
        assert_eq!(read("1x Uncut Support Gem (Level 5)"), None);
        // A number that no name has, and a second quantity.
        assert_eq!(read("1x Swift Alloy 2"), None);
        assert_eq!(read("1x 2x Swift Alloy"), None);
    }

    /// The game writes a long reward up to the last rune's tile. What a cut first
    /// letter or a tile's edge can leave of it, and a digit lost or read as
    /// another sign, is no level and no quantity.
    #[test]
    fn an_unclear_level_or_quantity_stays_unread() {
        let why = |text: &str| read_or_why(Rewards::shipped(), text).map(|r| r.words());
        let gem = "Skill Level 20: Verisium Manifestations";
        for text in [
            // What the OCR made of the letter cut in half (measured).
            "5kill Level 20: Verisium Manifestations",
            "Skill Level 2: Verisium Manifestations",
            "Skill Level 2O: Verisium Manifestations",
            "Skill Level 120: Verisium Manifestations",
            "Skill Level 19: Verisium Manifestations",
            "Skill Level: Verisium Manifestations",
            "1 Skill Level 20: Verisium Manifestations",
        ] {
            assert_eq!(why(text), Err(WhyUnread::Number), "{text}");
        }
        for text in [
            "Bx Greater Orb of Transmutation",
            "x Greater Orb of Transmutation",
        ] {
            assert_eq!(why(text), Err(WhyUnread::NoQuantity), "{text}");
        }
        // The controls: the whole name, and one that is only a letter short.
        assert_eq!(why(gem).as_deref(), Ok(gem));
        let short = why("kill Level 20: Powered by Verisium");
        assert_eq!(short.as_deref(), Ok("Skill Level 20: Powered by Verisium"));
    }

    #[test]
    fn a_tier_must_match_exactly() {
        for tier in ["Lesser", "Greater"] {
            let name = format!("{tier} Storm Rune");
            assert_eq!(read(&format!("1x {name}")).unwrap().1, name);
        }
        for text in [
            "1x Lessr Storm Rune",
            "1x Lcsser Storm Rune",
            // Near enough to the plain orb, were the right one left out.
            "1x Greatar Orb of Transmutation",
            "1x Perfeet Orb of Transmutation",
            // What is left of a tier, nearer to the plain rune by now.
            "1x L Storm Rune",
            "1x Le Storm Rune",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn a_row_that_did_not_read_says_why() {
        use WhyUnread::*;
        for (text, why) in [
            ("", NoText),
            ("  ", NoText),
            ("Swift Alloy", NoQuantity),
            ("1 Swift Alloy", NoQuantity),
            // What was read for the quantity is not taken for a word or a
            // number of the name.
            ("Sx Swift Alloy", NoQuantity),
            ("0x Swift Alloy", NoQuantity),
            ("1x", NoNameNear),
            ("1x Tattered Banner", NoNameNear),
            ("Tattered Banner", NoNameNear),
            ("1x Storn Rune", TwoNamesNear),
            ("1x Lessr Storm Rune", Tier),
            ("1x Greatar Orb of Transmutation", Tier),
            ("1x Thaumaturgic Flux (Level 4)", Number),
            ("1x Swift Alloy 2", Number),
            ("1x 2x Swift Alloy", Number),
            ("1x L Storm Rune", ExtraWord),
        ] {
            assert_eq!(read_or_why(Rewards::shipped(), text), Err(why), "{text}");
            assert_eq!(read(text), None, "{text}");
        }
        // The control: one that reads has none.
        let row = read_or_why(Rewards::shipped(), "2x Runic Alloy").unwrap();
        assert_eq!(row.words(), "2x Runic Alloy");
        assert_eq!(read_row(Rewards::shipped(), "2x Runic Alloy"), Some(row));
    }

    /// What the OCR takes for what, in the names of the table.
    const LOOK_ALIKES: [(&str, &str); 17] = [
        ("l", "1"),
        ("l", "I"),
        ("l", "|"),
        ("i", "l"),
        ("i", "1"),
        ("I", "l"),
        ("I", "1"),
        ("o", "0"),
        ("O", "0"),
        ("1", "l"),
        ("1", "I"),
        ("0", "O"),
        ("0", "o"),
        ("rn", "m"),
        ("m", "rn"),
        ("w", "vv"),
        ("cl", "d"),
    ];

    /// `name` with one place changed by a look-alike, and with every place.
    fn look_alikes(name: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (from, to) in LOOK_ALIKES {
            for (at, _) in name.match_indices(from) {
                out.push(format!("{}{to}{}", &name[..at], &name[at + from.len()..]));
            }
            out.push(name.replace(from, to));
        }
        out
    }

    /// `name` with one letter another one, left out, or put in.
    fn one_letter_changes(name: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (at, c) in name.char_indices().chain([(name.len(), ' ')]) {
            let (before, from) = (&name[..at], &name[at..]);
            for new in 'a'..='z' {
                out.push(format!("{before}{new}{from}"));
            }
            if c.is_alphabetic() {
                let after = &from[c.len_utf8()..];
                out.push(format!("{before}{after}"));
                for new in ('a'..='z').filter(|n| !c.eq_ignore_ascii_case(n)) {
                    out.push(format!("{before}{new}{after}"));
                }
            }
        }
        out
    }

    fn read_name<'r>(rewards: &'r Rewards, text: &str) -> Option<&'r Reward> {
        nearest(rewards, text).and_then(|(reward, why)| why.is_none().then_some(reward))
    }

    /// The strongest check of the reading: every name of the table, misread
    /// in every way of one letter and every look-alike, is itself or unread.
    #[test]
    fn no_misread_name_becomes_another_reward() {
        let table = Rewards::shipped();
        let rows = table.rows();
        let threads = std::thread::available_parallelism().map_or(4, usize::from);
        let part = |first: usize| {
            let (mut read, mut unread) = (0_usize, 0_usize);
            let mut wrong = Vec::new();
            for reward in rows.iter().skip(first).step_by(threads) {
                let name = &reward.name;
                assert_eq!(read_name(table, name), Some(reward), "as it is written");
                let texts = look_alikes(name)
                    .into_iter()
                    .chain(one_letter_changes(name));
                for text in texts {
                    match read_name(table, &text) {
                        None => unread += 1,
                        Some(r) if r == reward => read += 1,
                        Some(r) => wrong.push(format!("{text} is read as {}", r.name)),
                    }
                }
            }
            (read, unread, wrong)
        };
        let (mut read, mut unread, mut wrong) = (0, 0, Vec::new());
        std::thread::scope(|scope| {
            let parts: Vec<_> = (0..threads).map(|k| scope.spawn(move || part(k))).collect();
            for p in parts {
                let (r, u, w) = p.join().unwrap();
                read += r;
                unread += u;
                wrong.extend(w);
            }
        });
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        // The control: a reader that gave up on any change would pass, too.
        assert!(read > 9 * unread, "{read} read, {unread} unread");
        assert!(read > 200_000, "{read} read");
    }

    #[test]
    fn the_cheap_bound_is_never_below_the_score() {
        let names: Vec<Name> = Rewards::shipped()
            .rows()
            .iter()
            .step_by(7)
            .map(|r| Name::of(&r.name))
            .collect();
        for a in &names {
            for b in &names {
                assert!(
                    a.at_best(b) >= a.score(b) - 1e-9,
                    "{} and {}",
                    a.text,
                    b.text
                );
            }
        }
    }
}
