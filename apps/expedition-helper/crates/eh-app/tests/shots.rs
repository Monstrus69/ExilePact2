//! Where the labels stand in the owner's screenshots, by the boxes written down
//! of them (`eh-watch`'s `tests/shots.txt`): the app is given each shot's list
//! and never the picture, so this runs everywhere.

mod common;
#[path = "../../eh-watch/tests/common/mod.rs"]
mod shot_list;

use common::{failing, feed, lock, market, ok, prices_on, Game, Reply, NOW};
use eh_app::eh_watch::{List, ListRead, Looks, PixelRect, Row, Unseen};
use eh_app::view::{LabelView, Labels};
use eh_app::AskError;
use shot_list::{shots, Shot, State};

const LEAGUE: &str = "Conquerors of Wraeclast";

/// What the reader finds in a shot. `every_whole_row_reads_to_its_transcription`
/// and the tests beside it hold the reader to that.
fn list(shot: &Shot) -> ListRead {
    let unseen = |yes| if yes { Unseen::Yes } else { Unseen::No };
    ListRead::List(List {
        panel: shot.panel.unwrap(),
        list: shot.list.unwrap(),
        rows: shot
            .rows
            .iter()
            .map(|r| Row {
                rect: r.rect,
                whole: r.whole,
                text: r.text.clone().filter(|_| r.whole),
                tiles: vec![],
            })
            .collect(),
        looks: Looks::default(),
        odd: vec![],
        above: unseen(shot.hidden.0),
        below: unseen(shot.hidden.1),
    })
}

/// The five answers that give a list's labels their different sizes; `None`
/// while the request is out.
fn answers() -> [(&'static str, Option<Reply>); 5] {
    let rewards = [
        ("Swift Alloy", 100, 900),
        ("Cyclonic Alloy", 100, 1_300),
        ("Orb of Alchemy", 1000, 400),
        ("Expansive Alloy", 100, 700),
        ("Protective Alloy", 100, 800),
        ("Adaptive Alloy", 100, 2_000),
        ("Runic Alloy", 100, 2_250),
        ("The Runefather's Alloy", 100, 4_100),
        ("The Runebinder's Alloy", 100, 4_200),
        ("Transcendent Alloy", 100, 4_300),
        ("Celestial Alloy", 100, 4_400),
        ("Sovereign Alloy", 100, 4_500),
        ("Mystic Alloy", 100, 9_000),
        ("Prismatic Alloy", 100, 3_000),
    ];
    let of = |some: &[(&str, u64, u64)]| {
        let markets = some
            .iter()
            .map(|(name, n, paid)| market(LEAGUE, name, *n, *paid));
        Some(ok(&feed(markets.collect())))
    };
    // Every second one, and by few trades.
    let some: Vec<_> = rewards
        .iter()
        .step_by(2)
        .map(|r| (r.0, 2, r.2 / 50))
        .collect();
    [
        ("every row has a price", of(&rewards)),
        ("some rows have one", of(&some)),
        ("no row has one", of(&[("Divine Orb", 100, 40_000)])),
        (
            "the request failed",
            Some(Err(AskError::NoAnswer("a test".to_string()))),
        ),
        ("the request is out", None),
    ]
}

/// The app with this answer and the list of a shot open, `scale` per cent.
fn game(shot: &Shot, scale: u32, answer: &Option<Reply>) -> Game {
    let mut game = Game::before_the_prices(NOW, prices_on());
    if let Some(answer) = answer {
        game.rig.reply(answer.clone());
        game.rig.settled();
    }
    let (width, height) = (shot.size.width as i32, shot.size.height as i32);
    // Not at the screen's corner, as on a second display.
    game.real_client(PixelRect::new(-width, 40, 0, 40 + height));
    game.world().scale = Ok(scale);
    game.settle_on(list(shot));
    game
}

/// A label with its notch, or the note, in the client's pixels.
fn place(labels: &Labels, item: &LabelView, shot: &Shot) -> PixelRect {
    let px = |n: u32| i32::try_from(n).unwrap();
    let left = labels.window.left + shot.size.width as i32 + px(item.left);
    let top = labels.window.top - 40 + px(item.top);
    PixelRect::new(
        left - px(item.notch.map_or(0, |n| n.depth)),
        top,
        left + px(item.width),
        top + px(item.height),
    )
}

/// What of the list a box covers. A row's runes and its name are in its box.
fn covers(shot: &Shot, at: PixelRect) -> Vec<String> {
    let rows = shot.rows.iter().enumerate();
    let mut found: Vec<String> = rows
        .filter(|(_, r)| at.intersects(&r.rect))
        .map(|(k, _)| format!("row {}", k + 1))
        .collect();
    let list = shot.list.unwrap();
    let rows_end = shot.rows[0].rect.right;
    let scrollbar = PixelRect::new(rows_end, list.top, list.right, list.bottom);
    if at.intersects(&scrollbar) {
        found.push("the scrollbar".to_string());
    }
    if at.intersects(&shot.panel.unwrap()) {
        found.push("the panel".to_string());
    }
    found
}

#[test]
fn no_label_covers_the_list_in_any_shot() {
    let open: Vec<Shot> = shots()
        .into_iter()
        .filter(|s| s.state == State::Open)
        .collect();
    assert_eq!(open.len(), 14);
    let (mut without_room, mut checked) = (Vec::new(), 0);
    for shot in &open {
        for scale in [100, 125] {
            for (what, answer) in answers() {
                let case = format!("{} at {scale} %, {what}", shot.file);
                let game = game(shot, scale, &answer);
                let Some(labels) = game.view().labels else {
                    let said = game.status();
                    assert!(said.starts_with("No room for the labels"), "{case}: {said}");
                    without_room.push(case);
                    continue;
                };
                assert!(game.up(), "{case}");
                assert_eq!(labels.scale_percent, scale, "{case}");

                // One label for each whole row, its tip at that row's middle.
                let whole = shot.rows.iter().filter(|r| r.whole);
                let labelled = labels.items.iter().filter(|i| i.notch.is_some());
                assert_eq!(whole.clone().count(), labelled.clone().count(), "{case}");
                for (row, item) in whole.zip(labelled) {
                    let tip = place(&labels, item, shot).top + item.notch.unwrap().at as i32;
                    let middle = (row.rect.top + row.rect.bottom) / 2;
                    assert_eq!(tip, middle, "{case}: {row:?}");
                }
                // Nothing over the list, and all of it on the client.
                for item in &labels.items {
                    let at = place(&labels, item, shot);
                    assert_eq!(covers(shot, at), Vec::<String>::new(), "{case}: {at:?}");
                    let (width, height) = (shot.size.width as i32, shot.size.height as i32);
                    assert!(
                        at.top >= 0 && at.bottom <= height && at.right <= width,
                        "{case}: {at:?}"
                    );
                    checked += 1;
                }
            }
        }
    }
    // Rows 47 px apart have no room for neighbours of two lines at 125 %; the
    // app then shows none, and says so.
    assert_eq!(
        without_room,
        [
            "windowed.png at 125 %, some rows have one",
            "windowed.png at 125 %, no row has one"
        ]
    );
    assert!(checked > 500, "{checked}");

    // The control: a label that stood where it should not would be seen.
    let shot = open.iter().find(|s| s.file == "many-rows-top.png").unwrap();
    let on = |left: i32| covers(shot, PixelRect::new(left, 210, left + 96, 238));
    assert_eq!(on(796), Vec::<String>::new());
    assert_eq!(on(780), ["the panel"]);
    assert_eq!(on(740), ["the scrollbar", "the panel"]);
    assert_eq!(on(700), ["row 1", "the scrollbar", "the panel"]);
}

/// The tooltip of the row under the mouse stands where the labels do.
#[test]
fn no_label_and_no_note_with_the_pointer_on_the_hovered_row() {
    let shots = shots();
    let shot = shots.iter().find(|s| s.file == "hovered.png").unwrap();
    let tooltip = shot.tooltip.unwrap();
    let middle = |r: &PixelRect| (r.top + r.bottom) / 2;
    // The tooltip starts above its row and reaches below it: the one row whose
    // middle is nearest to the tooltip's.
    let rows = shot.rows.iter().map(|r| r.rect);
    let hovered = rows
        .min_by_key(|r| (middle(r) - middle(&tooltip)).abs())
        .unwrap();
    for scale in [100, 125] {
        for (what, answer) in answers() {
            let mut game = game(shot, scale, &answer);
            // The control: they are there, and the tooltip would lie under them.
            let labels = game.view().labels.expect(what);
            let under = |i: &&LabelView| place(&labels, i, shot).intersects(&tooltip);
            assert!(labels.items.iter().filter(under).count() >= 3, "{what}");

            let on_the_row = (
                hovered.right - 200 - shot.size.width as i32,
                middle(&hovered) + 40,
            );
            game.world().pointer = Ok(on_the_row);
            game.tick();
            assert!(!game.up(), "{what} at {scale} %");
            assert_eq!(*lock(&game.rig.shell.window), None, "{what} at {scale} %");
            // Nor at the looks after it, and nor when the pointer cannot be told.
            game.look();
            game.look();
            assert!(!game.up(), "{what} at {scale} %");
            game.world().pointer = failing("GetCursorPos");
            game.look();
            assert!(!game.up(), "{what} at {scale} %");
        }
    }
}
