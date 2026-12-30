//! Where the labels stand in the owner's screenshots, by the boxes written down
//! of them (`eh-watch`'s `tests/shots.txt`): the app is given each shot's list
//! and never the picture, so this runs everywhere.

mod common;
#[path = "../../eh-watch/tests/common/mod.rs"]
mod shot_list;

use common::{failing, feed, lock, market, ok, prices_on, Game, Reply, NOW};
use eh_app::eh_core::{read_row, Rewards};
use eh_app::eh_watch::{List, ListRead, Looks, Mark, PixelRect, Row, Tile, Unseen};
use eh_app::view::{LabelLine, LabelView, Labels, Notch, TagView, TypeSize};
use eh_app::AskError;
use shot_list::{shots, Shot, State};

const LEAGUE: &str = "Conquerors of Wraeclast";

/// What the reader finds in a shot. `every_whole_row_reads_to_its_transcription`,
/// `every_mark_in_the_shots_is_where_the_list_file_says` and the tests beside
/// them hold the reader to that. Which glyphs look alike the list file does not
/// say, so here none contradicts a name.
fn list(shot: &Shot) -> ListRead {
    let mark = |there| if there { Mark::Yes } else { Mark::No };
    let tile = |(gold, blue)| Tile {
        gold: mark(gold),
        blue: mark(blue),
    };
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
                tiles: shot.marks(r).into_iter().map(tile).collect(),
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
    game_with(shot, scale, answer, list(shot))
}

fn game_with(shot: &Shot, scale: u32, answer: &Option<Reply>, read: ListRead) -> Game {
    let mut game = Game::before_the_prices(NOW, prices_on());
    if let Some(answer) = answer {
        game.rig.reply(answer.clone());
        game.rig.settled();
    }
    let (width, height) = (shot.size.width as i32, shot.size.height as i32);
    // Not at the screen's corner, as on a second display.
    game.real_client(PixelRect::new(-width, 40, 0, 40 + height));
    game.world().scale = Ok(scale);
    game.settle_on(read);
    game
}

/// A rune label in the client's pixels.
fn rune_places(labels: &Labels, shot: &Shot) -> Vec<PixelRect> {
    let rune = |r: &eh_app::view::RuneLabelView| {
        let as_a_label = LabelView {
            left: r.left,
            top: r.top,
            width: r.width,
            height: r.height,
            notch: None,
            tag: None,
            lines: vec![],
        };
        place(labels, &as_a_label, shot)
    };
    labels.runes.iter().map(rune).collect()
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
    let (mut without_runes, mut rune_labels) = (Vec::new(), 0);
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
                // Nothing over the list, and all of it on the client; the rune
                // labels right of the others and clear of each other.
                let runes = rune_places(&labels, shot);
                let values_end = place(&labels, &labels.items[0], shot).right;
                for two in runes.windows(2) {
                    assert!(two[1].top - two[0].bottom >= 4, "{case}: {two:?}");
                }
                for at in &runes {
                    let gap = at.left - values_end;
                    assert_eq!(gap, if scale == 100 { 4 } else { 5 }, "{case}");
                    rune_labels += 1;
                }
                if runes.is_empty() {
                    without_runes.push(case.clone());
                }
                let values = labels.items.iter().map(|i| place(&labels, i, shot));
                for at in values.chain(runes) {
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
    // Every one of these lists passes on a rune, and wherever the value labels
    // have room the runes have, too.
    assert_eq!(without_runes, Vec::<String>::new());
    assert!(rune_labels > 800, "{rune_labels}");

    // The control: a label that stood where it should not would be seen.
    let shot = open.iter().find(|s| s.file == "many-rows-top.png").unwrap();
    let on = |left: i32| covers(shot, PixelRect::new(left, 210, left + 96, 238));
    assert_eq!(on(796), Vec::<String>::new());
    assert_eq!(on(780), ["the panel"]);
    assert_eq!(on(740), ["the scrollbar", "the panel"]);
    assert_eq!(on(700), ["row 1", "the scrollbar", "the panel"]);
}

/// What the shots' lists say of their runes: every row that reads has an answer,
/// and only one that does not says `Rune not read`.
#[test]
fn every_row_of_the_shots_that_reads_says_what_it_passes_on() {
    let (mut unread, mut said) = (0, 0);
    let mut open: Vec<Shot> = shots()
        .into_iter()
        .filter(|s| s.state == State::Open)
        .collect();
    // The control: the shots have no whole row that does not read, so one more
    // list has one, with a letter of its name misread.
    let mut misread = open.iter().find(|s| s.file == "carried-two.png").cloned();
    let row = misread.iter_mut().flat_map(|s| &mut s.rows);
    let mut pile = row.filter(|r| r.text.as_deref() == Some("Verisium Pile"));
    pile.next().expect("its row").text = Some("Verisium Pilc".to_string());
    open.extend(misread);
    for shot in &open {
        let game = game(shot, 100, &None);
        let whole = shot.rows.iter().filter(|r| r.whole);
        let reads = |r: &&shot_list::RowAt| {
            let text = r.text.as_deref().expect("a whole row's name");
            read_row(Rewards::shipped(), text).is_some()
        };
        let not_read = whole.clone().filter(|r| !reads(r)).count();
        let words = game.rune_labels();
        let not_named = words.iter().filter(|w| *w == "Rune not read").count();
        assert_eq!(not_named, not_read, "{}: {words:?}", shot.file);
        unread += not_named;
        said += words.len() - not_named;
        // One a row, and the box above when every row passes on one rune.
        let boxes = words.iter().filter(|w| w.starts_with("Every row")).count();
        if words.len() > boxes {
            assert_eq!(words.len() - boxes, whole.count(), "{}", shot.file);
        }
    }
    assert_eq!(unread, 1, "the control's, and none of the shots'");
    assert!(said > 90, "{said}");
}

/// The value labels on the screen, box by box and word by word, and the status
/// line, whatever the reader says of the runes.
#[test]
fn no_rune_changes_a_value_label_in_any_shot() {
    type Seen = (PixelRect, Option<Notch>, Option<TagView>, Vec<LabelLine>);
    let seen = |game: &Game, shot: &Shot| -> (String, Option<(TypeSize, Vec<Seen>)>) {
        let view = game.view();
        let labels = view.labels.map(|labels| {
            let item = |i: &LabelView| {
                let at = place(&labels, i, shot);
                (at, i.notch, i.tag.clone(), i.lines.clone())
            };
            (labels.type_size, labels.items.iter().map(item).collect())
        });
        (view.status.text, labels)
    };
    let mut compared = 0;
    for shot in shots().iter().filter(|s| s.state == State::Open) {
        for scale in [100, 125] {
            for (what, answer) in answers() {
                let with = game(shot, scale, &answer);
                // No tile found, and no gold frame on any.
                for without in [
                    |r: &mut Row| r.tiles.clear(),
                    |r: &mut Row| r.tiles.iter_mut().for_each(|t| t.gold = Mark::No),
                ] {
                    let ListRead::List(mut list) = list(shot) else {
                        unreachable!()
                    };
                    list.rows.iter_mut().for_each(without);
                    let other = game_with(shot, scale, &answer, ListRead::List(list));
                    assert_eq!(
                        seen(&with, shot),
                        seen(&other, shot),
                        "{} at {scale} %, {what}",
                        shot.file
                    );
                    let runes = |g: &Game| g.view().labels.map(|l| l.runes);
                    compared += usize::from(runes(&with) != runes(&other));
                }
            }
        }
    }
    // The control: the rune labels did change.
    assert!(compared > 200, "{compared}");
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
