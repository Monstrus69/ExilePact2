//! The label states of the design (`docs/expedition-helper/ui-design.md`
//! § "Label states"), each brought about in the app by a list and prices, and
//! compared with its fixture (`fixtures/views/labels-<state>.json`): what the
//! page tests and the previews draw is what the app sends. So are the main
//! window's two with prices off and the one with runes (§ "Window states").
//!
//! The states with runes have rows that a Remnant could offer together by the
//! app's own table. The older ones do not: their fixed runes would disagree, so
//! no picture could give them names, and they are compared without the rune
//! labels ([`without_runes`]).

mod common;

use std::collections::BTreeSet;
use std::path::PathBuf;

use common::{feed, market, ok, prices_on, with_runes, Game, Reply, HOUR, NOW};
use eh_app::eh_watch::{List, ListRead, Looks, PixelRect, Row, Unseen};
use eh_app::view::{LabelLine, Tag, TypeSize};
use eh_app::{AskError, View};

const LEAGUE: &str = "Conquerors of Wraeclast";
const WHOLE: (Unseen, Unseen) = (Unseen::No, Unseen::No);

/// How a state comes about.
struct State {
    name: &'static str,
    /// Units traded and the Exalted Orbs paid for them, by reward, in an
    /// answer that names three leagues; or the reply; `None` while it is out.
    reply: Option<Reply>,
    /// The lists seen, each until it settled: the rows' texts as the OCR gives
    /// them, and whether rows are hidden above and below.
    lists: Vec<(&'static [&'static str], (Unseen, Unseen))>,
    /// The runes of the last list's rows, as [`with_runes`] takes them; none in
    /// a state that is not about them.
    runes: &'static [&'static str],
    /// The height of the game's client, whose rows have the places measured at
    /// 1440 and at 1080.
    height: i32,
    /// The mouse comes onto the list at the end.
    pointed_at: bool,
    /// *Get prices*. Off, no request goes out for the reply to answer.
    prices: bool,
}

const DIVINE: (&str, u64, u64) = ("Divine Orb", 100, 40_000);
const SWIFT: (&str, u64, u64) = ("Swift Alloy", 100, 900);
const RUNIC: (&str, u64, u64) = ("Runic Alloy", 100, 2_250);
const ALCHEMY: (&str, u64, u64) = ("Orb of Alchemy", 1000, 400);
const EXALTED: (&str, u64, u64) = ("Perfect Exalted Orb", 100, 50_000);
const SAGA: (&str, u64, u64) = ("Aldur's Saga", 100, 50_000);

fn prices(rewards: &[(&str, u64, u64)]) -> Option<Reply> {
    let mut markets: Vec<_> = rewards
        .iter()
        .map(|(name, units, paid)| market(LEAGUE, name, *units, *paid))
        .collect();
    for league in ["HC Conquerors of Wraeclast", "Standard"] {
        markets.push(market(league, "Divine Orb", 100, 30_000));
    }
    Some(ok(&feed(markets)))
}

/// Three rows with an exchange id, and one without.
const WAITING: &[&str] = &[
    "lx Swift Alloy",
    "2x Runic Alloy",
    "Unique Ring",
    "10x Divine Orb",
];

/// As the app is until the player turns the prices on.
fn prices_off(
    name: &'static str,
    lists: Vec<(&'static [&'static str], (Unseen, Unseen))>,
) -> State {
    State {
        name,
        reply: None,
        lists,
        runes: &[],
        height: 1440,
        pointed_at: false,
        prices: false,
    }
}

/// A state of the rune labels: a list seen whole, each row with its runes.
macro_rules! with_runes_of {
    ($name:expr, $reply:expr, [$(($text:expr, $runes:expr)),* $(,)?]) => {
        State {
            name: $name,
            reply: $reply,
            lists: vec![(&[$($text),*], WHOLE)],
            runes: &[$($runes),*],
            height: 1440,
            pointed_at: false,
            prices: true,
        }
    };
}

/// Prices for the lists with runes.
fn prices_of_runes() -> Option<Reply> {
    prices(&[
        DIVINE,
        SWIFT,
        ALCHEMY,
        ("Perfect Chaos Orb", 100, 12_000),
        ("Perfect Orb of Transmutation", 100, 300),
        ("Chaos Orb", 100, 200),
        EXALTED,
        ("Sovereign Alloy", 100, 4_500),
        ("Mystic Alloy", 100, 9_000),
        ("Ancient Rune of Blades", 100, 1_100),
        ("Chilling Flux", 100, 250),
        ("Rune of Foundations", 100, 700),
        ("Iron Rune", 100, 40),
        ("Greater Regal Orb", 100, 1_600),
        ("Lesser Jeweller's Orb", 100, 60),
        ("Regal Orb", 100, 150),
        ("Arcanist's Etcher", 100, 30),
    ])
}

/// The states of the rune labels, and the main window's with every kind of
/// verdict last.
fn states_with_runes() -> Vec<State> {
    vec![
        with_runes_of!(
            "runes",
            prices_of_runes(),
            [
                (
                    "lx Perfect Chaos Orb",
                    "Adaptive~ Celestial Oath Power* Opulent Celestial"
                ),
                (
                    "lx Perfect Orb of Transmutation",
                    "Adaptive~ Death Sky Oath* Celestial"
                ),
                ("2x Chaos Orb", "Adaptive~ Oath Fire Rebirth*"),
                (
                    "3x Perfect Exalted Orb",
                    "Adaptive~ Life Soul Stone* Bond Oath Power Death Toxic"
                ),
                (
                    "lx Sovereign Alloy",
                    "Adaptive~ Rebirth Moon Toxic* Power Oath"
                ),
                ("lx Swift Alloy", "Adaptive~ Rebirth Soul Fire*"),
                ("lx Orb of Alchemy", "Adaptive~ Rebirth Prismatic"),
            ]
        ),
        with_runes_of!(
            "runes-two",
            prices_of_runes(),
            [
                ("lx Chaos Orb", "Adaptive~ Tidal* Bloodletting*"),
                ("3x Chaos Orb", "Adaptive~ Oath* Death* Rebirth Tempest"),
                ("3x Exalted Orb", "Adaptive~ Moon* Soul* Cyclonic"),
                (
                    "lx Mystic Alloy",
                    "Adaptive~ Rebirth* Time* Arcane Electrocuting"
                ),
                ("lx Exalted Orb", "Adaptive~ Protective*"),
            ]
        ),
        with_runes_of!(
            "runes-fixed",
            prices_of_runes(),
            [
                (
                    "lx Ancient Rune of Blades",
                    "Volcanic Cyclonic*~ Stone Rage*"
                ),
                (
                    "lx Chilling Flux",
                    "Cold Cyclonic*~ Prismatic Death* Tidal Moon"
                ),
                (
                    "lx Rune of Foundations",
                    "Arcane Cyclonic*~ Fire Protective*"
                ),
                ("lx Iron Rune", "Protective Cyclonic*~"),
                ("lx Greater Regal Orb", "Oath Cyclonic*~ Life Moon*"),
            ]
        ),
        with_runes_of!(
            "runes-unread",
            prices_of_runes(),
            [
                ("lx Lesser Jeweller's Orb", "Prismatic Arcane*~ Cyclonic"),
                ("3x Regal Orb", "Earth Arcane*?~ Tidal"),
                ("2x Exalted Orb", "Adaptive Arcane*~ Tidal"),
                ("", "Celestial Arcane*~ Wisdom Momentum"),
                ("2x Arcanist's Etcher", "Lightning Arcane*~"),
            ]
        ),
        State {
            height: 1080,
            ..with_runes_of!(
                "runes-tight",
                prices_of_runes(),
                [
                    (
                        "lx Perfect Chaos Orb",
                        "Adaptive~ Celestial Oath Power* Opulent Celestial"
                    ),
                    (
                        "lx Perfect Orb of Transmutation",
                        "Adaptive~ Death Sky Oath* Celestial"
                    ),
                    (
                        "3x Perfect Exalted Orb",
                        "Adaptive~ Life Soul Stone* Bond Oath Power Death Toxic"
                    ),
                    (
                        "lx Sovereign Alloy",
                        "Adaptive~ Rebirth Moon Toxic* Power Oath"
                    ),
                    ("lx Swift Alloy", "Adaptive~ Rebirth Soul Fire*"),
                ]
            )
        },
        State {
            prices: false,
            ..with_runes_of!(
                "runes-prices-off",
                None,
                [
                    (
                        "lx Rune of Foundations",
                        "Arcane Cyclonic~ Fire Protective*"
                    ),
                    ("lx Rune of Liberation", "Earth Cyclonic~ Cold Life*"),
                    ("lx Greater Regal Orb", "Oath Cyclonic~ Life Moon*"),
                    ("lx Iron Rune", "Protective Cyclonic~"),
                ]
            )
        },
        with_runes_of!(
            "runes",
            prices_of_runes(),
            [
                (
                    "lx Perfect Chaos Orb",
                    "Adaptive*~ Celestial Oath Power* Opulent Celestial"
                ),
                (
                    "lx Perfect Orb of Transmutation",
                    "Adaptive*~ Death Sky Oath* Celestial"
                ),
                ("2x Chaos Orb", "Adaptive*~ Oath Fire Rebirth*"),
                (
                    "3x Perfect Exalted Orb",
                    "Adaptive*~ Life Soul Stone* Bond Oath Power Death Toxic"
                ),
                (
                    "lx Sovereign Alloy",
                    "Adaptive*~ Rebirth Moon Toxic* Power Oath"
                ),
                ("lx Swift Alloy", "Adaptive*~ Rebirth Soul Fire*"),
                ("lx Orb of Alchemy", "Adaptive*~ Rebirth Prismatic"),
            ]
        ),
    ]
}

/// The label states without runes.
fn states() -> Vec<State> {
    let usual = [DIVINE, SWIFT, RUNIC, ALCHEMY, EXALTED, SAGA];
    let state = |name, reply, lists| State {
        name,
        reply,
        lists,
        runes: &[],
        height: 1440,
        pointed_at: false,
        prices: true,
    };
    let best: &[&str] = &[
        "lx Swift Alloy",
        "10x Divine Orb",
        "2x Runic Alloy",
        "lx Orb of Alchemy",
    ];
    vec![
        state("best", prices(&usual), vec![(best, WHOLE)]),
        state(
            "equal-best",
            prices(&usual),
            vec![(
                &[
                    "lx Perfect Exalted Orb",
                    "lx Swift Alloy",
                    "lx Aldur's Saga",
                ],
                WHOLE,
            )],
        ),
        state(
            "highest-known",
            prices(&[DIVINE, EXALTED, ("Runic Alloy", 2, 45)]),
            vec![(
                &[
                    "lx Perfect Exalted Orb",
                    "2x Runic Alloy",
                    "Unique Ring",
                    "lx Adept Rune",
                    "Skill Level 20: Animus Exchange",
                    "",
                ],
                WHOLE,
            )],
        ),
        state(
            "equal-highest-known",
            prices(&usual),
            vec![(
                &[
                    "lx Perfect Exalted Orb",
                    "2x Runic Alloy",
                    "lx Aldur's Saga",
                    "lx Orb of Alchemy",
                ],
                (Unseen::No, Unseen::Yes),
            )],
        ),
        state(
            "may-be-more",
            prices(&usual),
            vec![(
                &["lx Swift Alloy", "lx Perfect Exalted Orb", "2x Runic Alloy"],
                (Unseen::No, Unseen::Unknown),
            )],
        ),
        state(
            "best-out-of-view",
            prices(&usual),
            vec![
                (
                    &[
                        "10x Divine Orb",
                        "lx Swift Alloy",
                        "2x Runic Alloy",
                        "lx Orb of Alchemy",
                    ],
                    (Unseen::No, Unseen::Yes),
                ),
                (
                    &[
                        "lx Swift Alloy",
                        "2x Runic Alloy",
                        "lx Orb of Alchemy",
                        "lx Perfect Exalted Orb",
                    ],
                    (Unseen::Yes, Unseen::No),
                ),
            ],
        ),
        state(
            "one-row",
            prices(&usual),
            vec![(&["2x Runic Alloy"], WHOLE)],
        ),
        state(
            "no-ids",
            prices(&usual),
            vec![(
                &[
                    "Unique Ring",
                    "Skill Level 20: Animus Exchange",
                    "Random Currency",
                    "lx Medved's Boon",
                ],
                WHOLE,
            )],
        ),
        state("waiting", None, vec![(WAITING, WHOLE)]),
        state(
            "no-prices",
            Some(Err(AskError::NoAnswer("a test".to_string()))),
            vec![(WAITING, WHOLE)],
        ),
        prices_off("prices-off", vec![(WAITING, WHOLE)]),
        State {
            height: 1080,
            ..state(
                "tight",
                prices(&[
                    DIVINE,
                    SWIFT,
                    ("Aldur's Saga", 100, 400_000),
                    ("Adept Rune", 100, 250),
                    ("Orb of Alchemy", 1000, 40),
                ]),
                vec![(
                    &[
                        "lx Swift Alloy",
                        "10x Divine Orb",
                        "lx Aldur's Saga",
                        "lx Adept Rune",
                        "lx Orb of Alchemy",
                    ],
                    WHOLE,
                )],
            )
        },
        State {
            pointed_at: true,
            ..state("away", prices(&usual), vec![(best, WHOLE)])
        },
    ]
}

/// Rows of one line in a list at its start, in a client `height` high. The
/// panel, the first row's top, the rows' height and their step are those of
/// `few-rows.png` and `windowed.png` in `eh-watch`'s `tests/shots.txt`.
fn list(texts: &[&str], (above, below): (Unseen, Unseen), height: i32) -> ListRead {
    let (panel, across, top, high, step) = match height {
        1440 => (PixelRect::new(0, 44, 794, 1039), (68, 723), 203, 52, 63),
        1080 => (PixelRect::new(0, 33, 596, 779), (51, 542), 153, 39, 47),
        other => panic!("no measured place at {other}"),
    };
    let row = |(k, text): (i32, &&str)| {
        let top = top + step * k;
        Row {
            rect: PixelRect::new(across.0, top, across.1, top + high),
            whole: true,
            text: (!text.is_empty()).then(|| text.to_string()),
            tiles: vec![],
        }
    };
    let rows: Vec<Row> = (0..).zip(texts).map(row).collect();
    ListRead::List(List {
        panel,
        list: PixelRect::new(across.0, top, across.1, rows[rows.len() - 1].rect.bottom),
        rows,
        looks: Looks::default(),
        odd: vec![],
        above,
        below,
    })
}

/// What the app sends both pages in this state.
fn view(state: &State) -> View {
    // Asked at 16:30 for the hour to 15:00, and looked at 50 minutes later.
    let settings = if state.prices { prices_on() } else { None };
    let mut game = Game::before_the_prices(HOUR + 5400, settings);
    if let Some(reply) = &state.reply {
        game.rig.reply(reply.clone());
        game.rig.settled();
    }
    game.rig.shell.set_now(NOW);
    game.real_client(PixelRect::new(0, 0, state.height * 16 / 9, state.height));
    game.look();
    for (texts, ends) in &state.lists {
        let list = list(texts, *ends, state.height);
        game.settle_on(match state.runes {
            [] => list,
            runes => with_runes(list, runes),
        });
        assert!(game.up(), "{}", state.name);
    }
    if state.pointed_at {
        game.world().pointer = Ok((400, 230));
        game.look();
        assert!(!game.up(), "{}", state.name);
    }
    assert_eq!(game.rig.asked().len(), usize::from(state.prices));
    let sent = game.rig.shell.views().pop();
    sent.expect("a view was sent")
}

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/views")
}

/// `view` without what it says of the runes. For the states whose rewards no
/// Remnant offers together, and of that alone: every row has to say that its
/// rune did not read, beside value labels that reach as far up and down.
fn without_runes(mut view: View) -> View {
    let last = &mut view.last;
    let unread = last.rows.iter_mut().filter(|r| !r.reward.warning);
    for row in unread {
        assert_eq!(std::mem::take(&mut row.runes), ["Rune not read"]);
    }
    assert_eq!(last.runes.take().is_some(), !last.rows.is_empty());
    let Some(labels) = &mut view.labels else {
        return view;
    };
    let runes = std::mem::take(&mut labels.runes);
    let rows = labels.items.iter().filter(|i| i.notch.is_some());
    assert_eq!(runes.len(), rows.count());
    for rune in &runes {
        assert_eq!(rune.lines[0].parts[0].text, "Rune not read");
    }
    let bottom = labels.items.iter().map(|i| i.top + i.height).max();
    assert_eq!(Some(labels.window.height), bottom);
    labels.window.width = labels.items[0].left + labels.items[0].width;
    view
}

fn assert_is_its_fixture(state: &State, page: &str) {
    let file = format!("{page}-{}.json", state.name);
    let text = std::fs::read_to_string(dir().join(&file)).unwrap();
    let fixture: View = serde_json::from_str(&text).unwrap();
    let sent = match state.runes {
        [] => without_runes(view(state)),
        _ => view(state),
    };
    assert_eq!(sent, fixture, "{file}");
}

/// The words of a view's rune column, and of its value labels.
fn words(view: &View) -> (Vec<String>, Vec<String>) {
    let text = |lines: &[LabelLine]| {
        let line = |l: &LabelLine| l.parts.iter().map(|p| p.text.as_str()).collect::<String>();
        lines.iter().map(line).collect::<Vec<_>>().join(" / ")
    };
    let labels = view.labels.as_ref().expect("labels");
    let runes = labels.runes.iter().map(|r| text(&r.lines));
    (
        runes.collect(),
        labels.items.iter().map(|i| text(&i.lines)).collect(),
    )
}

/// What the design says each state of the rune labels shows (§ "Label states").
#[test]
fn the_states_with_runes_show_what_the_design_says() {
    let states = states_with_runes();
    let said = |k: usize| words(&view(&states[k]));
    let (runes, _) = said(0);
    assert_eq!(
        runes,
        [
            "Power / take it",
            "Oath / good to pass on",
            "Rebirth",
            "Stone / avoid if physical",
            "Toxic / risky",
            "Fire",
            "Passes on none"
        ]
    );
    let sent = view(&states[0]).labels.unwrap();
    let tagged: Vec<usize> = (0..7).filter(|k| sent.items[*k].tag.is_some()).collect();
    assert_eq!(tagged, [3], "`Best` is not on the rune to take");
    assert_eq!(sent.items[3].tag, Some(Tag::Best.view()));

    let (runes, _) = said(1);
    assert_eq!(runes[0], "Tidal / Bloodletting: not if leech");
    assert_eq!(runes[4], "Protective / avoid if ranged");

    let (runes, _) = said(2);
    let fixed = [
        "Every row passes on / Cyclonic",
        "Rage",
        "Death / good to pass on",
    ];
    assert_eq!(runes[..3], fixed);
    assert_eq!(runes[4], "No other rune");

    let (runes, values) = said(3);
    let unread = "Rune not read";
    assert_eq!(runes, ["Arcane", unread, "Arcane", unread, "Arcane"]);
    assert_eq!(values[2], "4.5 Exalted", "below the note");
    assert_eq!(values[4], "Can't read this one");

    let tight = view(&states[4]).labels.unwrap();
    assert_eq!(tight.type_size, TypeSize::Full);
    assert_eq!(said(4).0[2], "Stone: not if physical");

    let (runes, values) = said(5);
    assert_eq!(values[1..], ["No price"; 4]);
    assert_eq!(runes[0], "Protective / avoid if ranged");

    let last = view(&states[6]).last;
    let runes: Vec<&str> = last.rows.iter().map(|r| r.runes[0].as_str()).collect();
    assert_eq!(runes[0], "Power: take it");
    assert_eq!(runes[5..], ["Fire", "No other rune"]);
    let said = last.runes.unwrap();
    assert_eq!(
        said.every_row.as_deref(),
        Some("Every row passes on Adaptive: avoid if one element.")
    );
    let why = said.reasons.iter().map(|r| r.split(',').next().unwrap());
    let with_a_verdict = ["Adaptive", "Power", "Oath", "Stone", "Toxic"];
    assert_eq!(why.collect::<Vec<_>>(), with_a_verdict);
}

/// In every view of the states, on either page. `view.rs` has the same of every
/// rune and every form of its words.
#[test]
fn no_text_a_player_sees_names_a_guide() {
    let names_one = |view: &View| {
        let sent = serde_json::to_string(view).unwrap();
        sent.to_lowercase().contains("guide")
    };
    let mut all = states();
    all.extend(states_with_runes());
    all.push(prices_off("prices-off", vec![]));
    for state in &all {
        assert!(!names_one(&view(state)), "{}", state.name);
    }
    let mut planted = view(&states_with_runes()[0]);
    let runes = planted.last.runes.as_mut().expect("runes");
    runes.reasons.push("One Guide likes it.".to_string());
    assert!(names_one(&planted), "the control");
}

/// The main window's states with prices off: a first start, and a list that
/// was read.
#[test]
fn the_window_fixtures_with_prices_off_are_what_the_app_sends() {
    assert_is_its_fixture(&prices_off("prices-off", vec![]), "window");
    let read = prices_off("prices-off-list", vec![(WAITING, WHOLE)]);
    assert_is_its_fixture(&read, "window");
}

#[test]
fn label_fixtures_are_what_the_app_sends() {
    let files = std::fs::read_dir(dir()).expect("fixtures/views");
    let there: BTreeSet<String> = files
        .map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|f| f.starts_with("labels-"))
        .collect();
    let mut states = states();
    let mut with_runes = states_with_runes();
    let window = with_runes.pop().expect("the main window's");
    assert_is_its_fixture(&window, "window");
    states.extend(with_runes);
    let made: BTreeSet<String> = states
        .iter()
        .map(|s| format!("labels-{}.json", s.name))
        .collect();
    assert_eq!(
        there, made,
        "a state for each fixture, and one for each state"
    );

    for state in &states {
        assert_is_its_fixture(state, "labels");
    }
}
