//! The two-sided slam in a craft (docs/models/crafting-slots-spec.md, "The
//! two-sided slam"), through `App` with a fake shell whose hour of GGG's
//! exchange data is written here: with *Show average cost* off the owner's
//! gloves are slammed one side at a time, and with prices under which the
//! slam is cheaper the craft is planned with it and keeps it, its step
//! showing what it may land (docs/crafting-helper/ui-design.md, the row
//! "Two-sided slam"). No test reaches the network.

mod common;

use std::path::Path;
use std::sync::{Arc, LazyLock};

use ch_app::ch_engine::Target;
use ch_app::{App, CurrentStepView, GuideStatusView, PricesState, RouteView, StepLineView, View};
use common::*;
use serde_json::json;

const ROUTE: &str = "rare-clean-then-slam";
const GREATER: &str = "Omen of Greater Exaltation";

/// The owner's gloves (2026-12-26): one prefix and one suffix slot free.
fn mitts() -> String {
    slots_item("rare-one-free-each-side")
}

/// Their targets at the app's floors: increased Armour, Leech and Fire
/// Resistance missing.
fn list() -> Vec<Target> {
    [
        ("prefix-to-armour", None),
        ("prefix-to-maximum-life", Some(3)),
        ("suffix-to-level-of-all-melee-skills", None),
        ("prefix-increased-armour", None),
        ("suffix-leech-of-physical-attack-damage-as-life", None),
        ("suffix-to-fire-resistance", None),
    ]
    .iter()
    .map(|(id, floor)| Target::new(*id, *floor))
    .collect()
}

/// The same with the floors the spec's figures are worked for, each chosen in
/// the list: Armour and Leech at tier 1, Fire Resistance at tier 2 or better.
/// Left "As high as possible" ([`list`]) the app also takes the tier an
/// essence adds, so more tiers count and the chances are higher.
fn best_tiers() -> Vec<Target> {
    let floors = [("prefix-increased-armour", 1), ("suffix-leech-of-physical-attack-damage-as-life", 1), ("suffix-to-fire-resistance", 2)];
    let floor = |id: &str| floors.iter().find(|(own, _)| *own == id).map(|(_, tier)| *tier);
    list().into_iter().map(|t| Target::new(t.mod_id.clone(), floor(&t.mod_id).or(t.floor))).collect()
}

/// The gloves planned on [`ROUTE`], with *Show average cost* off, or on in an
/// hour ([`hour_at`]) where every item trades at [`HOUR_PRICE`] but those in
/// `prices`. With none there the slam is the gloves' cheaper plan.
fn planned(dir: &Path, shell: &FakeShell, prices: Option<&[(&str, f64)]>) -> (Arc<App>, View) {
    planned_for(dir, shell, prices, &list())
}

/// [`planned`] for these targets.
fn planned_for(dir: &Path, shell: &FakeShell, prices: Option<&[(&str, f64)]>, targets: &[Target]) -> (Arc<App>, View) {
    if let Some(prices) = prices {
        shell.answer_feed(Ok(hour_at(prices, &[], &[])));
    }
    save_settings(dir, &json!({ "schema": 1, "show_cost": prices.is_some() }));
    let app = start(dir, shell);
    if prices.is_some() {
        wait_until("the prices", || {
            let prices = app.get_view().prices;
            prices.is_some_and(|p| p.state != PricesState::Asking)
        });
    }
    app.grab_text(Some(&mitts()));
    app.set_targets(targets);
    let view = app.choose_route(ROUTE);
    (app, view)
}

fn route(view: &View) -> &RouteView {
    let planning = view.craft.planning.as_ref().expect("planning");
    let preview = planning.preview.as_ref().expect("a preview");
    preview.route.as_ref().expect("a route")
}

fn current(view: &View) -> &CurrentStepView {
    let guiding = view.craft.guiding.as_ref().expect("guiding");
    assert_eq!(guiding.status, GuideStatusView::Active, "{:?}", guiding.reasons);
    guiding.step.as_ref().expect("a step")
}

/// The gloves with [`best_tiers`], whose cheaper plan is the slam: the views of
/// the preview, of the craft started from it, and after a slam that missed on
/// both sides. One run for every test that reads them, since each plans twice.
struct Slam {
    previewed: View,
    started: View,
    missed: View,
}

static SLAM: LazyLock<Slam> = LazyLock::new(|| {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let (app, previewed) = planned_for(tmp.path(), &shell, Some(&[]), &best_tiers());
    let started = app.accept_craft();
    let missed = app.grab_text(Some(&with_misses(true, true)));
    app.shutdown();
    Slam { previewed, started, missed }
});

/// The slam's step in [`SLAM`]: the preview's first and the guide's current.
fn slams() -> [&'static StepLineView; 2] {
    [&route(&SLAM.previewed).steps[0], &current(&SLAM.started).step]
}

/// The gloves' text with a missed prefix, a missed suffix, or both.
fn with_misses(prefix: bool, suffix: bool) -> String {
    let text = mitts().replace("\r\n", "\n");
    let at = text.find("{ Suffix Modifier").unwrap();
    let missed = "{ Prefix Modifier \"Hunter's\" (Tier: 3) — Attack }\n\
                  +300(237-346) to Accuracy Rating\n";
    let other = "{ Suffix Modifier \"of Renown\" (Tier: 1) — Attack, Speed }\n\
                 15(14-16)% increased Attack Speed\n";
    let (missed, other) = (if prefix { missed } else { "" }, if suffix { other } else { "" });
    format!("{}{missed}{}\n{other}", &text[..at], text[at..].trim_end())
}

/// Target: with prices under which the slam is the cheaper plan the preview's
/// first step is one Perfect Exalted Orb with Omen of Greater Exaltation, and
/// the craft started from it keeps that plan: after a miss on both sides both
/// are taken off and the slam comes again.
#[test]
fn a_two_sided_craft_keeps_its_plan_in_the_guide() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let (app, view) = planned(tmp.path(), &shell, Some(&[]));
    let slam = &route(&view).steps[0];
    assert_eq!(slam.uses, ["Perfect Exalted Orb", GREATER]);
    let first = slam.instruction.clone();
    assert!(first.starts_with(&format!("Perfect Exalted Orb with {GREATER} for ")), "{first}");
    assert!(slam.cost.is_some(), "{slam:?}");
    let detail = slam.odds_detail.as_deref().unwrap();
    assert!(detail.contains("not measured in game"), "{detail}");

    let view = app.accept_craft();
    assert_eq!(current(&view).step.instruction, first);
    let view = app.grab_text(Some(&with_misses(true, true)));
    let removes = |view: &View| {
        let uses = &current(view).step.uses;
        assert!(uses.iter().any(|u| u == "Orb of Annulment"), "{uses:?}");
        uses.iter().any(|u| u == "Omen of Sinistral Annulment")
    };
    let prefix_first = removes(&view);
    let view = app.grab_text(Some(&with_misses(!prefix_first, prefix_first)));
    assert_ne!(removes(&view), prefix_first, "the other side");
    let view = app.grab_text(Some(&mitts()));
    assert_eq!(current(&view).step.instruction, first);
    app.shutdown();
}

/// The control: the same hour with a dear Omen of Greater Exaltation plans the
/// gloves one side at a time.
#[test]
fn a_dear_omen_plans_the_mitts_one_side_at_a_time() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let (app, view) = planned(tmp.path(), &shell, Some(&[("omen-of-greater-exaltation", 300.0)]));
    assert_eq!(
        route(&view).steps[0].uses,
        ["Perfect Exalted Orb", "Omen of Dextral Exaltation"]
    );
    app.shutdown();
}

/// Baseline: with the cost off both plans of the gloves finish for certain, a
/// tie, so the craft slams one side at a time, as it did before the slam
/// existed, in the preview and once it is started.
#[test]
fn the_mitts_with_the_cost_off_plan_one_side_at_a_time_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let shell = FakeShell::default();
    let (app, view) = planned(tmp.path(), &shell, None);
    let first = "Perfect Exalted Orb with Omen of Dextral Exaltation for Leech #% of Physical Attack \
                 Damage as Life or +#% to Fire Resistance";
    let steps = &route(&view).steps;
    assert_eq!(steps[0].instruction, first);
    assert_eq!(steps[0].uses, ["Perfect Exalted Orb", "Omen of Dextral Exaltation"]);
    assert!(steps.iter().all(|s| !s.uses.iter().any(|u| u == GREATER)), "{steps:?}");
    let view = app.accept_craft();
    let guiding = view.craft.guiding.as_ref().expect("guiding");
    assert_eq!(guiding.step.as_ref().expect("a step").step.instruction, first);
    app.shutdown();
}

/// Target: the slam is tied to no side, so its instruction names both sides'
/// targets, each with its own.
#[test]
fn a_two_sided_slam_names_each_target_with_its_side() {
    for step in slams() {
        assert_eq!(
            step.instruction,
            "Perfect Exalted Orb with Omen of Greater Exaltation for #% increased Armour (prefix), \
             Leech #% of Physical Attack Damage as Life (suffix) or +#% to Fire Resistance (suffix)"
        );
        assert_eq!(step.targets.len(), 3, "{:?}", step.targets);
    }
}

/// Target: under the odds, the chance of each target, of at least one and of
/// one on each side (docs/models/crafting-slots-spec.md, "The two-sided slam":
/// 5/77, 5/122 twice, 95/671 and 25/4697), and that one modifier landing on
/// each side is inferred, in the preview's step and the guide's alike. The
/// step's odds are at least one.
#[test]
fn a_two_sided_slam_shows_its_four_figures_and_the_inference() {
    for step in slams() {
        let line = step.two_sided.as_ref().expect("the slam's line");
        assert_eq!(
            line.chances,
            "#% increased Armour (prefix): ~6.5%; Leech #% of Physical Attack Damage as Life \
             (suffix): ~4.1%; +#% to Fire Resistance (suffix): ~4.1%; at least one target: ~14%; \
             one on each side: under 1%."
        );
        assert_eq!(
            line.inferred,
            "That one modifier lands on each side is inferred from the slot limits, not measured \
             in game."
        );
        assert_eq!(line.both, "under 1%");
        assert_eq!(step.odds.as_deref(), Some("~14%"));
    }
}

/// Target: the overlay's odds row leads with at least one (`any`), then both,
/// then the tries, so its ellipsis cuts the tries: `under 1%` is `<1%` there,
/// which leaves the ellipsis its room. No row more than before.
#[test]
fn the_overlay_leads_with_at_least_one_then_both() {
    let [_, step] = slams();
    let tries = step.tries.as_deref().expect("the slam is retried");
    let tries = tries.strip_prefix("On average ").and_then(|t| t.strip_suffix(" tries."));
    let guide = SLAM.started.overlay.guide.as_ref().expect("the overlay's guide");
    assert_eq!(
        guide.odds,
        Some(format!("~14% any, <1% both, on average {} tries", tries.unwrap()))
    );
    assert!(!guide.odds_warning);
    assert_eq!(guide.instruction, step.instruction);
    // The figures of each target stay in the craft window.
    let row = serde_json::to_string(guide).unwrap();
    assert!(!row.contains("~6.5%") && !row.contains("inferred"), "{row}");
}

/// Baseline: a step without the slam sends no such field, and the overlay's
/// odds are the percent and the tries, as before the slam existed: the gloves
/// slammed one side at a time with the cost off and with a dear omen, and the
/// clean-up after a slam that missed. The control: the slam's own view has it.
#[test]
fn a_step_without_the_slam_shows_no_two_sided_line_baseline() {
    let sent = |view: &View| serde_json::to_string(view).unwrap();
    let dear = [("omen-of-greater-exaltation", 300.0)];
    for prices in [None, Some(&dear[..])] {
        let tmp = tempfile::tempdir().unwrap();
        let shell = FakeShell::default();
        let (app, view) = planned(tmp.path(), &shell, prices);
        assert!(!sent(&view).contains("two_sided"), "{prices:?}");
        let view = app.accept_craft();
        assert!(!sent(&view).contains("two_sided"), "{prices:?}");
        let step = &current(&view).step;
        let odds = view.overlay.guide.as_ref().and_then(|g| g.odds.clone()).unwrap();
        let percent = step.odds.as_deref().unwrap();
        assert!(odds.starts_with(&format!("{percent}, on average ")), "{odds}");
        assert!(!odds.contains("both") && !odds.contains("any"), "{odds}");
        app.shutdown();
    }

    for view in [&SLAM.previewed, &SLAM.started] {
        assert_eq!(sent(view).matches("\"two_sided\":{").count(), 1, "the slam alone");
    }
    assert!(!sent(&SLAM.missed).contains("two_sided"), "{:?}", current(&SLAM.missed).step);
}
