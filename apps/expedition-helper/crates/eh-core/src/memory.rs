//! What the app remembers of the open list: the rows read since it opened, so
//! that the ones scrolled out of view still count.
//!
//! **A read joins what is remembered only where a scroll would put it**
//! ([`Memory::see`]): shifted along the list, their common rows are the same
//! in the same order, two of them at least, and neither has rows beyond an end
//! the other has reached. Anything else is another list, and the memory
//! starts over with it.
//!
//! **One read alone can be wrong about an end**: in the moment the panel is
//! drawn its rows may be there and its scrollbar not yet, as if they were all
//! (not observed, and nothing rules it out). So the newest read that can tell
//! has the last word on an end it touches, and one that sees a list go on
//! undoes a read that showed the same list whole, both ends of it. An end that
//! was scrolled out of view stays known.
//!
//! **What a row passes on is remembered with it**, so a row scrolled past keeps
//! its runes, also when a later read does not see them. They have no say in
//! where a read joins, nor in anything else known of the rewards. Rows that give
//! the same and pass on other runes start the runes over, and nothing else: all
//! names go but the newer read's.
//!
//! **A picture that contradicts the table takes names away and keeps them away**
//! ([`Unnamed`]): a row's own, or those of the whole list, with the rows out of
//! view and the ones still to come. Any read can do it, also one that never
//! settled, or a contradiction that was scrolled past would be lost. Later names
//! are not taken, or scrolling the contradiction out of view would bring them
//! back. One thing lifts it ([`Memory::settled`]): all the rows that are
//! remembered, seen together in a read whose runes settled and that contradicts
//! nothing.
//!
//! That the rows fit does not prove it is the same list: the end of one can be
//! all of another. So the app also starts over ([`Memory::forget`]) whenever
//! it may have missed a list closing: `eh-app`'s watch says when.

use crate::row::RowRead;
use crate::runes::{Carried, Contradicts, WhyUnnamed};

/// What is known of the rows beyond one end of what was seen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum End {
    /// The list ends here: no row is beyond.
    Reached,
    MoreRows,
    #[default]
    Unknown,
}

impl End {
    /// What is known once a `newer` read spoke of the same row.
    fn then(self, newer: End) -> End {
        match newer {
            End::Unknown => self,
            _ => newer,
        }
    }
}

/// One row of a list, as a read shows it or as it is remembered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry<'r> {
    /// What it gives; `None`: it did not read.
    pub read: Option<RowRead<'r>>,
    /// The runes it passes on, left to right, and none when it surely passes on
    /// none; `None`: they were not named.
    pub runes: Option<Vec<Carried<'r>>>,
}

impl<'r> Entry<'r> {
    /// How many rows the two show to be the same one, 0 or 1; `None`: they are
    /// two rows. One that did not read agrees with any; the runes have no say.
    fn same(&self, other: &Entry<'r>) -> Option<usize> {
        match (self.read, other.read) {
            (Some(a), Some(b)) => (a == b).then_some(1),
            _ => Some(0),
        }
    }

    /// Whether both have their runes named, and not the same ones.
    fn passes_on_others(&self, other: &Entry<'r>) -> bool {
        matches!((&self.runes, &other.runes), (Some(a), Some(b)) if a != b)
    }

    /// What is known of the row once a `newer` read that agrees showed it too.
    fn and(&self, newer: &Entry<'r>) -> Entry<'r> {
        Entry {
            read: self.read.or(newer.read),
            runes: self.runes.as_ref().or(newer.runes.as_ref()).cloned(),
        }
    }
}

/// Rows of a list that follow each other, as one read shows them or as they
/// are remembered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stretch<'r> {
    /// Top to bottom.
    pub rows: Vec<Entry<'r>>,
    pub above: End,
    pub below: End,
}

/// Why a read did not name runes. It is no part of the [`Stretch`]: two reads
/// that differ in it alone are alike.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Unnamed {
    /// Of each row of the read, top to bottom; `None` for one that has names.
    pub rows: Vec<Option<WhyUnnamed>>,
    /// Of the list's fixed rune ([`crate::PassedOn::fixed`]). A row gives its own
    /// reason first, so no row may say what contradicts the whole list.
    pub list: Option<WhyUnnamed>,
}

impl Unnamed {
    /// The reason why row `k` of the read is refused.
    fn refused_row(&self, k: usize) -> Option<WhyUnnamed> {
        let why = self.rows.get(k).copied().flatten();
        why.filter(|why| why.contradicts() == Some(Contradicts::Row))
    }

    /// The reason why the whole list is.
    fn refused_list(&self) -> Option<WhyUnnamed> {
        self.list
            .filter(|why| why.contradicts() == Some(Contradicts::List))
    }
}

/// See the module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Memory<'r> {
    seen: Stretch<'r>,
    /// One read alone showed the whole list, so it does not scroll.
    whole: bool,
    /// For each row seen, the first contradiction that took its names.
    refused_rows: Vec<Option<WhyUnnamed>>,
    /// The first one that took those of the whole list.
    refused_list: Option<WhyUnnamed>,
}

impl<'r> Memory<'r> {
    /// Every row read since the list opened, in the list's order.
    pub fn rows(&self) -> &[Entry<'r>] {
        &self.seen.rows
    }

    /// Whether these are all the list has: [`End::Reached`] when both ends
    /// were.
    pub fn rest(&self) -> End {
        match (self.seen.above, self.seen.below) {
            (End::Reached, End::Reached) => End::Reached,
            (End::MoreRows, _) | (_, End::MoreRows) => End::MoreRows,
            _ => End::Unknown,
        }
    }

    /// Why row `k` gets no names, whatever a read says: the picture contradicted
    /// the table. `None`: it may have some.
    pub fn refused(&self, k: usize) -> Option<WhyUnnamed> {
        let row = self.refused_rows.get(k).copied().flatten();
        row.or(self.refused_list)
    }

    pub fn forget(&mut self) {
        *self = Memory::default();
    }

    /// Takes in a read, and says at which remembered row it starts. `unnamed`:
    /// why it has no names where it has none.
    pub fn see(&mut self, read: Stretch<'r>, unnamed: &Unnamed) -> usize {
        let first = self.join(read);
        let of_read = self.refused_rows.iter_mut().skip(first).enumerate();
        for (k, refused) in of_read {
            *refused = refused.or(unnamed.refused_row(k));
        }
        self.refused_list = self.refused_list.or(unnamed.refused_list());
        for k in 0..self.seen.rows.len() {
            if self.refused(k).is_some() {
                self.seen.rows[k].runes = None;
            }
        }
        first
    }

    /// Says that the runes of `read`, the last one taken in, settled: they were
    /// seen twice. That its rewards were is not enough. `first` is the row it
    /// starts at, as [`Memory::see`] gave it.
    ///
    /// This is what lifts a refusal, and only when all that is known is in this
    /// one picture: it shows every remembered row, reads each one that ever
    /// read, names runes, and contradicts nothing itself. A row that was refused
    /// has to be named by it.
    pub fn settled(&mut self, first: usize, read: &Stretch<'r>, unnamed: &Unnamed) {
        let rows = &self.seen.rows;
        let all = first == 0 && read.rows.len() == rows.len();
        let mut both = rows.iter().zip(&read.rows);
        let reads_all = both.all(|(old, new)| old.read.is_none() || new.read.is_some());
        let names = read.rows.iter().any(|row| row.runes.is_some());
        let refuses = unnamed.refused_list().is_some()
            || (0..read.rows.len()).any(|k| unnamed.refused_row(k).is_some());
        if !(all && reads_all && names) || refuses {
            return;
        }
        self.refused_list = None;
        for (k, new) in read.rows.iter().enumerate() {
            if new.runes.is_some() {
                self.refused_rows[k] = None;
                self.seen.rows[k].runes.clone_from(&new.runes);
            }
        }
    }

    /// Puts a read's rows where they belong among the remembered ones, or in
    /// their place, and says at which of them it starts.
    fn join(&mut self, read: Stretch<'r>) -> usize {
        let ends = [read.above, read.below];
        let whole = ends == [End::Reached; 2];
        if self.whole && ends.contains(&End::MoreRows) {
            // It scrolls after all: that read was wrong, and all that is
            // remembered hangs on it.
            self.forget();
        }
        self.whole |= whole;
        let Some(shift) = self.shift_of(&read) else {
            *self = Memory {
                refused_rows: vec![None; read.rows.len()],
                seen: read,
                whole,
                refused_list: None,
            };
            return 0;
        };
        let common = |(at, old): (isize, &Entry<'r>)| {
            row_at(&read, at - shift).is_some_and(|new| new.passes_on_others(old))
        };
        if (0..).zip(&self.seen.rows).any(common) {
            for row in &mut self.seen.rows {
                row.runes = None;
            }
        }
        let old = &self.seen;
        let first = shift.min(0);
        let last = (shift + len(&read)).max(len(old));
        let rows = (first..last)
            .map(|at| match (row_at(old, at), row_at(&read, at - shift)) {
                (Some(old), Some(new)) => old.and(new),
                (one, other) => one.or(other).cloned().unwrap_or_default(),
            })
            .collect();
        let refused = |at: isize| self.refused_rows.get(usize::try_from(at).ok()?).copied()?;
        let refused_rows = (first..last).map(refused).collect();
        let end = |of_old: End, of_read: End, past_old: isize| match past_old {
            0 => of_old.then(of_read),
            1.. => of_read,
            _ => of_old,
        };
        self.seen = Stretch {
            rows,
            above: end(old.above, read.above, -shift),
            below: end(old.below, read.below, shift + len(&read) - len(old)),
        };
        self.refused_rows = refused_rows;
        shift.max(0).unsigned_abs()
    }

    /// How many rows below the first one remembered `read` starts (above it
    /// when negative), or `None` when it fits nowhere, or in two places
    /// equally well.
    fn shift_of(&self, read: &Stretch<'r>) -> Option<isize> {
        let old = &self.seen;
        // One row alone has no order; a list may have no second one.
        let enough = 2.min(len(old)).min(len(read)).max(1).unsigned_abs();
        let fits = (1 - len(read)..len(old)).filter_map(|shift| {
            let past = shift + len(read) - len(old);
            let beyond_an_end = shift < 0 && old.above == End::Reached
                || shift > 0 && read.above == End::Reached
                || past > 0 && old.below == End::Reached
                || past < 0 && read.below == End::Reached;
            if beyond_an_end {
                return None;
            }
            let mut same = 0;
            for at in 0..len(old) {
                if let (Some(a), Some(b)) = (row_at(old, at), row_at(read, at - shift)) {
                    same += a.same(b)?;
                }
            }
            (same >= enough).then_some((same, shift))
        });
        let fits: Vec<(usize, isize)> = fits.collect();
        let most = fits.iter().map(|(same, _)| *same).max()?;
        let mut best = fits.iter().filter(|(same, _)| *same == most);
        match (best.next(), best.next()) {
            (Some((_, shift)), None) => Some(*shift),
            _ => None,
        }
    }
}

fn len(s: &Stretch<'_>) -> isize {
    // A list has far fewer rows than an `isize` can count.
    isize::try_from(s.rows.len()).unwrap_or(isize::MAX)
}

/// The row at `at`, when there is one.
fn row_at<'s, 'r>(s: &'s Stretch<'r>, at: isize) -> Option<&'s Entry<'r>> {
    s.rows.get(usize::try_from(at).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row::read_row;
    use crate::{Rewards, Runes};

    /// The long list of the owner's client; the short one, met at another
    /// Remnant, is its last seven rows.
    const LONG: [&str; 14] = [
        "1x The Runefather's Alloy",
        "1x The Runebinder's Alloy",
        "1x Transcendent Alloy",
        "1x Celestial Alloy",
        "1x Sovereign Alloy",
        "1x Mystic Alloy",
        "1x Prismatic Alloy",
        "1x Swift Alloy",
        "1x Cyclonic Alloy",
        "1x Orb of Alchemy",
        "1x Expansive Alloy",
        "1x Protective Alloy",
        "1x Adaptive Alloy",
        "2x Runic Alloy",
    ];

    impl Memory<'static> {
        /// Takes in a read that has no reason to give.
        fn saw(&mut self, read: Stretch<'static>) -> usize {
            self.see(read, &Unnamed::default())
        }
    }

    /// The reasons that take a row's names, those that take the whole list's,
    /// and those that take none.
    const OF_A_ROW: [WhyUnnamed; 3] = [
        WhyUnnamed::TileCount,
        WhyUnnamed::Glyph,
        WhyUnnamed::CarriedMissing,
    ];
    const OF_THE_LIST: [WhyUnnamed; 3] = [
        WhyUnnamed::FixedNotOne,
        WhyUnnamed::FixedSlots,
        WhyUnnamed::FixedRunes,
    ];
    const NOT_SEEN: [WhyUnnamed; 6] = [
        WhyUnnamed::RowUnread,
        WhyUnnamed::NoTiles,
        WhyUnnamed::NoCombination,
        WhyUnnamed::CarriedUnsure,
        WhyUnnamed::FixedUnsure,
        WhyUnnamed::NoRowFits,
    ];

    /// `why` said of the read's row `k` alone.
    fn of_row(k: usize, why: WhyUnnamed) -> Unnamed {
        let mut rows = vec![None; k];
        rows.push(Some(why));
        Unnamed { rows, list: None }
    }

    /// `why` said of the list, and no row that says it.
    fn of_list(why: WhyUnnamed) -> Unnamed {
        Unnamed {
            rows: vec![],
            list: Some(why),
        }
    }

    /// A row with this text, its runes not named.
    fn row(text: &str) -> Entry<'static> {
        Entry {
            read: read_row(Rewards::shipped(), text),
            runes: None,
        }
    }

    /// `texts` as a read shows them; `ends`: the first and the last end.
    fn read(texts: &[&str], ends: (End, End)) -> Stretch<'static> {
        Stretch {
            rows: texts.iter().map(|t| row(t)).collect(),
            above: ends.0,
            below: ends.1,
        }
    }

    /// Rows `from..to` of [`LONG`], with the ends a scrollbar would show.
    fn long(from: usize, to: usize) -> Stretch<'static> {
        let end = |reached| if reached { End::Reached } else { End::MoreRows };
        read(&LONG[from..to], (end(from == 0), end(to == LONG.len())))
    }

    fn names(memory: &Memory<'_>) -> Vec<String> {
        let words = |r: &Entry<'_>| r.read.map_or("?".to_string(), |r| r.words());
        memory.rows().iter().map(words).collect()
    }

    /// `stretch`, its rows passing on these runes: names, `-` for none at all,
    /// `?` for runes that were not named.
    fn passing_on(mut stretch: Stretch<'static>, runes: &[&str]) -> Stretch<'static> {
        assert_eq!(stretch.rows.len(), runes.len());
        let carried = |name: &str| Carried {
            rune: Runes::shipped().rune(name).expect("a rune"),
            fixed: false,
        };
        for (row, names) in stretch.rows.iter_mut().zip(runes) {
            row.runes = match *names {
                "?" => None,
                "-" => Some(Vec::new()),
                names => Some(names.split(' ').map(carried).collect()),
            };
        }
        stretch
    }

    /// The other way round.
    fn runes(memory: &Memory<'_>) -> Vec<String> {
        let words = |r: &Entry<'_>| match &r.runes {
            None => "?".to_string(),
            Some(none) if none.is_empty() => "-".to_string(),
            Some(runes) => {
                let names: Vec<&str> = runes.iter().map(|c| c.rune.name.as_str()).collect();
                names.join(" ")
            }
        };
        memory.rows().iter().map(words).collect()
    }

    #[test]
    fn rows_seen_before_a_scroll_still_count() {
        let mut m = Memory::default();
        assert_eq!(m.saw(long(0, 7)), 0);
        assert_eq!(m.rest(), End::MoreRows);
        // Down, in steps and past the middle; the last row is reached.
        assert_eq!(m.saw(long(3, 10)), 3);
        assert_eq!(names(&m), LONG[..10]);
        assert_eq!(m.rest(), End::MoreRows);
        assert_eq!(m.saw(long(7, 14)), 7);
        assert_eq!(names(&m), LONG);
        assert_eq!(m.rest(), End::Reached, "both ends were seen");
        // And back up: nothing is forgotten.
        assert_eq!(m.saw(long(2, 9)), 2);
        assert_eq!((names(&m).len(), m.rest()), (14, End::Reached));

        // From the bottom up, too.
        let mut m = Memory::default();
        m.saw(long(7, 14));
        assert_eq!(m.saw(long(4, 11)), 0);
        assert_eq!(names(&m), LONG[4..]);
        assert_eq!(m.rest(), End::MoreRows);
        assert_eq!(m.saw(long(0, 7)), 0);
        assert_eq!((names(&m).len(), m.rest()), (14, End::Reached));
    }

    #[test]
    fn a_row_that_read_once_stays_read() {
        let mut m = Memory::default();
        let mut hazy = long(0, 7);
        hazy.rows[2] = Entry::default();
        m.saw(hazy.clone());
        assert_eq!(names(&m)[2], "?");
        assert_eq!(m.saw(long(1, 8)), 1);
        assert_eq!(names(&m)[2], LONG[2]);
        assert_eq!(m.saw(hazy), 0);
        assert_eq!(names(&m)[2], LONG[2]);
    }

    #[test]
    fn a_different_list_starts_over() {
        let whole = (End::Reached, End::Reached);
        let short = || read(&LONG[7..], whole);
        let starts_over = |before: Stretch<'static>, after: Stretch<'static>| {
            let mut m = Memory::default();
            m.saw(before);
            let start = m.saw(after.clone());
            assert_eq!(start, 0);
            assert_eq!(m.seen, after);
        };
        // Other rows, and the same rows in another order.
        starts_over(long(0, 7), read(&["1x Chaos Orb", "1x Exalted Orb"], whole));
        let mut turned = long(3, 10);
        turned.rows.reverse();
        starts_over(long(0, 7), turned);
        // One quantity differs.
        let mut other = long(1, 8);
        other.rows[3] = row("2x Sovereign Alloy");
        starts_over(long(0, 7), other);
        // A jump that skipped rows, and one that left a single row in common:
        // two lists may share one.
        starts_over(long(0, 5), long(8, 14));
        starts_over(long(0, 5), long(4, 11));
        // The short list is the end of the long one, and says where it begins.
        starts_over(long(5, 12), short());
        starts_over(short(), long(5, 12));
        // One that is the beginning of the long one says where it ends.
        let beginning = || read(&LONG[..7], whole);
        starts_over(long(2, 9), beginning());
        starts_over(beginning(), long(2, 9));
        // Nothing read in either to tell them by.
        let blank = Stretch {
            rows: vec![Entry::default(); 7],
            ..long(0, 7)
        };
        starts_over(blank.clone(), long(0, 7));
        starts_over(long(0, 7), blank);
        // Rows that repeat fit in more than one place.
        let twice = ["1x Chaos Orb", "1x Chaos Orb", "1x Chaos Orb"];
        let open = (End::Unknown, End::Unknown);
        starts_over(read(&[twice[0]; 4], open), read(&twice, open));
    }

    #[test]
    fn a_row_scrolled_past_keeps_its_runes() {
        let mut m = Memory::default();
        m.saw(passing_on(long(0, 4), &["Power", "-", "?", "Moon Fire"]));
        assert_eq!(runes(&m), ["Power", "-", "?", "Moon Fire"]);
        // Rows that come again: what was named stays, what was not is added.
        let start = m.saw(passing_on(long(1, 5), &["-", "Oath", "?", "Bond"]));
        assert_eq!(start, 1);
        assert_eq!(runes(&m), ["Power", "-", "Oath", "Moon Fire", "Bond"]);
        // Nor does a read that names none of them take one away.
        m.saw(long(0, 4));
        assert_eq!(runes(&m), ["Power", "-", "Oath", "Moon Fire", "Bond"]);
        assert_eq!(names(&m), LONG[..5]);
        // Of a row that did not read the runes are not known either.
        let mut hazy = passing_on(long(0, 4), &["Power", "-", "?", "Moon Fire"]);
        hazy.rows[0] = Entry::default();
        assert_eq!(m.saw(hazy), 0);
        assert_eq!(runes(&m)[0], "Power");
    }

    /// Of the runes it is another list. The rows join by their rewards alone, so
    /// they stay.
    #[test]
    fn the_same_rewards_with_other_runes_are_another_list() {
        let first = || passing_on(long(0, 4), &["Power", "-", "?", "Moon Fire"]);
        let mut m = Memory::default();
        m.saw(first());
        m.saw(passing_on(long(1, 5), &["-", "?", "Moon Fire", "Bond"]));
        assert_eq!(
            runes(&m),
            ["Power", "-", "?", "Moon Fire", "Bond"],
            "the control"
        );

        // Another rune, one more, one less, none where there was one, and one
        // where there was none.
        for other in [
            ["-", "?", "Moon Cold", "Bond"],
            ["-", "?", "Moon Fire Bond", "Bond"],
            ["-", "?", "Moon", "Bond"],
            ["-", "?", "-", "Bond"],
            ["Toxic", "?", "Moon Fire", "Bond"],
        ] {
            let mut m = Memory::default();
            m.saw(first());
            assert_eq!(m.saw(passing_on(long(1, 5), &other)), 1, "{other:?}");
            assert_eq!(names(&m), LONG[..5], "{other:?}");
            assert_eq!(runes(&m)[0], "?", "{other:?}: of the row out of view");
            assert_eq!(runes(&m)[1..], other, "the newer read's stand");
            // They went as if not seen: the next read may name them.
            m.saw(first());
            assert_eq!(runes(&m)[0], "Power", "{other:?}");
        }

        // The same rune in another slot is another one, too: here it is the
        // fixed one.
        let mut fixed = first();
        fixed.rows[0].runes.as_mut().expect("runes")[0].fixed = true;
        let mut m = Memory::default();
        m.saw(fixed);
        m.saw(passing_on(long(0, 5), &["Power", "-", "?", "?", "Bond"]));
        assert_eq!(runes(&m), ["Power", "-", "?", "?", "Bond"]);

        // A refusal stays when the runes start over.
        let mut m = Memory::default();
        m.see(first(), &of_row(2, WhyUnnamed::Glyph));
        m.saw(passing_on(long(0, 4), &["Sky", "Sky", "Sky", "Sky"]));
        assert_eq!(runes(&m), ["Sky", "Sky", "?", "Sky"]);
    }

    #[test]
    fn a_name_that_a_later_read_refuses_is_gone() {
        let named = || passing_on(long(0, 4), &["Power", "Oath", "Moon", "-"]);
        for why in OF_A_ROW {
            for refused_row in 0..4 {
                let mut refused = named();
                refused.rows[refused_row].runes = None;
                let unnamed = of_row(refused_row, why);
                for refused_first in [false, true] {
                    let mut m = Memory::default();
                    if refused_first {
                        m.see(refused.clone(), &unnamed);
                        m.saw(named());
                    } else {
                        m.saw(named());
                        assert_eq!(runes(&m), ["Power", "Oath", "Moon", "-"], "the control");
                        m.see(refused.clone(), &unnamed);
                    }
                    let mut left = ["Power", "Oath", "Moon", "-"];
                    left[refused_row] = "?";
                    assert_eq!(runes(&m), left, "{why:?}, refused first: {refused_first}");
                    assert_eq!(m.refused(refused_row), Some(why));
                    assert_eq!(m.refused((refused_row + 1) % 4), None);
                    assert_eq!(names(&m), LONG[..4], "the rewards stay");
                }
            }
        }
        // The first reason is kept, and a name in the refusing read is none.
        let mut m = Memory::default();
        m.see(named(), &of_row(0, WhyUnnamed::Glyph));
        m.see(named(), &of_row(0, WhyUnnamed::TileCount));
        assert_eq!(runes(&m)[0], "?");
        assert_eq!(m.refused(0), Some(WhyUnnamed::Glyph));
    }

    #[test]
    fn a_refused_name_stays_away_on_a_scroll() {
        let sky = |from, to| passing_on(long(from, to), &vec!["Sky"; to - from]);
        let mut m = Memory::default();
        // One read of a view, and the second one alike that settles it.
        let mut settle = |from, to, unnamed: &Unnamed| {
            let first = m.see(sky(from, to), unnamed);
            m.see(sky(from, to), unnamed);
            m.settled(first, &sky(from, to), unnamed);
            runes(&m)
        };
        let none = Unnamed::default();
        assert_eq!(settle(0, 7, &none), ["Sky"; 7]);
        // The row that contradicts row 5 comes into view, goes and comes.
        let but_row_5 = |rows: usize| {
            let mut all = vec!["Sky"; rows];
            all[5] = "?";
            all
        };
        let contradicted = of_row(2, WhyUnnamed::Glyph);
        assert_eq!(settle(3, 10, &contradicted), but_row_5(10));
        assert_eq!(settle(6, 13, &none), but_row_5(13));
        assert_eq!(settle(4, 11, &none), but_row_5(13));
        assert_eq!(settle(0, 7, &none), but_row_5(13));

        // From the bottom up, where the rows before it move its place.
        let mut m = Memory::default();
        m.see(sky(7, 14), &of_row(1, WhyUnnamed::CarriedMissing));
        m.saw(sky(4, 11));
        m.saw(sky(0, 7));
        let mut but_row_8 = ["Sky"; 14];
        but_row_8[8] = "?";
        assert_eq!(runes(&m), but_row_8);
        // Another list has nothing of it.
        m.forget();
        m.saw(sky(7, 14));
        assert_eq!(runes(&m), ["Sky"; 7]);
        m.see(sky(7, 14), &of_list(WhyUnnamed::FixedSlots));
        m.saw(sky(0, 7));
        assert_eq!(runes(&m), ["Sky"; 7], "a jump");
    }

    /// The control of the refusals: what was not seen takes nothing away.
    #[test]
    fn a_mark_that_was_not_seen_keeps_the_earlier_name() {
        for why in NOT_SEEN {
            for unnamed in [of_row(1, why), of_list(why)] {
                let mut m = Memory::default();
                m.saw(passing_on(long(0, 4), &["Power", "Oath", "?", "-"]));
                m.see(long(0, 4), &unnamed);
                assert_eq!(runes(&m), ["Power", "Oath", "?", "-"], "{why:?}");
                assert_eq!((0..4).find_map(|k| m.refused(k)), None, "{why:?}");
                // Nor does it keep a later one away.
                m.saw(passing_on(long(0, 4), &["Power", "Oath", "Moon", "-"]));
                assert_eq!(runes(&m)[2], "Moon", "{why:?}");
            }
        }
        // The fixed rune's glyph is no refusal of the list, only a row's own is
        // one of that row.
        let mut m = Memory::default();
        m.saw(passing_on(long(0, 4), &["Power"; 4]));
        m.see(long(0, 4), &of_list(WhyUnnamed::Glyph));
        assert_eq!(runes(&m), ["Power"; 4]);
    }

    #[test]
    fn a_refusal_of_the_list_takes_every_name() {
        for why in OF_THE_LIST {
            let mut m = Memory::default();
            m.saw(passing_on(long(0, 5), &["Power"; 5]));
            assert_eq!(runes(&m), ["Power"; 5], "the control");
            // The first two rows are out of view, and one does not read. No row
            // says it: each has a reason of its own.
            let mut read = long(2, 7);
            read.rows[2] = Entry::default();
            let unnamed = Unnamed {
                rows: vec![Some(WhyUnnamed::CarriedUnsure); 5],
                list: Some(why),
            };
            assert_eq!(m.see(read, &unnamed), 2);
            assert_eq!(runes(&m), ["?"; 7], "{why:?}");
            // Rows seen later get none, nor do the ones that come back.
            m.saw(passing_on(long(5, 10), &["Moon"; 5]));
            m.saw(passing_on(long(0, 7), &["Power"; 7]));
            assert_eq!(runes(&m), ["?"; 10], "{why:?}");
            assert!((0..10).all(|k| m.refused(k) == Some(why)));
            assert_eq!(names(&m), LONG[..10]);
        }
    }

    #[test]
    fn a_settled_look_at_every_row_lifts_a_refusal() {
        let sky = |rows: usize| passing_on(long(0, rows), &vec!["Sky"; rows]);
        let none = Unnamed::default();
        let refusals = [
            of_row(1, WhyUnnamed::TileCount),
            of_list(WhyUnnamed::FixedNotOne),
        ];
        for refusal in &refusals {
            // What `read` leaves, taken in after the refusal and settled.
            let after = |read: Stretch<'static>, unnamed: &Unnamed| {
                let mut m = Memory::default();
                m.see(sky(5), refusal);
                assert_eq!(runes(&m)[1], "?");
                let first = m.see(read.clone(), unnamed);
                assert_eq!(runes(&m)[1], "?", "not before it settled");
                m.settled(first, &read, unnamed);
                m
            };
            let lifted = after(sky(5), &none);
            assert_eq!(runes(&lifted), ["Sky"; 5], "the control: {refusal:?}");
            assert_eq!(lifted.refused(1), None);

            // One condition broken at a time. A row is out of view, at either
            // end; one that had read did not; a row or the list is refused; no
            // row has a name.
            let below = passing_on(long(1, 5), &["Sky"; 4]);
            let mut unread = sky(5);
            unread.rows[3] = Entry::default();
            for (read, unnamed) in [
                (sky(4), none.clone()),
                (below, none.clone()),
                (unread, none.clone()),
                (sky(5), of_row(4, WhyUnnamed::Glyph)),
                (sky(5), of_list(WhyUnnamed::FixedRunes)),
                (long(0, 5), of_list(WhyUnnamed::FixedUnsure)),
            ] {
                let m = after(read, &unnamed);
                assert_eq!(runes(&m)[1], "?", "{unnamed:?}");
                assert!(m.refused(1).is_some(), "{unnamed:?}");
            }

            // More rows than before are every row, too; and one that never read
            // need not.
            let more = after(sky(7), &none);
            assert_eq!(runes(&more), ["Sky"; 7]);
            let mut hazy = sky(5);
            hazy.rows[3] = Entry::default();
            let mut m = Memory::default();
            m.see(hazy.clone(), refusal);
            m.saw(hazy.clone());
            m.settled(0, &hazy, &none);
            assert_eq!(runes(&m), ["Sky", "Sky", "Sky", "?", "Sky"]);
        }

        // Of the refused rows those that it names, whatever the others say.
        let both = Unnamed {
            rows: vec![Some(WhyUnnamed::Glyph), Some(WhyUnnamed::Glyph)],
            list: Some(WhyUnnamed::FixedSlots),
        };
        let mut m = Memory::default();
        m.see(long(0, 4), &both);
        let read = passing_on(long(0, 4), &["?", "Oath", "?", "Moon"]);
        let unsure = of_row(0, WhyUnnamed::CarriedUnsure);
        m.see(read.clone(), &unsure);
        m.settled(0, &read, &unsure);
        assert_eq!(runes(&m), ["?", "Oath", "?", "Moon"]);
        assert_eq!(m.refused(0), Some(WhyUnnamed::Glyph));
        m.saw(sky(4));
        assert_eq!(runes(&m), ["?", "Sky", "Sky", "Sky"]);
    }

    #[test]
    fn a_refusal_seen_in_passing_stays() {
        for refusal in [
            of_row(3, WhyUnnamed::Glyph),
            of_list(WhyUnnamed::FixedRunes),
        ] {
            let none = Unnamed::default();
            let mut m = Memory::default();
            let top = passing_on(long(0, 5), &["Sky"; 5]);
            m.saw(top.clone());
            m.settled(0, &top, &none);
            assert_eq!(runes(&m), ["Sky"; 5], "the control");
            // Read once on the way: its fourth row is the list's fifth.
            m.see(passing_on(long(1, 6), &["Sky"; 5]), &refusal);
            // The next view settles and names them all.
            let next = passing_on(long(3, 8), &["Sky"; 5]);
            for _ in 0..2 {
                let first = m.saw(next.clone());
                m.settled(first, &next, &none);
                assert_eq!(runes(&m)[4], "?");
            }
            assert!(m.refused(4).is_some());
        }
    }

    /// The same reads with runes of every kind and without any: the rows, the
    /// ends and the places are the same.
    #[test]
    fn runes_never_change_what_is_remembered_of_the_rewards() {
        let mut hazy = long(3, 9);
        hazy.rows[1] = Entry::default();
        let half_drawn = Stretch {
            above: End::Reached,
            below: End::Reached,
            ..long(0, 7)
        };
        let short = read(&LONG[7..], (End::Reached, End::Reached));
        let open = |from: usize, to: usize| read(&LONG[from..to], (End::Unknown, End::Unknown));
        let reads = [
            half_drawn,
            long(0, 7),
            hazy,
            long(6, 14),
            long(2, 9),
            // A jump, back again, and another list.
            long(0, 3),
            long(8, 14),
            short,
            open(4, 9),
            open(6, 9),
            open(5, 11),
        ];
        // What is known after each read: its place, the rows, the ends.
        let known = |runes_of: &dyn Fn(usize, usize) -> &'static str, unnamed: &Unnamed| {
            let mut m = Memory::default();
            let mut after = Vec::new();
            for (n, read) in reads.iter().enumerate() {
                let of_rows = (0..read.rows.len()).map(|k| runes_of(n, k));
                let read = passing_on(read.clone(), &of_rows.collect::<Vec<_>>());
                let first = m.see(read.clone(), unnamed);
                m.settled(first, &read, unnamed);
                after.push((first, names(&m), m.seen.above, m.seen.below, m.whole));
                assert_eq!(m.refused_rows.len(), m.rows().len());
            }
            after
        };
        let none = Unnamed::default();
        let without = known(&|_, _| "?", &none);
        let rows: Vec<usize> = without.iter().map(|(_, names, ..)| names.len()).collect();
        assert_eq!(
            rows,
            [7, 7, 9, 14, 14, 14, 14, 7, 5, 5, 7],
            "the control: they join and start over"
        );

        let differing = |n: usize, k: usize| ["Sky", "-", "Moon Fire", "?"][(3 * n + k) % 4];
        let mut refusals = vec![none];
        refusals.extend(OF_A_ROW.map(|why| of_row(1, why)));
        refusals.extend(OF_THE_LIST.map(of_list));
        refusals.extend(NOT_SEEN.map(of_list));
        for unnamed in &refusals {
            for runes_of in [
                &(|_, _| "Sky") as &dyn Fn(usize, usize) -> &'static str,
                &|_, _| "-",
                &|_, _| "?",
                &differing,
            ] {
                assert_eq!(known(runes_of, unnamed), without, "{unnamed:?}");
            }
        }
    }

    #[test]
    fn a_list_of_one_row_is_itself_again() {
        let one = || read(&["2x Runic Alloy"], (End::Reached, End::Reached));
        let mut m = Memory::default();
        m.saw(one());
        assert_eq!(m.saw(one()), 0);
        assert_eq!((names(&m).len(), m.rest()), (1, End::Reached));
        m.forget();
        assert_eq!((names(&m).len(), m.rest()), (0, End::Unknown));
    }

    #[test]
    fn what_is_beyond_is_known_from_either_read() {
        // The reader could not tell at first.
        let mut m = Memory::default();
        m.saw(read(&LONG[..5], (End::Unknown, End::Unknown)));
        assert_eq!(m.rest(), End::Unknown);
        m.saw(read(&LONG[..5], (End::Reached, End::Unknown)));
        assert_eq!(m.rest(), End::Unknown, "one end is not both");
        m.saw(read(&LONG[..5], (End::Unknown, End::Reached)));
        assert_eq!(m.rest(), End::Reached);
    }

    /// The first look at a long list fell into the moment the panel was drawn:
    /// its rows were there, its scrollbar was not.
    #[test]
    fn a_read_without_the_scrollbar_does_not_end_the_list() {
        let half_drawn = |from: usize, to: usize| Stretch {
            above: End::Reached,
            below: End::Reached,
            ..long(from, to)
        };
        let mut m = Memory::default();
        m.saw(half_drawn(0, 7));
        assert_eq!(m.rest(), End::Reached, "all that is known by then");
        for _ in 0..3 {
            assert_eq!(m.saw(long(0, 7)), 0);
            assert_eq!((names(&m).len(), m.rest()), (7, End::MoreRows));
        }
        // It is known in full once it was scrolled through, as always.
        m.saw(long(4, 11));
        m.saw(long(7, 14));
        assert_eq!(names(&m), LONG);
        assert_eq!(m.rest(), End::Reached);

        // The next read stands elsewhere: neither end of the first holds, also
        // the one that the next says nothing of.
        for (from, to) in [(3, 9), (4, 10), (4, 9)] {
            let mut m = Memory::default();
            m.saw(half_drawn(3, 10));
            m.saw(long(from, to));
            m.saw(long(0, 7));
            assert_eq!(names(&m), LONG[..to]);
            assert_eq!(m.rest(), End::MoreRows, "rows {from} to {to}");
        }

        // Nor does such a read end a list that is known to go on.
        let mut m = Memory::default();
        m.saw(long(0, 7));
        m.saw(half_drawn(0, 7));
        m.saw(long(0, 7));
        assert_eq!((names(&m).len(), m.rest()), (7, End::MoreRows));
    }

    #[test]
    fn the_newest_read_that_can_tell_says_whether_a_list_ends() {
        let ends = |reads: &[End]| {
            let mut m = Memory::default();
            for below in reads {
                m.saw(read(&LONG[..5], (End::MoreRows, *below)));
            }
            m.seen.below
        };
        assert_eq!(ends(&[End::Reached, End::MoreRows]), End::MoreRows);
        assert_eq!(ends(&[End::MoreRows, End::Reached]), End::Reached);
        assert_eq!(ends(&[End::Reached, End::Unknown]), End::Reached);
        assert_eq!(ends(&[End::MoreRows, End::Unknown]), End::MoreRows);
    }
}
