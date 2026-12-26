//! The two-sided slam in a craft (docs/models/crafting-slots-spec.md, "The
//! two-sided slam"), through `App` with a fake shell whose hour of GGG's
//! exchange data is written here: with *Show average cost* off the owner's
//! gloves are slammed one side at a time, and with prices under which the
//! slam is cheaper the craft is planned with it and keeps it. No test reaches
//! the network.

mod common;

use std::path::Path;
use std::sync::Arc;

use ch_app::ch_engine::Target;
use ch_app::{App, CurrentStepView, GuideStatusView, PricesState, RouteView, View};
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

/// The gloves planned on [`ROUTE`], with *Show average cost* off, or on in an
/// hour ([`hour_at`]) where every item trades at [`HOUR_PRICE`] but those in
/// `prices`. With none there the slam is the gloves' cheaper plan.
fn planned(dir: &Path, shell: &FakeShell, prices: Option<&[(&str, f64)]>) -> (Arc<App>, View) {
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
    app.set_targets(&list());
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
