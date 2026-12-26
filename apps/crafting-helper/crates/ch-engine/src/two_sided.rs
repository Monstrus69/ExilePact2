//! The two-sided slam (docs/models/crafting-slots-spec.md, "The two-sided
//! slam"): a Perfect Exalted Orb with Omen of Greater Exaltation on a rare
//! with one free prefix and one free suffix, a target missing on each side.
//! When it is on offer, what it may land ([`TwoSided`]), and the choice, by
//! price and chance, between a route's plan with it and without.
//!
//! That one modifier lands on each side is inferred from the slot limits,
//! not measured in game (`greater-one-each-side`).

use std::collections::BTreeMap;

use ch_blueprint::catalogue::OmenChange;
use ch_blueprint::{Goal, Order, Step};
use ch_data::{Kind, Odds, Pool};
use ch_item::Item;
use serde::Serialize;

use crate::catalysing::cost_of;
use crate::chain::TOLERANCE;
use crate::context::{Ctx, Refusal, State, Switches, Target};
use crate::cost::{BasePrice, PriceBook};
use crate::engine::Engine;
use crate::last_resort;
use crate::odds::{add_chance, has_omen_change, with_basis_note, MARK_NO_FAMILY};
use crate::route::{route_for, ChosenAction, Plan, Route};
use crate::slots::{Slots, SIDES};

/// The class the slam is never planned on.
const JEWELS: &str = "Jewels";
/// The Perfect Exalted Orb's Minimum Modifier Level, and so the lowest item
/// level it places anything at.
const MIN_ITEM_LEVEL: u32 = 50;
/// What the slam spends.
const ORB: &str = "perfect-exalted-orb";
const OMEN: &str = "omen-of-greater-exaltation";
/// How the odds of the slam say what they rest on, the fact id last.
const INFERRED: &str = "one on each side is inferred from the slot limits, not measured in game \
                        (greater-one-each-side)";
/// Why the step is not taken with the switch off: no route shows it.
const SWITCH_OFF: &str = "the craft's two-sided switch is off";

/// Whether a blueprint's step is the slam: an `add-wanted` step guarded by
/// `one_free_each_side = true`.
pub(crate) fn is_slam(step: &Step) -> bool {
    let guard = step.guard.as_ref().map(|g| g.get_ref());
    *step.goal.get_ref() == Goal::AddWanted
        && guard
            .and_then(|g| g.one_free_each_side.as_ref())
            .is_some_and(|b| *b.get_ref())
}

/// The one unrestricted exalt that takes no reserved slot ("The unrestricted
/// exalt" in the spec): two adds, one free slot on each side.
pub(crate) fn adds_one_each_side(step: &Step, action: &ChosenAction, slots: &Slots) -> bool {
    is_slam(step) && has_omen_change(action, OmenChange::AddTwo) && slots.one_free_each_side()
}

/// Whether a modifier on the item keeps target `t` out of every add.
fn family_on_item(ctx: &Ctx, st: &State, t: usize) -> bool {
    st.mods
        .iter()
        .flat_map(|m| &m.family)
        .any(|f| ctx.targets[t].family.contains(f))
}

/// Why the slam is not on offer on the item, or `None`: the spec's conditions
/// but for the free slots, which its guard reads, and the blocked list. `can`
/// are the missing targets the step may place.
pub(crate) fn problem(ctx: &Ctx, st: &State, can: &[usize]) -> Option<String> {
    if !ctx.two_sided {
        return Some(SWITCH_OFF.to_string());
    }
    if ctx.data.class == JEWELS {
        return Some("it is not planned on a jewel".to_string());
    }
    if ctx.item_level < MIN_ITEM_LEVEL {
        return Some(format!(
            "the item level is under the orb's Minimum Modifier Level, {MIN_ITEM_LEVEL}"
        ));
    }
    if st.has_unrevealed() {
        return Some("an unrevealed modifier is on the item".to_string());
    }
    let missing = st.missing(ctx.targets.len());
    let on = |side: Kind| missing.iter().any(|&t| ctx.targets[t].side == side);
    if !SIDES.into_iter().all(on) {
        return Some("a side misses no target".to_string());
    }
    let asks = last_resort::to_place(ctx, st);
    let cannot: Vec<String> = missing
        .iter()
        .filter(|t| !can.contains(t) || !asks.contains(t) || family_on_item(ctx, st, **t))
        .map(|&t| format!("`{}`", ctx.targets[t].mod_id))
        .collect();
    (!cannot.is_empty()).then(|| format!("the orb cannot place {}", cannot.join(", ")))
}

/// What the slam may land ([`crate::StepView::two_sided`]), in percent, 0 to
/// 100. The step's own odds are `at_least_one`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TwoSided {
    /// Each target it may land with its chance to, at its floor or better:
    /// by data modifier id, in target order.
    pub each: Vec<TargetChance>,
    /// That a target lands on at least one side.
    pub at_least_one: f64,
    /// That a target lands on each side, whichever ones where a side misses
    /// several.
    pub both: f64,
}

/// One target's chance in [`TwoSided::each`], in percent.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TargetChance {
    /// The target's data modifier id.
    pub target: String,
    pub percent: f64,
}

/// One modifier of a side's pool, as [`two_draws`] reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct PoolMod<'a> {
    pub id: &'a str,
    /// Its weight at the levels the orb draws from.
    pub weight: u64,
    /// The part of `weight` that is a missing target at its floor or better;
    /// 0 for any other modifier.
    pub hits: u64,
    pub families: &'a [String],
}

/// The slam's chances, 0 to 1 ([`two_draws`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TwoDraws {
    /// By the id of every modifier with `hits`.
    pub each: BTreeMap<String, f64>,
    pub at_least_one: f64,
    pub both: f64,
}

/// The slam's figures from the two sides' pools: the first modifier is drawn
/// from both together, by weight, the second from the other side's, less every
/// one that shares a family with the first. Summed over both orders and every
/// first modifier, never a product of two chances. A side whose pool the first
/// one empties adds nothing.
pub fn two_draws(prefixes: &[PoolMod], suffixes: &[PoolMod]) -> TwoDraws {
    let sum = |pool: &[PoolMod], of: fn(&PoolMod) -> u64| pool.iter().map(of).sum::<u64>() as f64;
    let everything = sum(prefixes, |m| m.weight) + sum(suffixes, |m| m.weight);
    let mut out = TwoDraws::default();
    if everything == 0.0 {
        return out;
    }
    let mut none = 0.0;
    for (pool, other) in [(prefixes, suffixes), (suffixes, prefixes)] {
        for first in pool {
            let here = first.weight as f64 / everything;
            let hit = first.hits as f64 / everything;
            let left: Vec<PoolMod> = other
                .iter()
                .filter(|m| !m.families.iter().any(|f| first.families.contains(f)))
                .cloned()
                .collect();
            let weight = sum(&left, |m| m.weight);
            let then = if weight > 0.0 {
                sum(&left, |m| m.hits) / weight
            } else {
                0.0
            };
            if first.hits > 0 {
                *out.each.entry(first.id.to_string()).or_default() += hit;
            }
            for m in left.iter().filter(|m| m.hits > 0) {
                *out.each.entry(m.id.to_string()).or_default() += here * m.hits as f64 / weight;
            }
            none += (here - hit) * (1.0 - then);
            out.both += hit * then;
        }
    }
    out.at_least_one = 1.0 - none;
    out
}

/// The slam's figures on the item for the targets `aims`, and the step's odds:
/// at least one of them, the basis naming both pools with their weights and
/// that one landing on each side is inferred. No figures where the weights of
/// the add are not known, and the odds then say why.
pub(crate) fn figures(
    ctx: &Ctx,
    st: &State,
    aims: &[usize],
    action: &ChosenAction,
) -> (Odds, Option<TwoSided>) {
    let level = action.min_modifier_level;
    if let unknown @ Odds::Unknown { .. } = add_chance(ctx, st, aims, &SIDES, level) {
        return (unknown, None);
    }
    let families: Vec<String> = st.mods.iter().flat_map(|m| m.family.iter().cloned()).collect();
    let pools = SIDES.map(|side| {
        ctx.data
            .add_pool(ctx.variant, ctx.item_level, &[side], &families, level)
    });
    if let Some(reason) = pools.iter().find_map(Pool::unweighed) {
        return (Odds::unknown(reason), None);
    }
    let floor = |id: &str| {
        let aimed = aims.iter().map(|&t| &ctx.targets[t]);
        aimed.into_iter().find(|t| t.mod_id == id).map(|t| t.floor)
    };
    let sides = pools.each_ref().map(|pool| -> Vec<PoolMod> {
        let read = |e: &ch_data::PoolEntry<'static>| PoolMod {
            id: e.id,
            weight: e.weight(None),
            hits: floor(e.id).map_or(0, |f| e.weight(Some(f))),
            families: ctx.data.find_mod(e.id).map_or(&[], |m| &m.family),
        };
        pool.entries.iter().map(read).collect()
    });
    let drawn = two_draws(&sides[0], &sides[1]);
    let share = |i: usize| pools[i].share(sides[i].iter().map(|m| m.hits).sum());
    let of = |odds: &Odds| match odds {
        Odds::Known { basis, .. } => basis.clone(),
        Odds::Unknown { reason } => reason.clone(),
    };
    let (prefix, suffix) = (share(0), share(1));
    let basis = format!(
        "at least one target from two draws, a prefix ({}) and a suffix ({}); {INFERRED}",
        of(&prefix),
        of(&suffix)
    );
    let weights = prefix.times(&suffix).weights().cloned().unwrap_or_default();
    let odds = Odds::estimate(drawn.at_least_one, basis).with_weights(weights);
    let odds = if st.mods.iter().any(|m| m.mark.is_some()) {
        with_basis_note(odds, MARK_NO_FAMILY)
    } else {
        odds
    };
    let percent = |chance: f64| chance * 100.0;
    let each = aims
        .iter()
        .map(|&t| ctx.targets[t].mod_id.clone())
        .map(|target| TargetChance {
            percent: percent(drawn.each.get(&target).copied().unwrap_or(0.0)),
            target,
        })
        .collect();
    let shown = TwoSided {
        each,
        at_least_one: percent(drawn.at_least_one),
        both: percent(drawn.both),
    };
    (odds, Some(shown))
}

/// What the choice between a route's two plans reads of one of them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlanWorth {
    /// The cost per finished item; `None` where it is not fully priced or
    /// never finishes.
    pub cost: Option<f64>,
    /// The chance to finish; `None` where it is unknown.
    pub chance: Option<f64>,
}

/// Whether a route's plan with the slam, `two`, is taken over its plan without,
/// `one`: by the lower cost where both have one, else by the higher chance. A
/// tie and an unknown chance keep one side at a time.
pub fn two_sided_is_better(one: PlanWorth, two: PlanWorth) -> bool {
    if let (Some(a), Some(b)) = (one.cost, two.cost) {
        return a - b > TOLERANCE * a.max(1.0);
    }
    match (one.chance, two.chance) {
        (Some(a), Some(b)) => b - a > TOLERANCE,
        _ => false,
    }
}

/// Whether no plan with the slam can be better than `one`: its chance is not
/// known, or it has no cost to undercut and finishes for certain.
fn cannot_be_beaten(one: PlanWorth) -> bool {
    one.chance
        .is_none_or(|chance| one.cost.is_none() && chance >= 1.0 - TOLERANCE)
}

fn worth(route: &Route, prices: Option<&PriceBook>, base: Option<BasePrice>) -> PlanWorth {
    PlanWorth {
        cost: prices.and_then(|p| cost_of(route, p, base)),
        chance: route.chance.chance,
    }
}

/// Whether a second plan, with the slam, can come out different at all: each
/// side misses a target an orb places, on an item and with a list that let the
/// slam be used. Planning is the slow part, so the others are not planned.
fn worth_planning(ctx: &Ctx) -> bool {
    let st = State::new(ctx.item, &ctx.targets);
    let missing = st.missing(ctx.targets.len());
    let on = |side: Kind| {
        let mut there = missing.iter().map(|&t| &ctx.targets[t]);
        there.any(|t| t.side == side && t.is_normal())
    };
    ctx.data.class != JEWELS
        && ctx.item_level >= MIN_ITEM_LEVEL
        && !ctx.is_blocked(ORB)
        && !ctx.is_blocked(OMEN)
        && SIDES.into_iter().all(on)
}

impl Engine {
    /// Each state-ordered route of `plan` with the slam, where its plan with
    /// it is the better one (the spec's "The two-sided slam", "The choice"):
    /// planned once more with the switch on and the route's own Catalysing
    /// grade, and [`Route::two_sided`] written on the ones taken. Whether any
    /// was.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn choose_two_sided(
        &self,
        item: &Item,
        targets: &[Target],
        blocked: &[String],
        switches: Switches,
        prices: Option<&PriceBook>,
        base: Option<BasePrice>,
        plan: &mut Plan,
    ) -> Result<bool, Refusal> {
        let mut taken = false;
        for route in &mut plan.routes {
            let Some(resolved) = self.blueprint(&route.blueprint) else {
                continue;
            };
            let has_slam = resolved.blueprint().steps.iter().any(|s| is_slam(s.get_ref()));
            let one = worth(route, prices, base);
            if route.order != Order::State || !has_slam || cannot_be_beaten(one) {
                continue;
            }
            let on = Switches {
                catalysing: route.catalysing,
                two_sided: true,
                ..switches
            };
            let ctx = self.context(item, targets, blocked, on)?;
            if !worth_planning(&ctx) {
                return Ok(false);
            }
            let Ok(second) = route_for(&ctx, resolved) else {
                continue;
            };
            if two_sided_is_better(one, worth(&second, prices, base)) {
                *route = second;
                taken = true;
            }
        }
        Ok(taken)
    }
}
