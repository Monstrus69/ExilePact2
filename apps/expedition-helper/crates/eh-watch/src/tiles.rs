//! What the reader says of a row's runes: their tiles, the marks on them, and
//! which of them look alike. No rune is named here and no picture of one is
//! kept; a name comes from the app's own data.

/// Whether a tile has a mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mark {
    Yes,
    No,
    /// Neither clearly there nor clearly missing: half drawn, or too faded.
    /// It never counts as either of the two.
    Unsure,
}

/// One rune's tile in a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Tile {
    /// The gold frame around it: this rune is passed on.
    pub gold: Mark,
    /// The blue corners inside it: this rune is the Remnant's fixed one.
    pub blue: Mark,
}

/// What two tiles of one picture look like beside each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Look {
    Alike,
    Different,
    /// Neither clearly alike nor clearly different.
    Unsure,
}

/// A tile of a list: its row in [`crate::List::rows`] and its place in
/// [`crate::Row::tiles`], both from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileAt {
    pub row: usize,
    pub tile: usize,
}

/// How every two tiles of one picture look beside each other. Each pair has its
/// own answer: `a` may look like `b` and `b` like `c` while `a` and `c` do not,
/// and it is not for the reader to settle that.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Looks {
    /// How many tiles stand before each row's first, and all of them at the end.
    before: Vec<usize>,
    /// Each tile with every one before it.
    pairs: Vec<Look>,
}

impl Looks {
    /// For rows with these numbers of tiles, by what `look` says of each two.
    /// The first of the two is always the earlier one.
    pub fn of(tiles: &[usize], mut look: impl FnMut(TileAt, TileAt) -> Look) -> Looks {
        let mut before = vec![0];
        let mut all = Vec::new();
        for (row, count) in tiles.iter().enumerate() {
            all.extend((0..*count).map(|tile| TileAt { row, tile }));
            before.push(all.len());
        }
        let mut pairs = Vec::with_capacity(all.len() * all.len().saturating_sub(1) / 2);
        for (k, b) in all.iter().enumerate() {
            pairs.extend(all[..k].iter().map(|a| look(*a, *b)));
        }
        Looks { before, pairs }
    }

    /// The tile's number among all, `None` for one that is not there.
    fn number(&self, at: TileAt) -> Option<usize> {
        let (first, end) = (self.before.get(at.row)?, self.before.get(at.row + 1)?);
        let number = first.checked_add(at.tile)?;
        (number < *end).then_some(number)
    }

    /// Whether two tiles look alike, in either order. Of a tile that is not
    /// there nothing is known.
    pub fn between(&self, a: TileAt, b: TileAt) -> Look {
        let (Some(a), Some(b)) = (self.number(a), self.number(b)) else {
            return Look::Unsure;
        };
        let (low, high) = (a.min(b), a.max(b));
        match low == high {
            true => Look::Alike,
            false => self.pairs[high * (high - 1) / 2 + low],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pair_of_tiles_has_its_own_answer() {
        let at = |row, tile| TileAt { row, tile };
        // The second row was cut and has none.
        let glyphs = [vec![1, 2, 1], vec![], vec![2, 3]];
        let counts = glyphs.each_ref().map(Vec::len);
        let looks = Looks::of(&counts, |a, b| {
            assert!(a < b);
            match (glyphs[a.row][a.tile], glyphs[b.row][b.tile]) {
                (a, b) if a == b => Look::Alike,
                (1, 3) => Look::Unsure,
                _ => Look::Different,
            }
        });
        for (a, b, look) in [
            (at(0, 0), at(0, 2), Look::Alike),
            (at(0, 1), at(2, 0), Look::Alike),
            (at(0, 0), at(0, 1), Look::Different),
            (at(2, 0), at(2, 1), Look::Different),
            (at(0, 2), at(2, 1), Look::Unsure),
            (at(2, 1), at(2, 1), Look::Alike),
            // Not there.
            (at(0, 3), at(0, 0), Look::Unsure),
            (at(1, 0), at(1, 0), Look::Unsure),
            (at(3, 0), at(0, 0), Look::Unsure),
        ] {
            assert_eq!(looks.between(a, b), look, "{a:?} and {b:?}");
            assert_eq!(looks.between(b, a), look, "{b:?} and {a:?}");
        }
        assert_eq!(
            Looks::default().between(at(0, 0), at(0, 0)),
            Look::Unsure,
            "without tiles"
        );
    }
}
