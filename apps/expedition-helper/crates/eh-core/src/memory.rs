//! What the app remembers of the open list: the rows read since it opened, so
//! that the ones scrolled out of view still count.
//!
//! **A read joins what is remembered only where a scroll would put it**
//! ([`Memory::see`]): shifted along the list, their common rows are the same
//! in the same order, two of them at least, and neither has rows beyond an end
//! the other has reached. Anything else is another list, and the memory
//! starts over with it.
//!
//! That the rows fit does not prove it is the same list: the end of one can be
//! all of another. So the app also starts over ([`Memory::forget`]) whenever
//! it may have missed a list closing: `eh-app`'s watch says when.

use crate::row::RowRead;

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
    /// Of two that speak of the same row, what is known. That a list ends at a
    /// row stays true once it was seen.
    fn or(self, other: End) -> End {
        match (self, other) {
            (End::Reached, _) | (_, End::Reached) => End::Reached,
            (End::MoreRows, _) | (_, End::MoreRows) => End::MoreRows,
            _ => End::Unknown,
        }
    }
}

/// Rows of a list that follow each other, as one read shows them or as they
/// are remembered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stretch<'r> {
    /// Top to bottom; `None`: a row that did not read.
    pub rows: Vec<Option<RowRead<'r>>>,
    pub above: End,
    pub below: End,
}

/// See the module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Memory<'r> {
    seen: Stretch<'r>,
}

impl<'r> Memory<'r> {
    /// Every row read since the list opened, in the list's order.
    pub fn rows(&self) -> &[Option<RowRead<'r>>] {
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
        let Some(shift) = self.shift_of(&read) else {
            self.seen = read;
            return 0;
        };
        let old = &self.seen;
        let first = shift.min(0);
        let last = (shift + len(&read)).max(len(old));
        let rows = (first..last)
            .map(|at| row_at(old, at).or_else(|| row_at(&read, at - shift)))
            .collect();
        let end = |of_old: End, of_read: End, past_old: isize| match past_old {
            0 => of_old.or(of_read),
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
                // A row that did not read agrees with any.
                if let (Some(a), Some(b)) = (row_at(old, at), row_at(read, at - shift)) {
                    if a != b {
                        return None;
                    }
                    same += 1;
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

/// The row at `at`, when it is one that read.
fn row_at<'r>(s: &Stretch<'r>, at: isize) -> Option<RowRead<'r>> {
    s.rows.get(usize::try_from(at).ok()?).copied().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row::read_row;
    use crate::Rewards;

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

    /// `texts` as a read shows them; `ends`: the first and the last end.
    fn read(texts: &[&str], ends: (End, End)) -> Stretch<'static> {
        Stretch {
            rows: texts
                .iter()
                .map(|t| read_row(Rewards::shipped(), t))
                .collect(),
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
        let words = |r: &Option<RowRead<'_>>| r.map_or("?".to_string(), |r| r.words());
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
        hazy.rows[2] = None;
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
        other.rows[3] = read_row(Rewards::shipped(), "2x Sovereign Alloy");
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
            rows: vec![None; 7],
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
}
