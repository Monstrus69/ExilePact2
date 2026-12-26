//! The two-sided slam (docs/models/crafting-slots-spec.md, "The two-sided
//! slam"): one Perfect Exalted Orb with Omen of Greater Exaltation on a rare
//! with one free slot on each side, when it is on offer, its figures, what a
//! miss leads to, and the choice between a route's plan with it and without.
//!
//! The rule cases, the figure cases and the choices of
//! `tests/items/slots/two-sided-cases.json` hold the engine to the model.
//! That one modifier lands on each side is inferred from the slot limits
//! (`greater-one-each-side`), not measured in game: no test here can show it.
//! The baselines compare the shipped blueprints, the switch off, with copies
//! that have no such step.

mod common;

use std::collections::BTreeSet;

use ch_engine::ch_blueprint::catalogue::CATALOGUE;
use ch_engine::ch_blueprint::{Binding, Goal, Side};
use ch_engine::ch_data::{self, Kind, Section};
use ch_engine::ch_item::Item;
use ch_engine::cost::{route_cost, BasePrice, PriceBook};
use ch_engine::{
    two_draws, two_sided_is_better, Engine, Guide, Odds, OutcomeKind, Plan, PlanWorth, PoolMod,
    Route, StepView, Switches,
};
use common::{
    blocked, crate_dir, item, item_text, items_path, next_step, observe, parse, shipped, targets,
};
use serde_json::Value;

type List = [(&'static str, Option<u32>)];

const ARMOUR: &str = "prefix-increased-armour";
const LEECH: &str = "suffix-leech-of-physical-attack-damage-as-life";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";
const MANA: &str = "prefix-to-maximum-mana";
const LIFE: &str = "prefix-to-maximum-life";

/// The owner's gloves (2026-12-26), one prefix and one suffix slot free, and
/// their targets at the app's floors: three on the item, increased Armour,
/// Leech and Fire Resistance missing.
const MITTS: &str = "slots/rare-one-free-each-side.txt";
const MITTS_LIST: &List = &[
    ("prefix-to-armour", None),
    (LIFE, Some(3)),
    ("suffix-to-level-of-all-melee-skills", None),
    (ARMOUR, None),
    (LEECH, None),
    (FIRE, None),
];

/// The state-ordered blueprints with a side slam, in load order.
const SLAMS: [&str; 8] = [
    "body-armours-single-prefix",
    "chaos-reroll-fracture-first",
    "chaos-reroll",
    "close-a-side",
    "essence-desecrate-double-slam",
    "magic-augment-essence",
    "rare-clean-then-slam",
    "weapons-physical-generic",
];
const SLAM: &str = "two-sided-slam";
const FACT: &str = "greater-one-each-side";
const ROUTE: &str = "rare-clean-then-slam";
const ORB: &str = "perfect-exalted-orb";
const OMEN: &str = "omen-of-greater-exaltation";
const CASES: &str = "slots/two-sided-cases.json";
/// The craft's switch on, no other.
const ON: Switches = Switches {
    marks: false,
    last_resort: false,
    catalysing: None,
    two_sided: true,
};

/// The shipped [`ROUTE`] alone: planning every blueprint is slow in a debug
/// build.
fn clean() -> Engine {
    let path = crate_dir().join(format!("../../blueprints/{ROUTE}.toml"));
    Engine::load(&[path]).unwrap_or_else(|e| panic!("{ROUTE}: {e:?}"))
}

/// [`ROUTE`] on the item.
fn plan_on(it: &Item, list: &List, ids: &[&str], switches: Switches) -> Plan {
    clean()
        .plan_with(it, &targets(list), &blocked(ids), switches)
        .unwrap_or_else(|e| panic!("the engine refuses the item: {e}"))
}

/// Whether the step is the slam: by its id, and by what it uses.
fn is_slam(step: &StepView) -> bool {
    let (orb, omens) = step.action.as_ref().map_or(("", Vec::new()), |_| used(step));
    let slam = (orb, omens.as_slice()) == (ORB, &[OMEN]) && step.side.is_none();
    assert_eq!(slam, step.id == SLAM, "{step:?}");
    slam
}

/// Why the route passes over the slam.
fn passed_over(r: &Route) -> &str {
    let skipped = r.skipped.iter().find(|s| s.step == SLAM);
    &skipped.unwrap_or_else(|| panic!("the slam is not passed over: {:?}", r.skipped)).why
}

fn route<'a>(plan: &'a Plan, blueprint: &str) -> &'a Route {
    plan.routes
        .iter()
        .find(|r| r.blueprint == blueprint)
        .unwrap_or_else(|| panic!("no {blueprint} route: {:?}", plan.rejected))
}

/// A step's orb and omens.
fn used(step: &StepView) -> (&str, Vec<&str>) {
    let a = step.action.as_ref().expect("an action");
    (a.uses.as_str(), a.omens.iter().map(String::as_str).collect())
}

/// Copies of the eight blueprints without the slam's step and its fact, and
/// how many of them had one.
fn without_the_slam() -> (Engine, usize) {
    let mut left_out = 0;
    let copies = SLAMS.map(|name| {
        let path = crate_dir().join(format!("../../blueprints/{name}.toml"));
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
            .replace("\r\n", "\n");
        let mut text = text.replace(&format!("    \"{FACT}\",\n"), "");
        if let Some(at) = text.find(&format!("[[step]]\nid = \"{SLAM}\"\n")) {
            let end = at + 1 + text[at + 1..].find("\n[[step]]").expect("a step after it");
            text.replace_range(at..end, "");
            left_out += 1;
        }
        assert!(!text.contains(&format!("id = \"{SLAM}\"")), "{name}");
        ch_engine::ch_blueprint::check(&format!("blueprints/{name}.toml"), &text)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"))
    });
    let engine = Engine::new(copies.into())
        .unwrap_or_else(|e| panic!("the copies do not load: {e:?}"));
    (engine, left_out)
}

/// The eight blueprints' verdicts on an item: each route whole, each refusal
/// with its reasons.
fn verdicts(engine: &Engine, rel: &str, list: &List, ids: &[&str]) -> Vec<(String, String)> {
    let plan = engine
        .plan(&item(rel), &targets(list), &blocked(ids))
        .unwrap_or_else(|e| panic!("{rel}: the engine refuses it: {e}"));
    let ours = |id: &str| SLAMS.contains(&id);
    let routes = plan.routes.iter().filter(|r| ours(&r.blueprint)).map(|r| {
        let shown = serde_json::json!({
            "steps": r.steps, "skipped": r.skipped, "bindings": r.bindings,
            "complete": r.complete, "chance": r.chance, "recommendation": r.recommendation,
        });
        (r.blueprint.clone(), shown.to_string())
    });
    let rejected = plan
        .rejected
        .iter()
        .filter(|r| ours(&r.blueprint))
        .map(|r| (r.blueprint.clone(), r.reason.to_string()));
    let mut all: Vec<(String, String)> = routes.chain(rejected).collect();
    all.sort();
    all
}

/// Baseline: with the switch off every route of the eight blueprints, its
/// steps, the steps it passes over, its chance and every refusal's words are
/// those of the blueprint without the step, on items with one free slot on
/// each side and on others; and the owner's gloves are slammed one side at a
/// time, the steps written here by hand from the engine before the step
/// existed.
#[test]
fn two_sided_off_plans_as_before_baseline() {
    let now = shipped();
    let (before, left_out) = without_the_slam();
    assert_eq!(left_out, SLAMS.len(), "each blueprint has the step to leave out");
    let ring: &List = &[(MANA, Some(4)), (LIFE, Some(4)), (FIRE, Some(4)), (COLD, Some(5))];
    let mace: &List = &[
        ("prefix-increased-physical-damage", Some(2)),
        ("prefix-adds-to-physical-damage", Some(3)),
        ("prefix-to-accuracy-rating", Some(3)),
        ("suffix-increased-attack-speed", Some(3)),
        ("suffix-to-critical-damage-bonus", Some(3)),
        ("suffix-to-strength", Some(3)),
    ];
    let vest: &List = &[
        ("prefix-increased-evasion-rating", Some(1)),
        (LIFE, Some(4)),
        ("prefix-to-evasion-rating", Some(4)),
        (FIRE, Some(3)),
        (COLD, Some(3)),
        ("desecrated-suffix-reduced-effect-of-curses-on-you", Some(1)),
    ];
    let removals = ["orb-of-annulment", "omen-of-whittling"];
    let slams = ["perfect-exalted-orb", "greater-exalted-orb", "exalted-orb"];
    let fluxes = ["blazing-flux", "chilling-flux", "crackling-flux", "void-flux"];
    let cases: [(&str, &List, &[&str]); 9] = [
        (MITTS, MITTS_LIST, &[]),
        (MITTS, MITTS_LIST, &["omen-of-dextral-exaltation"]),
        (MITTS, MITTS_LIST, &slams),
        ("slots/reroll-unfractured-start.txt", ring, &[]),
        ("slots/reroll-unfractured-start.txt", ring, &fluxes),
        ("slots/reroll-unfractured-start.txt", ring, &removals),
        ("slots/rare-2p1s-prefix-missing.txt", ring, &[]),
        ("guides/weapons-physical-generic/magic.txt", mace, &[]),
        ("guides/body-armours-single-prefix/magic.txt", vest, &[]),
    ];
    for (rel, list, ids) in cases {
        let got = verdicts(&now, rel, list, ids);
        assert_eq!(got.len(), SLAMS.len(), "{rel}: {got:?}");
        assert_eq!(got, verdicts(&before, rel, list, ids), "{rel}, blocked {ids:?}");
        assert!(got.iter().all(|(_, said)| !said.contains(SLAM)), "{got:?}");
    }

    let plan = now.plan(&item(MITTS), &targets(MITTS_LIST), &[]).unwrap();
    let steps: Vec<(&str, Option<Side>, Vec<&str>)> = route(&plan, ROUTE)
        .steps
        .iter()
        .map(|s| (used(s).0, s.side, used(s).1))
        .collect();
    let recorded = [
        ("perfect-exalted-orb", Some(Side::Suffix), vec!["omen-of-dextral-exaltation"]),
        ("perfect-exalted-orb", Some(Side::Prefix), vec![]),
        ("orb-of-annulment", None, vec!["omen-of-light"]),
        ("preserved-rib", Some(Side::Suffix), vec!["omen-of-dextral-necromancy"]),
        ("reveal", None, vec!["omen-of-abyssal-echoes"]),
    ];
    assert_eq!(steps, recorded);
}

/// Baseline: one modifier with no side omen is never offered while a side's
/// one free slot is its target's, on the owner's gloves as on a ring: it could
/// take the other side's slot.
#[test]
fn a_reserved_side_takes_no_single_unrestricted_exalt_baseline() {
    let engine = common::engine(&["engine/test-state-unrestricted.toml"]);
    let ring: &List = &[(MANA, Some(4)), (LIFE, Some(4)), (FIRE, Some(4))];
    // The craft's two-sided switch excepts the one step it is for: no other
    // step's exalt, whatever it adds.
    for switches in [Switches::default(), ON] {
        let plan = engine
            .plan_with(
                &item("slots/reroll-unfractured-start.txt"),
                &targets(ring),
                &[],
                switches,
            )
            .unwrap();
        let step = &route(&plan, "test-state-unrestricted").steps[0];
        assert_eq!(step.goal, Goal::AddWanted);
        // The plain orb is its first alternative; the side one is taken.
        assert_eq!(step.action.as_ref().unwrap().alternative, 1);
        let side = step.side.expect("a side");
        let omen = match side {
            Side::Prefix => "omen-of-sinistral-exaltation",
            Side::Suffix => "omen-of-dextral-exaltation",
        };
        assert_eq!(used(step), ("exalted-orb", vec![omen]));
    }
}

fn cases() -> Value {
    let path = items_path(CASES);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v[key].as_array().unwrap_or_else(|| panic!("`{key}` is a list: {v}"))
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| panic!("expected a string, got {v}"))
}

/// The modifier behind each alias of a rule case's item: the gloves' own
/// lines, and real affix names, tiers and ranges from the data.
const MODS: &[(&str, &str)] = &[
    ("p1", "{ Prefix Modifier \"Encased\" (Tier: 1) — Armour }\n+188(160-190) to Armour\n"),
    (
        "p2",
        "{ Crafted Prefix Modifier \"Rotund\" (Tier: 3) — Life }\n+107(100-119) to maximum Life\n",
    ),
    ("p3", "{ Prefix Modifier \"Impregnable\" (Tier: 1) — Armour }\n95(92-100)% increased Armour\n"),
    ("s1", "{ Suffix Modifier \"of Dueling\" (Tier: 1) — Attack }\n+2 to Level of all Melee Skills\n"),
    (
        "s2",
        "{ Suffix Modifier \"of the Vampire\" (Tier: 1) — Life, Physical, Attack }\n\
         Leech 9.5(9-9.9)% of Physical Attack Damage as Life\n",
    ),
    ("j-p1", "{ Prefix Modifier \"Hunter's\" (Tier: 3) — Attack }\n+300(237-346) to Accuracy Rating\n"),
    (
        "j-s1",
        "{ Desecrated Suffix Modifier \"of the Jaguar\" (Tier: 3) — Attribute }\n\
         +30(28-30) to Dexterity\n",
    ),
    (
        "w-s1",
        "{ Desecrated Suffix Modifier \"of Ulaman\" (Tier: 1) — Attribute }\n\
         +12(9-15) to Strength and Dexterity\n",
    ),
    ("u-s1", "{ Unrevealed Desecrated Suffix Modifier }\n"),
    ("mark-p1", "{ Prefix Modifier \"\" (Tier: 1) }\nPerfect Forgemark — Unscalable Value\n"),
];

/// A suffix that is no target, and none a flux turns into one.
const SPEED_LINE: &str =
    "{ Suffix Modifier \"of Renown\" (Tier: 1) — Attack, Speed }\n\
     15(14-16)% increased Attack Speed\n";

/// The target behind each alias of a rule case on the gloves, at the app's
/// floors; the best the item level reaches where it is lower.
const GLOVE_TARGETS: &[(&str, &str, Option<u32>)] = &[
    ("p1", "prefix-to-armour", None),
    ("p2", LIFE, Some(3)),
    ("p3", ARMOUR, None),
    ("s1", "suffix-to-level-of-all-melee-skills", None),
    ("s2", LEECH, None),
    ("s3", FIRE, None),
    ("s4", "suffix-to-strength", None),
    (
        "d1",
        "desecrated-suffix-increased-magnitude-of-ailments-you-inflict",
        None,
    ),
];
/// The same on the jewel, whose text is `engine/jewels-rare-sapphire.txt`.
const JEWEL_TARGETS: &[(&str, &str, Option<u32>)] = &[
    ("p1", "prefix-increased-maximum-energy-shield", None),
    ("s1", "suffix-increased-curse-duration", None),
    ("p2", "prefix-increased-curse-magnitudes", None),
    ("s2", "suffix-faster-curse-activation", None),
];

/// A rule case's item in the game's words, each modifier as the case has it.
fn case_item(case: &Value) -> Item {
    let id = text(&case["id"]);
    let it = if case["class"] == "Jewels" {
        item("engine/jewels-rare-sapphire.txt")
    } else {
        let mut lines = String::new();
        for m in list(case, "prefixes").iter().chain(list(case, "suffixes")) {
            let alias = text(&m["alias"]);
            let line = MODS.iter().find(|(a, _)| *a == alias);
            lines += line.unwrap_or_else(|| panic!("{id}: no modifier `{alias}` in the table")).1;
        }
        let head = "Item Class: Gloves\nRarity: Rare\nStorm Vise\nVaal Mitts\n--------\nItem Level: ";
        parse(&format!("{head}{}\n--------\n{lines}", case["item_level"]))
    };
    let level = it.item_level.as_ref().map(|l| u64::from(l.value));
    assert_eq!(level, case["item_level"].as_u64(), "{id}");
    let flag = |m: &Value, key: &str| m[key].as_bool().unwrap_or(false);
    let wanted: Vec<_> = list(case, "prefixes")
        .iter()
        .chain(list(case, "suffixes"))
        .map(|m| ["desecrated", "unrevealed", "crafted"].map(|key| flag(m, key)))
        .collect();
    let got: Vec<_> = it
        .modifiers
        .iter()
        .map(|m| [m.desecrated, m.unrevealed, m.crafted])
        .collect();
    assert_eq!(got, wanted, "{id}: (desecrated, unrevealed, crafted)");
    it
}

/// A route as a case writes it, a line for each step: goal, side, currency,
/// omens, and `!` on a removal or a fracture that is certain; or the kind of
/// its refusal.
fn written(plan: &Plan, blueprint: &str) -> Vec<String> {
    if let Some(r) = plan.rejected.iter().find(|r| r.blueprint == blueprint) {
        let kind = serde_json::to_value(&r.reason).unwrap();
        return vec![format!("rejected {}", text(&kind["kind"]))];
    }
    let line = |s: &StepView| {
        let a = s.action.as_ref().expect("an action");
        let side = s.side.map_or("null", Side::name);
        let removes = matches!(
            s.goal,
            Goal::RemoveUnwanted | Goal::RemoveDesecrated | Goal::RemoveDown | Goal::Fracture
        );
        let certain = removes && s.odds.as_ref().and_then(Odds::percent) == Some(100.0);
        let mark = if certain { "!" } else { "" };
        format!("{} {side} {} [{}]{mark}", s.goal, a.currency, a.omens.join(", "))
    };
    route(plan, blueprint).steps.iter().map(line).collect()
}

fn expected(expect: &Value) -> Vec<String> {
    if let Some(rejected) = expect.get("rejected") {
        return vec![format!("rejected {}", text(&rejected["kind"]))];
    }
    assert_eq!(expect["complete"], true, "every case records the whole route");
    let line = |s: &Value| {
        let omens: Vec<&str> = list(s, "omens").iter().map(text).collect();
        let mark = if s["certain"] == true { "!" } else { "" };
        format!(
            "{} {} {} [{}]{mark}",
            text(&s["goal"]),
            s["side"].as_str().unwrap_or("null"),
            text(&s["currency"]),
            omens.join(", ")
        )
    };
    list(expect, "steps").iter().map(line).collect()
}

/// The differences of one rule case, and how often the engine takes the slam
/// in it.
fn compare(engine: &Engine, case: &Value) -> (Vec<String>, usize) {
    let id = text(&case["id"]);
    let (mut out, mut offered) = (Vec::new(), 0);
    let it = case_item(case);
    let table = if case["class"] == "Jewels" { JEWEL_TARGETS } else { GLOVE_TARGETS };
    let real = |alias: &str| {
        let t = table.iter().find(|(a, _, _)| *a == alias);
        let (_, mod_id, floor) = t.unwrap_or_else(|| panic!("{id}: no target `{alias}`"));
        (*mod_id, floor.filter(|_| case["item_level"] == 81))
    };
    let wanted: Vec<(&str, Option<u32>)> =
        list(case, "targets").iter().map(|t| real(text(&t["alias"]))).collect();
    let ids: Vec<&str> = list(case, "blocked").iter().map(text).collect();
    let switches = Switches {
        last_resort: case["last_resort"].as_bool().unwrap_or(false),
        two_sided: case["two_sided"].as_bool().unwrap_or(false),
        ..Switches::default()
    };
    let plan = engine
        .plan_with(&it, &targets(&wanted), &blocked(&ids), switches)
        .unwrap_or_else(|e| panic!("{id}: the engine refuses the item: {e}"));
    for (t, info) in list(case, "targets").iter().zip(&plan.targets) {
        let side = if t["side"] == "prefix" { Kind::Prefix } else { Kind::Suffix };
        let pool = if t["pool"] == "base" { Section::Normal } else { Section::Desecrated };
        assert_eq!((info.side, info.section), (side, Some(pool)), "{id}: {}", t["alias"]);
    }
    for (blueprint, expect) in case["expect"].as_object().expect("`expect` is a table") {
        let (got, said) = (written(&plan, blueprint), expected(expect));
        if got != said {
            out.push(format!("{id} / {blueprint}:\n  {got:#?}\n  the case says {said:#?}"));
        }
        let slam = format!("add-wanted null {ORB} [{OMEN}]");
        offered += got.iter().filter(|line| **line == slam).count();
    }
    // The case's hardest target, an input of the model, which has no weights,
    // is the one the engine binds.
    let hardest = "essence-desecrate-double-slam";
    if let Some(r) = plan.routes.iter().find(|r| r.blueprint == hardest) {
        let steps = &engine.blueprint(hardest).unwrap().blueprint().steps;
        let binds = |s: &&ch_engine::ch_blueprint::Step| {
            s.bind.as_ref().map(|b| *b.get_ref()) == Some(Binding::Hardest)
        };
        for step in steps.iter().map(|s| s.get_ref()).filter(binds) {
            let bound = r.bindings.get(step.id.get_ref()).map(String::as_str);
            if bound.is_some_and(|bound| bound != real(text(&case["hardest"])).0) {
                out.push(format!("{id}: {bound:?} is the hardest, not {}", case["hardest"]));
            }
        }
    }
    (out, offered)
}

/// Parity: each rule case of `two-sided-cases.json` on an item with those
/// modifiers, with the craft's switch as the case has it, previews what the
/// model records; and each choice is the model's.
#[test]
fn two_sided_cases_match_the_model() {
    let engine = shipped();
    let file = cases();
    let all = list(&file, "cases");
    assert!(all.len() >= 14, "{} cases", all.len());
    // One thread for each: a debug build is slow at planning.
    let results: Vec<(Vec<String>, usize)> = std::thread::scope(|scope| {
        let engine = &engine;
        let run: Vec<_> = all.iter().map(|c| scope.spawn(move || compare(engine, c))).collect();
        run.into_iter().map(|t| t.join().expect("a case panicked")).collect()
    });
    let out: Vec<String> = results.iter().flat_map(|(out, _)| out.clone()).collect();
    assert!(out.is_empty(), "{} difference(s):\n{}", out.len(), out.join("\n"));
    assert!(results.iter().any(|(_, offered)| *offered > 0), "no case has the slam");

    let worth = |v: &Value| PlanWorth {
        cost: v["cost"].as_f64(),
        chance: v["chance"].as_f64(),
    };
    let choices = list(&file, "choices");
    assert!(!choices.is_empty(), "the case file has no choice");
    for c in choices {
        let got = two_sided_is_better(worth(&c["one"]), worth(&c["two"]));
        assert_eq!(Some(got), c["expect"].as_bool(), "{}", c["id"]);
    }
}

/// `5/77` as a number.
fn fraction(v: &Value) -> f64 {
    let (n, d) = text(v).split_once('/').unwrap_or((text(v), "1"));
    n.parse::<f64>().unwrap() / d.parse::<f64>().unwrap()
}

/// One side's pool of a figure case: id, weight, hits and families.
type OwnPool = Vec<(String, u64, u64, Vec<String>)>;

fn own_pool(case: &Value, side: &str) -> OwnPool {
    let families = |m: &Value| match m.get("families") {
        Some(_) => list(m, "families").iter().map(|f| text(f).to_string()).collect(),
        None => Vec::new(),
    };
    let of = |m: &Value| {
        let hits = m.get("hits").map_or(0, |h| h.as_u64().unwrap());
        (text(&m["id"]).to_string(), m["weight"].as_u64().unwrap(), hits, families(m))
    };
    list(case, side).iter().map(of).collect()
}

fn pool(own: &OwnPool) -> Vec<PoolMod<'_>> {
    own.iter()
        .map(|(id, weight, hits, families)| PoolMod {
            id,
            weight: *weight,
            hits: *hits,
            families,
        })
        .collect()
}

fn close(got: f64, want: f64) -> bool {
    (got - want).abs() < 1e-9
}

/// Parity: the figures of every pair of pools in the case file are the
/// model's exact fractions.
#[test]
fn two_sided_figures_match_the_case_file() {
    let file = cases();
    let figures = list(&file, "figures");
    assert!(figures.len() >= 4, "{} figure cases", figures.len());
    for case in figures {
        let id = text(&case["id"]);
        let (prefixes, suffixes) = (own_pool(case, "prefixes"), own_pool(case, "suffixes"));
        let got = two_draws(&pool(&prefixes), &pool(&suffixes));
        let want = &case["expect"];
        let each = want["each"].as_object().expect("`each` is a table");
        assert_eq!(got.each.len(), each.len(), "{id}: {got:?}");
        for (target, chance) in each {
            assert!(close(got.each[target], fraction(chance)), "{id}: {target}: {got:?}");
        }
        assert!(close(got.at_least_one, fraction(&want["at_least_one"])), "{id}: {got:?}");
        assert!(close(got.both, fraction(&want["both"])), "{id}: {got:?}");
        // From the other side's end the figures are the same.
        let turned = two_draws(&pool(&suffixes), &pool(&prefixes));
        assert!(close(got.both, turned.both), "{id}: {got:?} against {turned:?}");
    }
}

/// Target: a family on both sides changes the second draw, so the figures are
/// not a product of two chances; the same pools with no shared family are, and
/// the order then does not matter.
#[test]
fn a_family_on_both_sides_changes_the_second_draw() {
    let file = cases();
    let case = list(&file, "figures")
        .iter()
        .find(|c| c["id"] == "a-family-on-both-sides")
        .expect("the case with a shared family");
    let (prefixes, suffixes) = (own_pool(case, "prefixes"), own_pool(case, "suffixes"));
    let shared = two_draws(&pool(&prefixes), &pool(&suffixes));
    assert!(close(shared.both, 0.3), "{shared:?}");
    let apart = |own: OwnPool| -> OwnPool {
        let own = own.into_iter();
        own.map(|(id, weight, hits, _)| (id.clone(), weight, hits, vec![id])).collect()
    };
    let (prefixes, suffixes) = (apart(prefixes), apart(suffixes));
    let own = two_draws(&pool(&prefixes), &pool(&suffixes));
    // A is 1 of 2 prefixes and B 1 of 3 suffixes.
    assert!(close(own.each["A"], 1.0 / 2.0) && close(own.each["B"], 1.0 / 3.0), "{own:?}");
    assert!(close(own.both, 1.0 / 6.0), "{own:?}");
    assert!(close(own.at_least_one, 1.0 - 1.0 / 2.0 * 2.0 / 3.0), "{own:?}");
}

/// Data guard: in the shipped data only Jewels have a family in the ordinary
/// pool of both sides, so on every class the slam is planned on the two draws
/// do not touch each other. A refresh that changes this changes what the
/// chain counts: it follows a filler as a modifier of no family.
#[test]
fn only_jewels_have_a_family_on_both_sides() {
    let classes = &ch_data::index().classes;
    assert!(classes.len() > 20, "{} classes", classes.len());
    for i in 0..classes.len() {
        let data = ch_data::embedded_class(i);
        let families = |kind: Kind| -> BTreeSet<&str> {
            data.mods
                .iter()
                .filter(|m| m.section == Section::Normal && m.kind == kind)
                .flat_map(|m| m.family.iter().map(String::as_str))
                .collect()
        };
        let (prefix, suffix) = (families(Kind::Prefix), families(Kind::Suffix));
        assert!(!prefix.is_empty() && !suffix.is_empty(), "{}", data.class);
        let both: Vec<&str> = prefix.intersection(&suffix).copied().collect();
        // The control: the check does find the jewels' two.
        let known: &[&str] = match data.class.as_str() {
            "Jewels" => &["HazardRearmChance", "ImpaleSurpassingChanceExtraction"],
            _ => &[],
        };
        assert_eq!(both, known, "{}", data.class);
    }
}

/// A constructed price for everything a route may spend, no market's: `rest`
/// for each, `greater` for Omen of Greater Exaltation.
fn prices(rest: f64, greater: f64) -> PriceBook {
    let of = |id: &str| if id == OMEN { greater } else { rest };
    PriceBook::new(CATALOGUE.iter().map(|e| (e.id.to_string(), of(e.id))).collect()).unwrap()
}

/// The gloves with more modifiers: `prefix` after their prefixes, `suffix`
/// after their suffixes.
fn mitts_with(prefix: &str, suffix: &str) -> Item {
    let text = item_text(MITTS).replace("\r\n", "\n");
    let at = text.find("{ Suffix Modifier").expect("a suffix");
    parse(&format!("{}{prefix}{}{suffix}", &text[..at], &text[at..]))
}

/// The gloves without their desecrated Dexterity: two free suffixes.
fn mitts_two_free_suffixes() -> Item {
    let text = item_text(MITTS).replace("\r\n", "\n");
    let at = text.find("{ Desecrated Suffix Modifier").expect("the desecrated suffix");
    parse(&text[..at])
}

/// The gloves without their crafted Life: two free prefixes.
fn mitts_two_free_prefixes() -> Item {
    let text = item_text(MITTS).replace("\r\n", "\n");
    let at = text.find("{ Crafted Prefix Modifier").expect("the crafted prefix");
    let end = text.find("{ Suffix Modifier").expect("a suffix");
    parse(&format!("{}{}", &text[..at], &text[end..]))
}

/// Target: the owner's gloves give the four figures worked by hand in the spec
/// from pools of 15400 and 24400 weight, and the step's odds are at least one,
/// their basis naming both draws, the weights and the inference.
#[test]
fn the_owners_mitts_give_the_four_figures() {
    let started = clean()
        .start_with(ROUTE, &item(MITTS), &targets(MITTS_LIST), &[], ON)
        .unwrap();
    let step = &started.route.steps[0];
    assert!(is_slam(step), "{step:?}");
    let shown = step.two_sided.as_ref().expect("its figures");
    let each: Vec<(&str, f64)> = shown.each.iter().map(|t| (t.target.as_str(), t.percent)).collect();
    let wanted = [
        (ARMOUR, 500.0 / 77.0),
        (LEECH, 500.0 / 122.0),
        (FIRE, 500.0 / 122.0),
    ];
    assert_eq!(each.len(), wanted.len(), "{each:?}");
    for (got, want) in each.iter().zip(wanted) {
        assert!(got.0 == want.0 && close(got.1, want.1), "{got:?}, not {want:?}");
    }
    assert!(close(shown.at_least_one, 9500.0 / 671.0), "{shown:?}");
    assert!(close(shown.both, 2500.0 / 4697.0), "{shown:?}");
    assert_eq!((shown.at_least_one * 1e4).round() / 1e4, 14.158);
    assert_eq!((shown.both * 1e4).round() / 1e4, 0.5323);

    let odds = step.odds.as_ref().unwrap();
    assert!(close(odds.percent().unwrap(), shown.at_least_one), "{odds:?}");
    let Odds::Known { basis, weights, .. } = odds else {
        panic!("{odds:?}");
    };
    for said in [
        "a prefix (1000 of 15400 weight",
        "a suffix (2000 of 24400 weight",
        "pre-1.0 weights from poe2db fetched 2026-12-24",
        "one on each side is inferred from the slot limits, not measured in game",
        FACT,
    ] {
        assert!(basis.contains(said), "{said:?} is not in {basis}");
    }
    assert!(!basis.contains("for each of the two modifiers added"), "{basis}");
    assert!(weights.poe2db.is_some() && !weights.overrides.is_empty(), "{weights:?}");

    // The control: every other step carries none, and a slam with two free
    // slots on its one side keeps the single draw's chance and its note.
    assert!(started.route.steps[1..].iter().all(|s| s.two_sided.is_none()));
    let two = clean()
        .start_with(ROUTE, &mitts_two_free_suffixes(), &targets(MITTS_LIST), &[], ON)
        .unwrap();
    let step = &two.route.steps[0];
    assert_eq!(used(step), (ORB, vec![OMEN, "omen-of-dextral-exaltation"]));
    assert_eq!(step.two_sided, None);
    let Some(Odds::Known { basis, .. }) = &step.odds else {
        panic!("{:?}", step.odds);
    };
    assert!(basis.contains("for each of the two modifiers added"), "{basis}");
}

/// Target: what the slam misses is taken off and only that side slammed again:
/// after a miss on both, both are, and the slam comes again. A use that adds
/// anything but two modifiers is not what the step does.
#[test]
fn a_miss_on_either_or_both_sides_is_followed() {
    let engine = clean();
    let before = item(MITTS);
    let start = || {
        let started = engine.start_with(ROUTE, &before, &targets(MITTS_LIST), &[], ON);
        let guide = started.unwrap().guide;
        assert_eq!(guide.step, SLAM);
        guide
    };
    let (hit_p, hit_s) = (line("p3"), line("s2"));
    let (miss_p, miss_s) = (line("j-p1"), SPEED_LINE);
    // What the step after `after` is, and the one after that on `then`.
    let follow = |after: &Item, then: Option<&Item>| -> (OutcomeKind, StepView, Option<StepView>) {
        let mut guide = start();
        let out = observe(&engine, &mut guide, &before, after);
        assert!(guide.two_sided, "the guide keeps the switch");
        let next = next_step(&out.next).clone();
        let later = then.map(|then| {
            let out = observe(&engine, &mut guide, after, then);
            assert_eq!(out.result, OutcomeKind::Hit, "{out:?}");
            next_step(&out.next).clone()
        });
        (out.result, next, later)
    };
    let removal = |step: &StepView, side: Side| {
        assert_eq!((step.goal, step.side), (Goal::RemoveUnwanted, Some(side)), "{step:?}");
    };

    // The prefix landed: the suffix alone goes and is slammed alone, with no
    // side omen, as the prefix side is full.
    let (result, next, later) =
        follow(&mitts_with(hit_p, miss_s), Some(&mitts_with(hit_p, "")));
    assert_eq!(result, OutcomeKind::Hit);
    removal(&next, Side::Suffix);
    let later = later.unwrap();
    assert_eq!((later.id.as_str(), later.side), ("side-slam", Some(Side::Suffix)));
    assert_eq!(used(&later), (ORB, vec![]));

    // The suffix landed: the same for the prefix.
    let (result, next, later) =
        follow(&mitts_with(miss_p, hit_s), Some(&mitts_with("", hit_s)));
    assert_eq!(result, OutcomeKind::Hit);
    removal(&next, Side::Prefix);
    let later = later.unwrap();
    assert_eq!((later.id.as_str(), later.side), ("side-slam", Some(Side::Prefix)));
    assert_eq!(used(&later), (ORB, vec![]));

    // Neither landed: one side is cleaned, then the other, then the slam.
    let (result, next, _) = follow(&mitts_with(miss_p, miss_s), None);
    assert_eq!(result, OutcomeKind::Miss);
    let side = next.side.expect("a side");
    removal(&next, side);
    let (half, other) = match side {
        Side::Prefix => (mitts_with("", miss_s), Side::Suffix),
        Side::Suffix => (mitts_with(miss_p, ""), Side::Prefix),
    };
    let mut guide = start();
    observe(&engine, &mut guide, &before, &mitts_with(miss_p, miss_s));
    let out = observe(&engine, &mut guide, &mitts_with(miss_p, miss_s), &half);
    removal(next_step(&out.next), other);
    let out = observe(&engine, &mut guide, &half, &before);
    assert!(is_slam(next_step(&out.next)), "{:?}", out.next);

    // Both landed: only the third target is left, on no free slot.
    let (result, next, _) = follow(&mitts_with(hit_p, hit_s), None);
    assert_eq!(result, OutcomeKind::Hit);
    assert_eq!(next.goal, Goal::RemoveDesecrated);

    // One modifier, or none of the two: the guide says so and waits.
    for one in [mitts_with(hit_p, ""), mitts_with("", miss_s)] {
        let mut guide = start();
        let out = observe(&engine, &mut guide, &before, &one);
        assert_eq!(out.result, OutcomeKind::Unexpected, "{out:?}");
        assert!(out.reasons.iter().any(|r| r.contains("adds 2 modifier(s)")), "{:?}", out.reasons);
    }
}

/// The plan `plan_priced` keeps for [`ROUTE`], and its two plans' cost per
/// finished item.
fn chosen(book: Option<&PriceBook>, base: Option<BasePrice>) -> (Route, [Option<f64>; 2]) {
    let engine = clean();
    let (mitts, wanted) = (item(MITTS), targets(MITTS_LIST));
    let plan = engine
        .plan_priced(&mitts, &wanted, &[], Switches::default(), book, base)
        .unwrap();
    let kept = route(&plan, ROUTE).clone();
    let costs = [Switches::default(), ON].map(|switches| {
        let plan = engine.plan_with(&mitts, &wanted, &[], switches).unwrap();
        let r = route(&plan, ROUTE);
        // The route kept is one of the two, whole.
        if r.two_sided == kept.two_sided {
            assert_eq!(r, &kept);
        }
        let cost = route_cost(&r.chance, book?, base);
        cost.per_item.filter(|_| cost.complete)
    });
    (kept, costs)
}

/// Target: with everything priced the cheaper of the two plans is kept, both
/// ways round, the base price counted; the prices are constructed.
#[test]
fn prices_on_take_the_cheaper_plan() {
    let base = BasePrice::new(300.0).unwrap();
    let mut taken = Vec::new();
    for (greater, base) in [(10.0, None), (10.0, Some(base)), (100.0, None)] {
        let (kept, costs) = chosen(Some(&prices(10.0, greater)), base);
        let [Some(one), Some(two)] = costs else {
            panic!("{costs:?}");
        };
        assert_eq!(kept.two_sided, two < one, "one side {one}, two-sided {two}");
        assert_eq!(is_slam(&kept.steps[0]), kept.two_sided);
        taken.push(kept.two_sided);
    }
    assert_eq!(taken, [true, true, false], "a dear Omen of Greater Exaltation is not worth it");
}

/// Target: with no prices the likelier plan is kept. The gloves' two both
/// finish for certain, a tie, which stays one side at a time; no real item with
/// two known chances apart was found, so that half is the choice alone.
#[test]
fn prices_off_take_the_likelier_plan_and_a_tie_stays_one_sided() {
    let (kept, _) = chosen(None, None);
    assert!(close(kept.chance.chance.unwrap(), 1.0), "{:?}", kept.chance);
    assert!(!kept.two_sided && !kept.steps.iter().any(is_slam));
    let on = plan_on(&item(MITTS), MITTS_LIST, &[], ON);
    assert!(close(route(&on, ROUTE).chance.chance.unwrap(), 1.0), "a tie");

    let worth = |cost, chance| PlanWorth { cost, chance };
    let better = |one, two| two_sided_is_better(worth(None, one), worth(None, two));
    assert!(better(Some(0.4), Some(0.5)));
    assert!(!better(Some(0.5), Some(0.4)));
    assert!(!better(Some(0.5), Some(0.5)) && !better(None, Some(1.0)) && !better(Some(0.0), None));
}

/// Target: with Omen of Greater Exaltation unpriced neither plan is fully
/// priced (one side at a time spends it too, on a side with two free slots),
/// so the chances are compared, and the tie keeps one side at a time, though
/// with a price the same omen is worth it.
#[test]
fn an_unpriced_omen_compares_by_finish_chance() {
    let full = prices(10.0, 10.0);
    let without = |id: &str| {
        let ids = CATALOGUE.iter().map(|e| e.id).filter(|x| *x != id);
        PriceBook::new(ids.map(|x| (x.to_string(), full.get(x).unwrap())).collect()).unwrap()
    };
    let (kept, costs) = chosen(Some(&without(OMEN)), None);
    assert_eq!(costs, [None, None]);
    assert!(!kept.two_sided);
    let (kept, _) = chosen(Some(&full), None);
    assert!(kept.two_sided, "the control");
}

/// Target: the guide keeps the switch it was started with, and one saved
/// before the switch existed has it off and writes none.
#[test]
fn a_guide_saved_before_the_slam_has_it_off() {
    let start = |switches| {
        let (mitts, wanted) = (item(MITTS), targets(MITTS_LIST));
        clean().start_with(ROUTE, &mitts, &wanted, &[], switches).unwrap()
    };
    let started = start(ON);
    assert!(started.route.two_sided && started.guide.two_sided);
    let saved = serde_json::to_value(&started.guide).unwrap();
    assert_eq!(saved["two_sided"], true);
    let kept: Guide = serde_json::from_value(saved.clone()).unwrap();
    assert_eq!(kept.switches(), ON);
    assert!(is_slam(&clean().current(&kept, &item(MITTS)).unwrap()));

    let mut old = saved;
    old.as_object_mut().unwrap().remove("two_sided");
    let old: Guide = serde_json::from_value(old).unwrap();
    assert!(!old.two_sided);
    let off = start(Switches::default());
    for value in [
        serde_json::to_value(&old).unwrap(),
        serde_json::to_value(&off.guide).unwrap(),
        serde_json::to_value(&off.route).unwrap(),
    ] {
        assert!(value.get("two_sided").is_none(), "{value}");
    }
}

/// The owner's gloves plan in under a second with the switch chosen by price,
/// both plans of every route made. A release build only: `cargo test --release
/// -p ch-engine --test two_sided -- --ignored --nocapture`.
#[test]
#[ignore = "a time, for a release build"]
fn the_owners_mitts_plan_in_under_a_second() {
    let engine = shipped();
    let mitts = item(MITTS);
    let wanted = targets(MITTS_LIST);
    let book = prices(10.0, 10.0);
    let time = |f: &dyn Fn()| {
        let from = std::time::Instant::now();
        f();
        from.elapsed()
    };
    // The control: what is timed does plan the slam.
    let plan = engine
        .plan_priced(&mitts, &wanted, &[], Switches::default(), Some(&book), None)
        .unwrap();
    assert!(route(&plan, ROUTE).two_sided);
    let whole = (0..3).map(|_| {
        time(&|| {
            let on = Switches::default();
            engine.plan_priced(&mitts, &wanted, &[], on, Some(&book), None).unwrap();
        })
    });
    let whole = whole.min().unwrap();
    let mut each = Vec::new();
    for r in &plan.routes {
        for (switches, said) in [(Switches::default(), "one side"), (ON, "two-sided")] {
            let took = time(&|| {
                let _ = engine.start_with(&r.blueprint, &mitts, &wanted, &[], switches);
            });
            each.push(format!("{} {said}: {took:?}", r.blueprint));
        }
    }
    println!("the whole plan {whole:?}\n{}", each.join("\n"));
    assert!(whole.as_secs_f64() < 1.0, "{whole:?}\n{}", each.join("\n"));
}

fn line(alias: &str) -> &'static str {
    MODS.iter().find(|(a, _)| *a == alias).expect("in the table").1
}

/// Target: with the switch on the slam is the gloves' first step; with any
/// other number of free slots on a side it is not taken, and its guard says
/// so.
#[test]
fn other_free_slots_refuse_the_two_sided_slam() {
    let mitts = item(MITTS);
    let plan = plan_on(&mitts, MITTS_LIST, &[], ON);
    let first = &route(&plan, ROUTE).steps[0];
    assert!(is_slam(first), "{first:?}");
    // Every target either side misses, on no side.
    assert_eq!(first.targets, [ARMOUR, LEECH, FIRE]);
    for (it, free) in [
        (mitts_two_free_suffixes(), "one prefix, two suffixes"),
        (mitts_two_free_prefixes(), "two prefixes, one suffix"),
        (mitts_with(line("p3"), ""), "no prefix, one suffix"),
        (mitts_with("", line("s2")), "one prefix, no suffix"),
    ] {
        let plan = plan_on(&it, MITTS_LIST, &[], ON);
        let r = route(&plan, ROUTE);
        assert!(!is_slam(&r.steps[0]), "{free}: {:?}", r.steps[0]);
        if !r.steps.iter().any(is_slam) {
            assert_eq!(
                passed_over(r),
                "its guard does not hold (not exactly one free slot on each side)",
                "{free}"
            );
        }
    }
}

/// Target: a missing target the orb cannot place at its floor, or that
/// another step owns, refuses the slam, as the slam would fill its side's
/// slot; and so do an item the orb places nothing on and an unrevealed
/// modifier.
#[test]
fn a_target_the_orb_cannot_place_refuses_the_two_sided_slam() {
    let first = |it: &Item, list: &List, ids: &[&str]| -> (bool, String) {
        let plan = plan_on(it, list, ids, ON);
        let r = route(&plan, ROUTE);
        if is_slam(&r.steps[0]) {
            return (true, String::new());
        }
        (false, passed_over(r).to_string())
    };
    let present = &MITTS_LIST[..4];
    let with = |id: &'static str| -> Vec<(&'static str, Option<u32>)> {
        present.iter().copied().chain([(id, None)]).collect()
    };
    // The control: Leech alone on the suffix side.
    assert_eq!(first(&item(MITTS), &with(LEECH), &[]), (true, String::new()));

    // A desecrated-pool target: only a desecration places it.
    let ailments = "desecrated-suffix-increased-magnitude-of-ailments-you-inflict";
    let (_, why) = first(&item(MITTS), &with(ailments), &[]);
    assert_eq!(why, format!("the orb cannot place `{ailments}`"));

    // A modifier of the target's family on the item keeps it out of the add:
    // the gloves' desecrated Dexterity as one of Strength and Dexterity.
    let held = item_text(MITTS).replace("\r\n", "\n").replace(line("j-s1"), line("w-s1"));
    let (_, why) = first(&parse(&held), &with("suffix-to-strength"), &[]);
    assert_eq!(why, "the orb cannot place `suffix-to-strength`");
    assert!(first(&item(MITTS), &with("suffix-to-strength"), &[]).0, "the control");

    // Under item level 50 the Perfect Exalted Orb's Minimum Modifier Level.
    let low = |level: u32| {
        let text = item_text(MITTS).replace("Item Level: 81", &format!("Item Level: {level}"));
        let list: Vec<_> = MITTS_LIST.iter().map(|(id, _)| (*id, None)).collect();
        first(&parse(&text), &list, &[])
    };
    assert!(low(50).0, "the control: {:?}", low(50));
    let (offered, why) = low(49);
    assert!(!offered && why.contains("Minimum Modifier Level"), "{why}");

    // The orb and the omen blocked.
    for id in [ORB, OMEN] {
        let (_, why) = first(&item(MITTS), MITTS_LIST, &[id]);
        assert_eq!(why, "every alternative is blocked", "{id}");
    }

    // An unrevealed modifier on the item is revealed first.
    let unrevealed = item_text(MITTS).replace("\r\n", "\n").replace(line("j-s1"), line("u-s1"));
    let (_, why) = first(&parse(&unrevealed), MITTS_LIST, &[]);
    assert!(why.contains("unrevealed"), "{why}");
}
