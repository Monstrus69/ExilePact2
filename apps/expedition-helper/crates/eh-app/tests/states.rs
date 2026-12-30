//! The label states of the design (`docs/expedition-helper/ui-design.md`
//! § "Label states"), each brought about in the app by a list and prices, and
//! compared with its fixture (`fixtures/views/labels-<state>.json`): what the
//! page tests and the previews draw is what the app sends. So are the main
//! window's two with prices off (§ "Window states").

mod common;

use std::collections::BTreeSet;
use std::path::PathBuf;

use common::{feed, market, ok, prices_on, Game, Reply, HOUR, NOW};
use eh_app::eh_watch::{List, ListRead, Looks, PixelRect, Row, Unseen};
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
        height: 1440,
        pointed_at: false,
        prices: false,
    }
}

fn states() -> Vec<State> {
    let usual = [DIVINE, SWIFT, RUNIC, ALCHEMY, EXALTED, SAGA];
    let state = |name, reply, lists| State {
        name,
        reply,
        lists,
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
        game.settle_on(list(texts, *ends, state.height));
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

fn assert_is_its_fixture(state: &State, page: &str) {
    let file = format!("{page}-{}.json", state.name);
    let text = std::fs::read_to_string(dir().join(&file)).unwrap();
    let fixture: View = serde_json::from_str(&text).unwrap();
    assert_eq!(view(state), fixture, "{file}");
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
    let states = states();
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
