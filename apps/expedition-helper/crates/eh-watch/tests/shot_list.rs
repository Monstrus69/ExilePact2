//! The list of the owner's screenshots holds together and agrees with where
//! the reader looks: no image is needed, so these run everywhere.

mod common;

use common::{shots, State};
use eh_watch::{ListReader, PanelReader, PixelRect};

fn within(outer: PixelRect, inner: PixelRect) -> bool {
    outer.left <= inner.left
        && outer.top <= inner.top
        && outer.right >= inner.right
        && outer.bottom >= inner.bottom
}

#[test]
fn the_list_of_shots_holds_together() {
    let shots = shots();
    let of = |state: State| shots.iter().filter(|s| s.state == state).count();
    assert_eq!(
        (of(State::Open), of(State::Tome), of(State::Other)),
        (14, 1, 6)
    );
    for shot in &shots {
        let file = &shot.file;
        assert_eq!(shot.panel.is_some(), shot.state == State::Open, "{file}");
        assert_eq!(shot.list.is_some(), shot.state != State::Other, "{file}");
        assert_eq!(shot.rows.is_empty(), shot.state == State::Other, "{file}");
        // The marks are a Remnant's, and each is on a tile of some row.
        let marked = shot.state == State::Open;
        assert_eq!(shot.fixed.is_some(), marked, "{file}");
        assert_eq!(!shot.gold.is_empty(), marked, "{file}");
        let longest = shot.rows.iter().map(|r| r.runes).max().unwrap_or(0);
        assert!(shot.gold.iter().all(|slot| *slot < longest), "{file}");
        for row in &shot.rows {
            assert_eq!(row.runes > 0, row.whole, "{file}: {row:?}");
            // Every row has the fixed rune.
            assert!(!row.whole || shot.fixed.is_none_or(|slot| slot < row.runes));
            assert!(within(shot.list.unwrap(), row.rect), "{file}: {row:?}");
            assert!(row.text.is_some() || !row.whole, "{file}: {row:?}");
        }
        for two in shot.rows.windows(2) {
            assert!(two[0].rect.bottom < two[1].rect.top, "{file}: {two:?}");
        }
    }
}

#[test]
fn what_is_copied_holds_the_list_and_ends_at_the_panel() {
    for shot in shots() {
        let areas = PanelReader.areas(shot.size).expect("a size it can place");
        let Some(list) = shot.list else { continue };
        assert!(within(areas.list, list), "{}: {areas:?}", shot.file);
        let Some(panel) = shot.panel else { continue };
        assert_eq!(areas.list.right, panel.right, "{}", shot.file);
        assert!(within(panel, areas.small), "{}: {areas:?}", shot.file);
        // The tooltip is why the labels give way to the mouse: it stands where
        // they do. It covers nothing the reader looks at.
        if let Some(tooltip) = shot.tooltip {
            assert!(tooltip.left < panel.right + 8 && tooltip.right > panel.right + 8);
            assert!(!tooltip.intersects(&list) && !tooltip.intersects(&areas.small));
        }
    }
}
