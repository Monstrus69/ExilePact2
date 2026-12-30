//! Where the labels of a list go (`docs/expedition-helper/ui-design.md`
//! § "Sizes", § "Where a label goes" and § "Rune labels"): in one column right
//! of the game's panel, each level with its row, the note above or below them;
//! all of them or none.
//!
//! **The rune column comes second** ([`rune_column`]). It is placed right of the
//! value labels once these have their places, says less when there is little
//! room, and goes when there is none. Nothing it does moves, sizes or removes a
//! value label.
//!
//! Lengths are given at scale 1 and follow the display's scale. The page draws
//! the boxes as they are, so sizes are rounded up and distances to the nearest
//! pixel.

use eh_watch::PixelRect;

use crate::view::{
    LabelLine, LabelView, Labels, Notch, RuneLabelView, ScreenBox, TagView, TypeSize, RUNE_FORMS,
};

/// From the panel's right edge to the labels'.
const GAP: i32 = 8;
/// How deep a notch stands out into that gap.
const NOTCH: i32 = 6;
/// The two widths, and which words need the second: [`Set::wide`].
const NARROW: i32 = 96;
const WIDE: i32 = 180;
/// A label's height is this and a line's for each line.
const PADDING: i32 = 10;
const LINE: i32 = 18;
/// The least distance between two labels, the same for both type sizes.
const APART: i32 = 4;
/// Between the note and the nearest label, and between the box for a rune that
/// every row passes on and the nearest rune label.
const NOTE_GAP: i32 = 8;
/// From the value labels' right side to the rune labels' left, the same for
/// both type sizes.
const RUNES_GAP: i32 = 4;
/// The one width of the rune labels and the box above them.
const RUNES_WIDE: i32 = 156;

/// The list on the screen, for its labels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Place {
    /// The game's client area, on the screen.
    pub(crate) client: PixelRect,
    pub(crate) scale_percent: u32,
    /// The game's panel, in the client.
    pub(crate) panel: PixelRect,
    /// What the app copies of the client: a label in it would be read as a
    /// change of the list.
    pub(crate) copied: [PixelRect; 2],
    /// The whole rows top to bottom, in the client.
    pub(crate) rows: Vec<PixelRect>,
}

/// One label's words.
#[derive(Debug, Clone)]
pub(crate) struct Words {
    pub(crate) tag: Option<TagView>,
    pub(crate) lines: Vec<LabelLine>,
}

/// The words of a set.
#[derive(Debug, Clone)]
pub(crate) struct Set {
    /// One per row of [`Place::rows`].
    pub(crate) labels: Vec<Words>,
    /// Empty without a note.
    pub(crate) note: Vec<LabelLine>,
    /// A label has words for the wide box; a note always does.
    pub(crate) wide: bool,
    /// `None`: nothing is said of the runes.
    pub(crate) runes: Option<RuneSet>,
}

/// The words of the rune column.
#[derive(Debug, Clone)]
pub(crate) struct RuneSet {
    /// One per row of [`Place::rows`], each in the forms of
    /// [`crate::view::RuneAnswer::label_forms`]; empty: no row has a rune label.
    pub(crate) labels: Vec<[Vec<LabelLine>; RUNE_FORMS]>,
    /// The box for what every row passes on; empty without one.
    pub(crate) every_row: Vec<LabelLine>,
}

/// The lengths of a set on its display.
struct Lengths {
    /// The display's scale.
    scale: f64,
    /// That times the set's own: every length of the small one is 6/7 of the
    /// full one's.
    of_the_set: f64,
}

impl Lengths {
    fn new(scale_percent: u32, type_size: TypeSize) -> Lengths {
        let scale = f64::from(scale_percent) / 100.0;
        let of_the_set = match type_size {
            TypeSize::Full => scale,
            TypeSize::Small => scale * 6.0 / 7.0,
        };
        Lengths { scale, of_the_set }
    }

    fn size(&self, n: i32) -> i32 {
        (f64::from(n) * self.of_the_set - 1e-6).ceil() as i32
    }

    fn distance(&self, n: i32) -> i32 {
        (f64::from(n) * self.of_the_set).round() as i32
    }

    /// One that is the same for both type sizes.
    fn same(&self, n: i32) -> i32 {
        (f64::from(n) * self.scale).round() as i32
    }

    fn height(&self, lines: usize) -> i32 {
        self.size(PADDING + LINE * i32::try_from(lines).unwrap_or(9))
    }

    /// The top and the bottom of a label with so many lines, its middle at its
    /// row's.
    fn beside(&self, row: &PixelRect, lines: usize) -> (i32, i32) {
        let height = self.height(lines);
        let top = (row.top + row.bottom).div_euclid(2) - height / 2;
        (top, top + height)
    }

    /// The same for one label a row, or `None` when two would stand too close.
    fn column(
        &self,
        rows: &[PixelRect],
        lines: impl Iterator<Item = usize>,
    ) -> Option<Vec<(i32, i32)>> {
        let labels = rows.iter().zip(lines);
        let labels: Vec<_> = labels.map(|(row, n)| self.beside(row, n)).collect();
        let apart = |two: &[(i32, i32)]| two[1].0 - two[0].1 >= self.same(APART);
        labels.windows(2).all(apart).then_some(labels)
    }

    /// The places for a box with so many lines beside a column that reaches
    /// from `top` to `bottom`: above it, then below it.
    fn past(&self, (top, bottom): (i32, i32), lines: usize) -> [(i32, i32); 2] {
        let (gap, height) = (self.distance(NOTE_GAP), self.height(lines));
        [
            (top - gap - height, top - gap),
            (bottom + gap, bottom + gap + height),
        ]
    }
}

/// The box around two.
fn around(a: &PixelRect, b: &PixelRect) -> PixelRect {
    PixelRect::new(
        a.left.min(b.left),
        a.top.min(b.top),
        a.right.max(b.right),
        a.bottom.max(b.bottom),
    )
}

impl Place {
    /// Whether a window there is all on the client, and clear of what the app
    /// copies of it.
    fn takes(&self, window: &PixelRect) -> bool {
        window.top >= 0
            && window.bottom <= self.client.height()
            && window.left >= 0
            && window.right <= self.client.width()
            && !self.copied.iter().any(|c| c.intersects(window))
    }
}

/// The set as it stands on the screen, or `None` when a label has no room.
pub(crate) fn place(at: &Place, set: &Set) -> Option<Labels> {
    [TypeSize::Full, TypeSize::Small]
        .into_iter()
        .find_map(|size| place_at(at, set, size))
}

fn place_at(at: &Place, set: &Set, type_size: TypeSize) -> Option<Labels> {
    if at.rows.is_empty() || at.rows.len() != set.labels.len() {
        return None;
    }
    let of = Lengths::new(at.scale_percent, type_size);
    let lines = |words: &Words| words.lines.len() + usize::from(words.tag.is_some());
    let boxes = of.column(&at.rows, set.labels.iter().map(lines))?;

    let (top, bottom) = (boxes[0].0, boxes[boxes.len() - 1].1);
    let note = (!set.note.is_empty())
        .then(|| {
            let inside = |b: &(i32, i32)| b.0 >= 0 && b.1 <= at.client.height();
            let places = of.past((top, bottom), set.note.len());
            places.into_iter().find(inside)
        })
        .flatten();
    let width = of.size(if set.wide || note.is_some() {
        WIDE
    } else {
        NARROW
    });
    let notch = of.distance(NOTCH);
    let left = at.panel.right + of.distance(GAP) - notch;
    let values = PixelRect::new(
        left,
        note.map_or(top, |n| n.0.min(top)),
        left + notch + width,
        note.map_or(bottom, |n| n.1.max(bottom)),
    );
    if !at.takes(&values) {
        return None;
    }
    let runes = match &set.runes {
        Some(runes) => rune_column(at, &of, runes, &values),
        None => Vec::new(),
    };
    let window = runes.iter().fold(values, |w, (b, _)| around(&w, b));

    let length = |n: i32| u32::try_from(n).unwrap_or(0);
    let item = |(top, bottom): (i32, i32), row: bool| LabelView {
        left: length(notch),
        top: length(top - window.top),
        width: length(width),
        height: length(bottom - top),
        notch: row.then(|| Notch {
            depth: length(notch),
            at: length((bottom - top) / 2),
        }),
        tag: None,
        lines: Vec::new(),
    };
    let mut items: Vec<LabelView> = boxes
        .iter()
        .zip(&set.labels)
        .map(|(b, words)| LabelView {
            tag: words.tag.clone(),
            lines: words.lines.clone(),
            ..item(*b, true)
        })
        .collect();
    if let Some(b) = note {
        let note = LabelView {
            lines: set.note.clone(),
            ..item(b, false)
        };
        items.insert(if b.0 < top { 0 } else { items.len() }, note);
    }
    let runes = runes.into_iter().map(|(b, lines)| RuneLabelView {
        left: length(b.left - window.left),
        top: length(b.top - window.top),
        width: length(b.width()),
        height: length(b.height()),
        lines: lines.to_vec(),
    });
    Some(Labels {
        scale_percent: at.scale_percent,
        type_size,
        window: ScreenBox {
            left: at.client.left + window.left,
            top: at.client.top + window.top,
            width: length(window.width()),
            height: length(window.height()),
        },
        items,
        runes: runes.collect(),
    })
}

/// The boxes of the rune column in the client, top to bottom, with their words;
/// none without room. `values` is the box around the value labels and their
/// note, which the window holds, too.
fn rune_column<'a>(
    at: &Place,
    of: &Lengths,
    runes: &'a RuneSet,
    values: &PixelRect,
) -> Vec<(PixelRect, &'a [LabelLine])> {
    let left = values.right + of.same(RUNES_GAP);
    let right = left + of.size(RUNES_WIDE);
    let on_the_client = |(top, bottom): (i32, i32)| PixelRect::new(left, top, right, bottom);
    let fits = |b: &(i32, i32)| at.takes(&around(values, &on_the_client(*b)));

    // The fullest form that fits, for the whole column. Without rune labels
    // that is an empty column, beside which the box stands alone.
    let column = (0..RUNE_FORMS).find_map(|form| {
        let words: Vec<&[LabelLine]> = runes.labels.iter().map(|w| w[form].as_slice()).collect();
        let boxes = of.column(&at.rows, words.iter().map(|lines| lines.len()))?;
        let labels: Vec<_> = boxes.into_iter().zip(words).collect();
        labels.iter().all(|(b, _)| fits(b)).then_some(labels)
    });
    let Some(mut column) = column else {
        return Vec::new();
    };
    if !runes.every_row.is_empty() {
        // Beside the outermost labels, or where ones of one line would stand.
        let alone = |row: usize| of.beside(&at.rows[row], 1);
        let top = column.first().map_or_else(|| alone(0), |(b, _)| *b).0;
        let last = at.rows.len() - 1;
        let bottom = column.last().map_or_else(|| alone(last), |(b, _)| *b).1;
        let places = of.past((top, bottom), runes.every_row.len());
        if let Some(place) = places.into_iter().find(fits) {
            let first = if place.0 < top { 0 } else { column.len() };
            column.insert(first, (place, runes.every_row.as_slice()));
        }
    }
    let on_the_client = |(b, words)| (on_the_client(b), words);
    column.into_iter().map(on_the_client).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{every_row_lines, note_lines, NoValue, RowAnswer, RuneAnswer, Tag};
    use eh_core::{Rune, Runes};

    /// The game's panel in a 2560x1440 client, as measured there.
    const PANEL: PixelRect = PixelRect::new(0, 44, 794, 1039);

    /// Rows of one line with their middles there, in such a client at the
    /// screen's corner. In a list at its start the first one's is at 229, and
    /// the next 63 on.
    fn rows(middles: &[i32]) -> Place {
        let row = |m: &i32| PixelRect::new(68, m - 26, 723, m + 26);
        Place {
            client: PixelRect::new(0, 0, 2560, 1440),
            scale_percent: 100,
            panel: PANEL,
            copied: [
                PixelRect::new(388, 82, 768, 162),
                PixelRect::new(52, 190, 794, 926),
            ],
            rows: middles.iter().map(row).collect(),
        }
    }

    fn value(amount: &str, tag: Option<Tag>) -> Words {
        Words {
            tag: tag.map(Tag::view),
            lines: RowAnswer::Value {
                amount,
                few_trades: false,
            }
            .label_lines(),
        }
    }

    fn two_lines() -> Words {
        Words {
            tag: None,
            lines: RowAnswer::NoValue(NoValue::DependsOnTheItem).label_lines(),
        }
    }

    fn set(labels: Vec<Words>, note: &[&str], wide: bool) -> Set {
        Set {
            labels,
            note: note_lines(note),
            wide,
            runes: None,
        }
    }

    fn rune(name: &str) -> &'static Rune {
        Runes::shipped().rune(name).expect("a rune")
    }

    /// Rows that pass on these, a name or more each, and the box for what every
    /// row passes on.
    fn runes(rows: &[&str], every_row: &[&str]) -> RuneSet {
        let named = |names: &&str| RuneAnswer::Runes(names.split(' ').map(rune).collect());
        let every_row: Vec<&Rune> = every_row.iter().map(|name| rune(name)).collect();
        RuneSet {
            labels: rows.iter().map(|r| named(r).label_forms()).collect(),
            every_row: every_row_lines(&every_row),
        }
    }

    /// Every rune label's box as in [`boxes`], and its words.
    fn column(labels: &Labels) -> Vec<((u32, u32, u32, u32), String)> {
        let text = |l: &LabelLine| l.parts.iter().map(|p| p.text.as_str()).collect::<String>();
        let of = |r: &RuneLabelView| {
            let words: Vec<String> = r.lines.iter().map(text).collect();
            ((r.left, r.top, r.width, r.height), words.join(" / "))
        };
        labels.runes.iter().map(of).collect()
    }

    /// Left, top, width and height of every item.
    fn boxes(labels: &Labels) -> Vec<(u32, u32, u32, u32)> {
        let of = |i: &LabelView| (i.left, i.top, i.width, i.height);
        labels.items.iter().map(of).collect()
    }

    fn window(labels: &Labels) -> (i32, i32, u32, u32) {
        let w = labels.window;
        (w.left, w.top, w.width, w.height)
    }

    /// The numbers of `fixtures/views/labels-best.json`.
    #[test]
    fn a_label_is_level_with_its_row_and_right_of_the_panel() {
        let at = rows(&[229, 292, 355, 418]);
        let words = vec![
            value("9 Exalted", None),
            value("10 Divine", Some(Tag::Best)),
            value("45 Exalted", None),
            value("0.4 Exalted", None),
        ];
        let l = place(&at, &set(words, &[], false)).unwrap();
        assert_eq!((l.type_size, l.scale_percent), (TypeSize::Full, 100));
        assert_eq!(window(&l), (796, 215, 102, 217));
        assert_eq!(
            boxes(&l),
            [
                (6, 0, 96, 28),
                (6, 54, 96, 46),
                (6, 126, 96, 28),
                (6, 189, 96, 28)
            ]
        );
        for (item, at) in l.items.iter().zip([14, 23, 14, 14]) {
            assert_eq!(item.notch, Some(Notch { depth: 6, at }));
        }
        // The window follows the game's.
        let mut moved = at.clone();
        moved.client = PixelRect::new(-2560, 30, 0, 1470);
        let words = vec![value("9 Exalted", None); 4];
        let l = place(&moved, &set(words, &[], false)).unwrap();
        assert_eq!((l.window.left, l.window.top), (-1764, 245));
    }

    #[test]
    fn the_note_stands_above_the_labels_or_below_them_or_not_at_all() {
        let words = || vec![value("9 Exalted", None), value("1.25 Divine", None)];
        let note = |place: Option<Labels>| {
            let l = place.unwrap();
            let k = l.items.iter().position(|i| i.notch.is_none());
            (k, boxes(&l), window(&l))
        };
        // Above, 8 px clear, and the set is wide with it.
        let l = place(&rows(&[250, 313]), &set(words(), &["one"], false));
        assert_eq!(
            note(l),
            (
                Some(0),
                vec![(6, 0, 180, 28), (6, 36, 180, 28), (6, 99, 180, 28)],
                (796, 200, 186, 127)
            )
        );
        // No room above: below the last.
        let mut high = rows(&[30, 93]);
        high.copied = [PixelRect::new(0, 0, 9, 9); 2];
        let l = place(&high, &set(words(), &["one", "two"], false));
        assert_eq!(
            note(l),
            (
                Some(2),
                vec![(6, 0, 180, 28), (6, 63, 180, 28), (6, 99, 180, 46)],
                (796, 16, 186, 145)
            )
        );
        // For neither: left out, and the labels are narrow again.
        high.client.bottom = 140;
        let l = place(&high, &set(words(), &["one", "two"], false));
        assert_eq!(
            note(l),
            (
                None,
                vec![(6, 0, 96, 28), (6, 63, 96, 28)],
                (796, 16, 102, 91)
            )
        );
    }

    /// The design's numbers: neighbours of two lines need 50 px from row to
    /// row at full size, 44 in the small set.
    #[test]
    fn rows_too_close_together_get_the_small_set_or_none() {
        let tied = value("10 Divine", Some(Tag::EqualBest));
        let words = vec![value("9 Exalted", None), tied.clone(), tied];
        let l = place(&rows(&[250, 295, 340]), &set(words, &[], true)).unwrap();
        assert_eq!(l.type_size, TypeSize::Small);
        assert_eq!(
            boxes(&l),
            [(5, 0, 155, 24), (5, 37, 155, 40), (5, 82, 155, 40)]
        );
        assert_eq!(l.items[1].notch, Some(Notch { depth: 5, at: 20 }));
        assert_eq!((l.window.left, l.window.width), (796, 160));

        let two = |apart: i32, scale_percent: u32| {
            let at = Place {
                scale_percent,
                ..rows(&[250, 250 + apart])
            };
            place(&at, &set(vec![two_lines(); 2], &[], true)).map(|l| l.type_size)
        };
        assert_eq!(two(50, 100), Some(TypeSize::Full));
        assert_eq!(two(49, 100), Some(TypeSize::Small));
        assert_eq!(two(44, 100), Some(TypeSize::Small));
        assert_eq!(two(43, 100), None);
        // The game at 1920x1080, where rows of one line are 47 px apart
        // (measured).
        assert_eq!(two(47, 100), Some(TypeSize::Small));
        assert_eq!(two(47, 125), None);
    }

    #[test]
    fn lengths_follow_the_displays_scale() {
        let at = Place {
            scale_percent: 125,
            ..rows(&[250, 350])
        };
        let words = vec![value("9 Exalted", None), two_lines()];
        let l = place(&at, &set(words, &["one"], true)).unwrap();
        assert_eq!((l.scale_percent, l.type_size), (125, TypeSize::Full));
        // 180, 28 and 46 px, the notch's 6 and the gaps' 8, by 1.25.
        assert_eq!(l.items[1].width, 225);
        assert_eq!((l.items[1].height, l.items[2].height), (35, 58));
        assert_eq!(l.items[1].notch, Some(Notch { depth: 8, at: 17 }));
        assert_eq!(l.items[1].top - l.items[0].top, 35 + 10);
        assert_eq!(l.window.left, 794 + 10 - 8);
    }

    #[test]
    fn a_rune_label_is_level_with_its_row_and_right_of_its_value() {
        let at = rows(&[229, 292, 355]);
        let words = vec![
            value("9 Exalted", None),
            value("10 Divine", Some(Tag::Best)),
            value("0.4 Exalted", None),
        ];
        let mut set = set(words, &[], false);
        set.runes = Some(runes(&["Power", "Tidal", "Moon Fire"], &[]));
        let l = place(&at, &set).unwrap();
        // 96 px of value label from 6 on, 4 between, 156 of rune label.
        let expected = [
            ((106, 0, 156, 46), "Power / take it"),
            ((106, 72, 156, 28), "Tidal"),
            ((106, 126, 156, 46), "Moon: risky / Fire"),
        ];
        assert_eq!(column(&l), expected.map(|(b, w)| (b, w.to_string())));
        // The window holds both columns, and starts with the higher of the two.
        assert_eq!(window(&l), (796, 206, 262, 172));
        assert_eq!(boxes(&l)[0], (6, 9, 96, 28));

        // Beside wide ones, on a display at 125 %.
        set.wide = true;
        let at = Place {
            scale_percent: 125,
            ..rows(&[250, 350, 450])
        };
        let l = place(&at, &set).unwrap();
        assert_eq!(column(&l)[0].0, (8 + 225 + 5, 0, 195, 58));
    }

    /// With what little room there is the column says less, then goes, all of
    /// it at once.
    #[test]
    fn the_rune_column_goes_before_a_value_label_does() {
        let one = || vec![value("9 Exalted", None); 3];
        let with = |at: &Place, words: Vec<Words>, passing_on: &[&str]| {
            let mut set = set(words, &[], false);
            set.runes = Some(runes(passing_on, &[]));
            let l = place(at, &set).expect("the value labels have room");
            assert_eq!(l.items.len(), 3);
            let words = column(&l).into_iter().map(|(_, words)| words);
            (l.type_size, words.collect::<Vec<String>>())
        };
        let apart = |px: i32| rows(&[250, 250 + px, 250 + 2 * px]);
        let single = ["Protective", "Power", "Tidal"];
        let full = ["Protective / avoid if ranged", "Power / take it", "Tidal"];
        let short = ["Protective: not if ranged", "Power: take it", "Tidal"];
        assert_eq!(with(&apart(50), one(), &single).1, full);
        assert_eq!(with(&apart(49), one(), &single).1, short);
        // One row of two runes: where two lines have no room it says so, and
        // the others keep their words.
        let two = ["Protective", "Power Moon", "Tidal"];
        let lines = [
            "Protective: not if ranged",
            "Power: take it / Moon: risky",
            "Tidal",
        ];
        assert_eq!(with(&apart(49), one(), &two).1, lines);
        let double = ["Protective Fire", "Power Moon", "Tidal"];
        assert_eq!(
            with(&apart(49), one(), &double).1,
            ["2 runes: see the app", "2 runes: see the app", "Tidal"]
        );
        // The game at 1920x1080: the full words fit in the 12 px set, which the
        // values decide on alone.
        let small = with(&apart(47), vec![two_lines(); 3], &single);
        assert_eq!(small, (TypeSize::Small, full.map(str::to_string).to_vec()));
        let large = with(&apart(47), one(), &single);
        assert_eq!(large, (TypeSize::Full, short.map(str::to_string).to_vec()));

        // The client ends right of the panel: 104 px for the value labels, 4
        // between and 156 for the runes.
        let room = |px: i32| Place {
            client: PixelRect::new(0, 0, 794 + px, 1440),
            ..apart(63)
        };
        assert_eq!(with(&room(264), one(), &single).1, full);
        let gone = (TypeSize::Full, Vec::new());
        assert_eq!(with(&room(263), one(), &single), gone);
        assert_eq!(with(&room(104), one(), &single), gone);

        // A label of two lines would leave the client at its edge, one of one
        // line does not.
        let edge = rows(&[15, 78, 141]);
        let mut edge = Place {
            copied: [PixelRect::new(0, 0, 9, 9); 2],
            ..edge
        };
        assert_eq!(with(&edge, one(), &single).1, short);
        edge.rows.iter_mut().for_each(|r| {
            r.top += 8;
            r.bottom += 8;
        });
        assert_eq!(with(&edge, one(), &single).1, full);
    }

    #[test]
    fn the_box_for_every_row_stands_above_the_column_or_below_it_or_not_at_all() {
        let with = |at: &Place, passing_on: &[&str], note: &[&str]| {
            let mut set = set(vec![value("9 Exalted", None); 2], note, false);
            set.runes = Some(runes(passing_on, &["Cyclonic"]));
            let l = place(at, &set).unwrap();
            let on_the_client = |((_, top, _, height), words): ((u32, u32, u32, u32), String)| {
                (l.window.top + top as i32, height, words)
            };
            let runes: Vec<_> = column(&l).into_iter().map(on_the_client).collect();
            (runes, boxes(&l).len())
        };
        let said = "Every row passes on / Cyclonic".to_string();
        let mut at = rows(&[250, 313]);
        let above = (250 - 23 - 8 - 46, 46, said.clone());
        let (labels, _) = with(&at, &["Power", "Tidal"], &[]);
        assert_eq!((labels.len(), &labels[0]), (3, &above));
        // Beside a note, which has a place of its own.
        let (labels, values) = with(&at, &["Power", "Tidal"], &["one"]);
        assert_eq!((labels.len(), &labels[0], values), (3, &above, 3));
        // Alone, it stands above where a label of one line would be.
        let (labels, _) = with(&at, &[], &[]);
        assert_eq!(labels, [(250 - 14 - 8 - 46, 46, said.clone())]);

        // Without room above, below the last one.
        at.rows = rows(&[40, 103]).rows;
        at.copied = [PixelRect::new(0, 0, 9, 9); 2];
        let (labels, _) = with(&at, &["Power", "Tidal"], &[]);
        assert_eq!(labels[2], (103 + 14 + 8, 46, said.clone()));
        assert_eq!(with(&at, &[], &[]).0, [(103 + 14 + 8, 46, said)]);
        // With room for neither the column stands without it.
        at.client.bottom = 160;
        let (labels, _) = with(&at, &["Power", "Tidal"], &[]);
        assert_eq!(labels.len(), 2);
        assert_eq!(with(&at, &[], &[]).0, []);
    }

    /// Box by box and word by word, on the screen, wherever a set stands and
    /// whatever its rows pass on.
    #[test]
    fn the_value_labels_are_the_same_with_runes_and_without() {
        let words = [
            vec![value("9 Exalted", None); 3],
            vec![
                value("9 Exalted", None),
                value("10 Divine", Some(Tag::Best)),
                two_lines(),
            ],
            vec![two_lines(); 3],
        ];
        let notes: [&[&str]; 3] = [&[], &["one"], &["one", "two", "three"]];
        let columns = [
            runes(&["Power", "Protective", "Tidal"], &[]),
            runes(&["Power Bloodletting", "Moon Toxic", "Bond Life"], &[]),
            runes(&["Power Moon Fire", "Tidal", "Sky"], &["Protective"]),
            runes(&[], &["Cyclonic"]),
        ];
        // What of a view the player sees, wherever its window starts.
        let on_the_screen = |l: &Labels| {
            let place = |i: &LabelView| {
                (
                    l.window.left + i.left as i32,
                    l.window.top + i.top as i32,
                    (i.width, i.height),
                    i.notch,
                    i.tag.clone(),
                    i.lines.clone(),
                )
            };
            let items: Vec<_> = l.items.iter().map(place).collect();
            (l.type_size, l.scale_percent, items)
        };
        let (mut same, mut absent, mut with_runes) = (0, 0, 0);
        for first in [20, 60, 250, 1300] {
            for apart in (40..=64).step_by(3) {
                for right in [890, 905, 1000, 1060, 1200, 2560] {
                    for scale_percent in [100, 125, 150] {
                        let at = Place {
                            client: PixelRect::new(0, 0, right, 1440),
                            scale_percent,
                            copied: [PixelRect::new(0, 0, 794, 9); 2],
                            ..rows(&[first, first + apart, first + 2 * apart])
                        };
                        for (words, note) in words.iter().zip(notes) {
                            let mut set = set(words.clone(), note, !note.is_empty());
                            let without = place(&at, &set);
                            for column in &columns {
                                set.runes = Some(column.clone());
                                let with = place(&at, &set);
                                let seen = with.as_ref().map(on_the_screen);
                                assert_eq!(seen, without.as_ref().map(on_the_screen));
                                match with {
                                    None => absent += 1,
                                    Some(l) if l.runes.is_empty() => same += 1,
                                    Some(_) => with_runes += 1,
                                }
                            }
                        }
                    }
                }
            }
        }
        // The control: every one of the three came about.
        assert!(same > 100 && absent > 100 && with_runes > 100);
    }

    #[test]
    fn a_label_never_leaves_the_client_or_stands_where_the_app_reads() {
        let at = rows(&[250, 313]);
        let words = || set(vec![value("9 Exalted", None); 2], &[], false);
        assert!(place(&at, &words()).is_some(), "the control");
        // Right of the panel there are 104 px, or 90 for the small set.
        let narrow = |right| Place {
            client: PixelRect::new(0, 0, right, 1440),
            ..at.clone()
        };
        let room = |px| place(&narrow(794 + px), &words()).map(|l| l.type_size);
        assert_eq!(room(104), Some(TypeSize::Full));
        assert_eq!(room(103), Some(TypeSize::Small));
        assert_eq!(room(90), Some(TypeSize::Small));
        assert_eq!(room(89), None);
        // A row at the client's very edge.
        assert!(place(&rows(&[8, 200]), &words()).is_none());
        assert!(place(&rows(&[200, 1435]), &words()).is_none());
        // The copied area reaches past the panel.
        let mut wide = at.clone();
        wide.copied[1].right = 806;
        assert!(place(&wide, &words()).is_none());
        // Nothing to label.
        assert!(place(&rows(&[]), &set(vec![], &["one"], false)).is_none());
    }
}
