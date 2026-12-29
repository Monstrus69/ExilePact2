//! Where the labels of a list go (`docs/expedition-helper/ui-design.md`
//! § "Sizes" and § "Where a label goes"): in one column right of the game's
//! panel, each level with its row, the note above or below them; all of them
//! or none.
//!
//! Lengths are given at scale 1 and follow the display's scale. The page draws
//! the boxes as they are, so sizes are rounded up and distances to the nearest
//! pixel.

use eh_watch::PixelRect;

use crate::view::{LabelLine, LabelView, Labels, Notch, ScreenBox, TagView, TypeSize};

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
/// Between the note and the nearest label.
const NOTE_GAP: i32 = 8;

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
    // Every length of the small set is 6/7 of the full one's.
    let scale = f64::from(at.scale_percent) / 100.0;
    let of_the_set = match type_size {
        TypeSize::Full => scale,
        TypeSize::Small => scale * 6.0 / 7.0,
    };
    let size = |n: i32| (f64::from(n) * of_the_set - 1e-6).ceil() as i32;
    let distance = |n: i32| (f64::from(n) * of_the_set).round() as i32;
    let height = |lines: usize| size(PADDING + LINE * i32::try_from(lines).unwrap_or(9));

    let mut boxes: Vec<(i32, i32)> = Vec::new();
    for (row, words) in at.rows.iter().zip(&set.labels) {
        let height = height(words.lines.len() + usize::from(words.tag.is_some()));
        let top = (row.top + row.bottom).div_euclid(2) - height / 2;
        boxes.push((top, top + height));
    }
    let apart = (f64::from(APART) * scale).round() as i32;
    if boxes.windows(2).any(|two| two[1].0 - two[0].1 < apart) {
        return None;
    }

    let (top, bottom) = (boxes[0].0, boxes[boxes.len() - 1].1);
    let note = (!set.note.is_empty())
        .then(|| {
            let (gap, height) = (distance(NOTE_GAP), height(set.note.len()));
            let above = (top - gap - height, top - gap);
            let below = (bottom + gap, bottom + gap + height);
            let inside = |b: &(i32, i32)| b.0 >= 0 && b.1 <= at.client.height();
            [above, below].into_iter().find(inside)
        })
        .flatten();
    let width = size(if set.wide || note.is_some() {
        WIDE
    } else {
        NARROW
    });
    let notch = distance(NOTCH);
    let left = at.panel.right + distance(GAP) - notch;
    let window = PixelRect::new(
        left,
        note.map_or(top, |n| n.0.min(top)),
        left + notch + width,
        note.map_or(bottom, |n| n.1.max(bottom)),
    );
    let in_the_client = window.top >= 0
        && window.bottom <= at.client.height()
        && window.left >= 0
        && window.right <= at.client.width();
    if !in_the_client || at.copied.iter().any(|c| c.intersects(&window)) {
        return None;
    }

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
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{note_lines, NoValue, RowAnswer, Tag};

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
        }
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
