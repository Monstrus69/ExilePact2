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
//! its runes. Two rows that give the same and pass on other runes are rows of
//! two lists. One whose runes were not named agrees with any, as an unread row
//! does.
//!
//! That the rows fit does not prove it is the same list: the end of one can be
//! all of another. So the app also starts over ([`Memory::forget`]) whenever
//! it may have missed a list closing: `eh-app`'s watch says when.

use crate::row::RowRead;
use crate::runes::Carried;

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
    /// two rows. What is not known of one agrees with anything.
    fn same(&self, other: &Entry<'r>) -> Option<usize> {
        if let (Some(a), Some(b)) = (&self.runes, &other.runes) {
            if a != b {
                return None;
            }
        }
        match (self.read, other.read) {
            (Some(a), Some(b)) => (a == b).then_some(1),
            _ => Some(0),
        }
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

/// See the module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Memory<'r> {
    seen: Stretch<'r>,
    /// One read alone showed the whole list, so it does not scroll.
    whole: bool,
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

    pub fn forget(&mut self) {
        *self = Memory::default();
    }

    /// Takes in a read, and says at which remembered row it starts.
    pub fn see(&mut self, read: Stretch<'r>) -> usize {
        let ends = [read.above, read.below];
        let whole = ends == [End::Reached; 2];
        if self.whole && ends.contains(&End::MoreRows) {
            // It scrolls after all: that read was wrong, and all that is
            // remembered hangs on it.
            self.forget();
        }
        self.whole |= whole;
        let Some(shift) = self.shift_of(&read) else {
            *self = Memory { seen: read, whole };
            return 0;
        };
        let old = &self.seen;
        let first = shift.min(0);
        let last = (shift + len(&read)).max(len(old));
        let rows = (first..last)
            .map(|at| match (row_at(old, at), row_at(&read, at - shift)) {
                (Some(old), Some(new)) => old.and(new),
                (one, other) => one.or(other).cloned().unwrap_or_default(),
            })
            .collect();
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
        assert_eq!(m.see(long(0, 7)), 0);
        assert_eq!(m.rest(), End::MoreRows);
        // Down, in steps and past the middle; the last row is reached.
        assert_eq!(m.see(long(3, 10)), 3);
        assert_eq!(names(&m), LONG[..10]);
        assert_eq!(m.rest(), End::MoreRows);
        assert_eq!(m.see(long(7, 14)), 7);
        assert_eq!(names(&m), LONG);
        assert_eq!(m.rest(), End::Reached, "both ends were seen");
        // And back up: nothing is forgotten.
        assert_eq!(m.see(long(2, 9)), 2);
        assert_eq!((names(&m).len(), m.rest()), (14, End::Reached));

        // From the bottom up, too.
        let mut m = Memory::default();
        m.see(long(7, 14));
        assert_eq!(m.see(long(4, 11)), 0);
        assert_eq!(names(&m), LONG[4..]);
        assert_eq!(m.rest(), End::MoreRows);
        assert_eq!(m.see(long(0, 7)), 0);
        assert_eq!((names(&m).len(), m.rest()), (14, End::Reached));
    }

    #[test]
    fn a_row_that_read_once_stays_read() {
        let mut m = Memory::default();
        let mut hazy = long(0, 7);
        hazy.rows[2] = Entry::default();
        m.see(hazy.clone());
        assert_eq!(names(&m)[2], "?");
        assert_eq!(m.see(long(1, 8)), 1);
        assert_eq!(names(&m)[2], LONG[2]);
        assert_eq!(m.see(hazy), 0);
        assert_eq!(names(&m)[2], LONG[2]);
    }

    #[test]
    fn a_different_list_starts_over() {
        let whole = (End::Reached, End::Reached);
        let short = || read(&LONG[7..], whole);
        let starts_over = |before: Stretch<'static>, after: Stretch<'static>| {
            let mut m = Memory::default();
            m.see(before);
            let start = m.see(after.clone());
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
        m.see(passing_on(long(0, 4), &["Power", "-", "?", "Moon Fire"]));
        assert_eq!(runes(&m), ["Power", "-", "?", "Moon Fire"]);
        // Rows that come again: what was named stays, what was not is added.
        let start = m.see(passing_on(long(1, 5), &["-", "Oath", "?", "Bond"]));
        assert_eq!(start, 1);
        assert_eq!(runes(&m), ["Power", "-", "Oath", "Moon Fire", "Bond"]);
        // Nor does a read that names none of them take one away.
        m.see(long(0, 4));
        assert_eq!(runes(&m), ["Power", "-", "Oath", "Moon Fire", "Bond"]);
        assert_eq!(names(&m), LONG[..5]);
        // Of a row that did not read the runes are not known either.
        let mut hazy = passing_on(long(0, 4), &["Power", "-", "?", "Moon Fire"]);
        hazy.rows[0] = Entry::default();
        assert_eq!(m.see(hazy), 0);
        assert_eq!(runes(&m)[0], "Power");
    }

    #[test]
    fn the_same_rewards_with_other_runes_are_another_list() {
        let first = || passing_on(long(0, 4), &["Power", "-", "?", "Moon Fire"]);
        let rows = |m: &Memory<'_>| m.rows().len();
        let mut m = Memory::default();
        m.see(first());
        m.see(passing_on(long(1, 5), &["-", "?", "Moon Fire", "Bond"]));
        assert_eq!(rows(&m), 5, "the control: it joins");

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
            m.see(first());
            assert_eq!(m.see(passing_on(long(1, 5), &other)), 0, "{other:?}");
            assert_eq!(names(&m), LONG[1..5], "{other:?}");
            assert_eq!(runes(&m), other, "nothing of the other list");
        }

        // The same rune in another slot is another list, too: here it is the
        // fixed one.
        let mut fixed = first();
        fixed.rows[0].runes.as_mut().expect("runes")[0].fixed = true;
        let mut m = Memory::default();
        m.see(fixed);
        m.see(passing_on(long(0, 5), &["Power", "-", "?", "?", "Bond"]));
        assert_eq!(runes(&m)[3], "?", "it started over");

        // The short list is the end of the long one, and no end was seen: the
        // runes alone tell the two apart.
        let open = |from, to| read(&LONG[from..to], (End::Unknown, End::Unknown));
        let mut m = Memory::default();
        m.see(passing_on(open(4, 9), &["Sky"; 5]));
        assert_eq!(m.see(passing_on(open(6, 9), &["Sky"; 3])), 2, "the control");
        assert_eq!(m.see(passing_on(open(6, 9), &["Time"; 3])), 0);
        assert_eq!((rows(&m), runes(&m)), (3, vec!["Time".to_string(); 3]));
    }

    #[test]
    fn a_list_of_one_row_is_itself_again() {
        let one = || read(&["2x Runic Alloy"], (End::Reached, End::Reached));
        let mut m = Memory::default();
        m.see(one());
        assert_eq!(m.see(one()), 0);
        assert_eq!((names(&m).len(), m.rest()), (1, End::Reached));
        m.forget();
        assert_eq!((names(&m).len(), m.rest()), (0, End::Unknown));
    }

    #[test]
    fn what_is_beyond_is_known_from_either_read() {
        // The reader could not tell at first.
        let mut m = Memory::default();
        m.see(read(&LONG[..5], (End::Unknown, End::Unknown)));
        assert_eq!(m.rest(), End::Unknown);
        m.see(read(&LONG[..5], (End::Reached, End::Unknown)));
        assert_eq!(m.rest(), End::Unknown, "one end is not both");
        m.see(read(&LONG[..5], (End::Unknown, End::Reached)));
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
        m.see(half_drawn(0, 7));
        assert_eq!(m.rest(), End::Reached, "all that is known by then");
        for _ in 0..3 {
            assert_eq!(m.see(long(0, 7)), 0);
            assert_eq!((names(&m).len(), m.rest()), (7, End::MoreRows));
        }
        // It is known in full once it was scrolled through, as always.
        m.see(long(4, 11));
        m.see(long(7, 14));
        assert_eq!(names(&m), LONG);
        assert_eq!(m.rest(), End::Reached);

        // The next read stands elsewhere: neither end of the first holds, also
        // the one that the next says nothing of.
        for (from, to) in [(3, 9), (4, 10), (4, 9)] {
            let mut m = Memory::default();
            m.see(half_drawn(3, 10));
            m.see(long(from, to));
            m.see(long(0, 7));
            assert_eq!(names(&m), LONG[..to]);
            assert_eq!(m.rest(), End::MoreRows, "rows {from} to {to}");
        }

        // Nor does such a read end a list that is known to go on.
        let mut m = Memory::default();
        m.see(long(0, 7));
        m.see(half_drawn(0, 7));
        m.see(long(0, 7));
        assert_eq!((names(&m).len(), m.rest()), (7, End::MoreRows));
    }

    #[test]
    fn the_newest_read_that_can_tell_says_whether_a_list_ends() {
        let ends = |reads: &[End]| {
            let mut m = Memory::default();
            for below in reads {
                m.see(read(&LONG[..5], (End::MoreRows, *below)));
            }
            m.seen.below
        };
        assert_eq!(ends(&[End::Reached, End::MoreRows]), End::MoreRows);
        assert_eq!(ends(&[End::MoreRows, End::Reached]), End::Reached);
        assert_eq!(ends(&[End::Reached, End::Unknown]), End::Reached);
        assert_eq!(ends(&[End::MoreRows, End::Unknown]), End::MoreRows);
    }
}
