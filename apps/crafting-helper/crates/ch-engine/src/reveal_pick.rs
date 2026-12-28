//! Which modifier of a reveal's offer is best for this craft
//! (docs/models/crafting-slots-spec.md, "Reveal pick"): the options read off
//! the reveal window in, the pick, the tie, the reroll advice or the reason
//! for none out ([`Engine::reveal_pick`]).
//!
//! Each option is judged as the grab after the reveal would be: the guide's
//! own [`Engine::observe`], on a clone of the guide, says whether it is a
//! missing target, and [`Engine::remainder`] what finishing the route takes
//! with it on the item. Targets come before the rest; within a group the
//! lower cost per finished item leads, or without a cost for each the higher
//! chance to finish, and equal within the tolerance is a tie.
//!
//! What that leaves equal, or without a number, among options that are no
//! target is told apart by two keys more: the remainder's next step hits more
//! often, then the easiest to remove, the lowest modifier level where Omen of
//! Whittling's Chaos Orb would take it ([`Whittle`]). Neither overrules a
//! target or a number, and neither plans anything: both are read off that
//! remainder and the item.
//!
//! No best is named on a guess: not with an option unread, one that does not
//! fit the item, or a set that may be incomplete, nor where an option may be
//! several tiers and which one it is changes the answer.

use ch_blueprint::catalogue::OmenChange;
use ch_blueprint::{Goal, Order, Rarity as BpRarity};
use ch_data::{Kind, Odds};
use ch_item::Item;
use serde::Serialize;

use crate::chain::TOLERANCE;
use crate::context::{Ctx, State};
use crate::cost::CHAOS_ORB;
use crate::engine::Engine;
use crate::guide::{Guide, GuideError, OutcomeKind, Status};
use crate::odds::has_omen_change;
use crate::route::Route;
use crate::slots::whittle_takes;

const WHITTLING: &str = "omen-of-whittling";

/// The omen that keeps a Chaos Orb's removal to `side`.
fn erasure(side: Kind) -> &'static str {
    match side {
        Kind::Prefix => "omen-of-sinistral-erasure",
        Kind::Suffix => "omen-of-dextral-erasure",
    }
}

/// One option of the reveal window.
#[derive(Debug, Clone, PartialEq)]
pub enum RevealOption {
    /// The item that revealing it would leave: one when its tier is settled,
    /// one for each tier when its values fit several. That is the guide's item
    /// with the unrevealed modifier replaced by the one offered, marked
    /// desecrated as the game's copy marks it, an ordinary one too.
    Offers(Vec<Item>),
    /// Its text cannot be trusted.
    Unread,
    /// Clear text of no modifier this item's reveal can offer.
    NoFit,
}

/// The options the reveal window shows.
#[derive(Debug, Clone, PartialEq)]
pub struct RevealSet {
    /// In the reader's order, which the answer's numbers count from 0.
    pub options: Vec<RevealOption>,
    /// The window shows that every option was found.
    pub complete: bool,
    /// A different set was read before this one while the window stayed open:
    /// the one reroll of Omen of Abyssal Echoes is spent.
    pub earlier_set: bool,
}

/// What an offered modifier is to the craft's targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "standing", rename_all = "kebab-case")]
pub enum OfferStanding {
    /// A missing target, at its floor in force or better.
    Target { floor: u32 },
    /// A target's modifier below its floor: not a target.
    BelowFloor { floor: u32 },
    /// No target's modifier.
    Other,
}

/// The first step of what is left of the route with an offered modifier on
/// the item.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NextUse {
    /// The step's id.
    pub step: String,
    /// The catalogue id of what it uses, and its omens' ids.
    pub uses: String,
    pub omens: Vec<String>,
    /// 0 to 1: the chance the step hits; `None` when it is unknown.
    pub chance: Option<f64>,
}

impl NextUse {
    fn of(rest: &Route) -> Option<NextUse> {
        let step = rest.steps.first()?;
        let action = step.action.as_ref()?;
        Some(NextUse {
            step: step.id.clone(),
            uses: action.uses.clone(),
            omens: action.omens.clone(),
            chance: match &step.odds {
                Some(Odds::Known { percent, .. }) => Some(percent / 100.0),
                _ => None,
            },
        })
    }

    /// The same step with the same currency and omens: the two chances are of
    /// one thing.
    fn same_use(&self, other: &NextUse) -> bool {
        (&self.step, &self.uses, &self.omens) == (&other.step, &other.uses, &other.omens)
    }
}

/// How sure Omen of Whittling's Chaos Orb is to take an offered modifier off
/// again, by the levels on the item it would leave. The better comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum WhittleReach {
    /// Its level is the item's one lowest.
    Alone,
    /// Its side's one lowest only: the orb takes that side's Erasure omen
    /// too, and the omen is not blocked.
    WithErasure,
    /// Neither, or the Erasure omen it would need is blocked.
    NotCertain,
}

/// What the easiest to remove is judged by. That a Chaos Orb can take a
/// desecrated modifier at all, as every revealed one is, is not established:
/// this ranks the options and promises no removal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Whittle {
    pub reach: WhittleReach,
    /// The modifier level of the offered tier.
    pub level: u32,
}

impl Whittle {
    /// The desecrated modifier's of `st`. `None` where levels rank nothing:
    /// with the Chaos Orb or the omen blocked, on an item that is not Rare or
    /// holds a Forgemark or Bloodmark, with a level unknown that a whittle
    /// would count, or with no one revealed desecrated modifier.
    fn of(ctx: &Ctx, st: &State) -> Option<Whittle> {
        if ctx.is_blocked(CHAOS_ORB)
            || ctx.is_blocked(WHITTLING)
            || st.rarity != Some(BpRarity::Rare)
            || st.mods.iter().any(|m| m.mark.is_some())
            || st.mods.iter().any(|m| !m.fractured && m.level.is_none())
        {
            return None;
        }
        let mut revealed = (0..st.mods.len()).filter(|&i| st.mods[i].desecrated);
        let (at, None) = (revealed.next()?, revealed.next()) else {
            return None;
        };
        let side = st.mods[at].side;
        let reach = if whittle_takes(st, None) == Some(at) {
            WhittleReach::Alone
        } else if !ctx.is_blocked(erasure(side)) && whittle_takes(st, Some(side)) == Some(at) {
            WhittleReach::WithErasure
        } else {
            WhittleReach::NotCertain
        };
        Some(Whittle {
            reach,
            level: st.mods[at].level?,
        })
    }

    /// The order of the easiest to remove, the best first. Levels count only
    /// where a whittle reaches.
    fn order(&self) -> (WhittleReach, u32) {
        match self.reach {
            WhittleReach::NotCertain => (self.reach, 0),
            _ => (self.reach, self.level),
        }
    }
}

/// An offered modifier at one tier: what it is, and what finishing the
/// guide's route takes with it on the item.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OfferWorth {
    #[serde(flatten)]
    pub standing: OfferStanding,
    /// 0 to 1; 0 also where the route cannot go on to the end from it.
    /// `None` when it is unknown, as on every listed route.
    pub chance: Option<f64>,
    /// The cost per finished item, as the caller's prices have it.
    pub cost: Option<f64>,
    /// What the route does next with it on the item. `None` on a listed
    /// route, and where the route cannot go on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<NextUse>,
    /// How it would come off again; `None` where levels rank nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whittle: Option<Whittle>,
}

/// One option, judged.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "read", rename_all = "kebab-case")]
pub enum OptionWorth {
    /// One entry for each item the option came with, in their order.
    Offers {
        offers: Vec<OfferWorth>,
    },
    Unread,
    /// Also an option the guide would call an unexpected change.
    NoFit,
}

/// What put the best option first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RevealRank {
    /// Being a target, with no other to compare it with, or none whose
    /// number is known. Of an option that may be several tiers it can hold at
    /// some of them only: its [`OfferWorth::standing`]s say so.
    Target,
    /// The higher chance to finish. Its number is unknown only where the
    /// route cannot finish from any of the others.
    Chance,
    /// The lower cost per finished item.
    Cost,
    /// No target, and equal by the numbers or without one: the route's next
    /// step, the same after each option compared, hits more often. The chance
    /// is the offer's [`OfferWorth::next`].
    NextStep,
    /// Equal by that too, or it does not compare: the easiest to remove, by
    /// [`OfferWorth::whittle`].
    Removal {
        /// None on offer has a lower modifier level, those behind by another
        /// key or number included.
        lowest_level: bool,
    },
}

impl RevealRank {
    /// The reason that holds for both, when one does.
    fn shared(self, other: RevealRank) -> Option<RevealRank> {
        match (self, other) {
            _ if self == other => Some(self),
            (RevealRank::Removal { .. }, RevealRank::Removal { .. }) => Some(RevealRank::Removal {
                lowest_level: false,
            }),
            _ => None,
        }
    }
}

/// Why no option is named best.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "why", rename_all = "kebab-case")]
pub enum NoPick {
    /// These do not fit the item: the window may be another item's.
    NoFit { options: Vec<usize> },
    /// These could not be read.
    Unread { options: Vec<usize> },
    /// An option may have been missed.
    Incomplete,
    /// These may be several tiers, and which one it is changes the answer.
    TierNotSettled { options: Vec<usize> },
    /// None is a target, no cost or chance is known, and neither the next step
    /// nor the way each would come off again sets them apart.
    NoDifference,
}

/// The answer for one set. Options are numbered from 0.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "answer", rename_all = "kebab-case")]
pub enum RevealAnswer {
    Best {
        option: usize,
        by: RevealRank,
    },
    /// Equal by everything compared, and no other option better.
    Tie {
        options: Vec<usize>,
        /// What put the others behind them, or called them all equal.
        by: RevealRank,
    },
    NoPick(NoPick),
}

/// [`Engine::reveal_pick`]'s reading of a set.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RevealPick {
    /// One for each of [`RevealSet::options`], whatever the answer.
    pub options: Vec<OptionWorth>,
    pub answer: RevealAnswer,
    /// Reroll if Omen of Abyssal Echoes is active, and take the answer
    /// otherwise: the step uses the omen, no option is a target and no
    /// earlier set was seen. Whether it is active cannot be seen. Only ever
    /// with a best option, a tie or [`NoPick::NoDifference`].
    pub reroll: bool,
}

impl Engine {
    /// Which option of `set` is best for the craft `guide` follows, on the
    /// reveal step it is at, with `item` the one that waits for the reveal.
    /// `cost` gives the cost per finished item of what is left of the route
    /// after an option, `None` with prices off or where it has no full
    /// number. The guide is not moved: the player's next hover or grab does
    /// that.
    ///
    /// Refused as [`Engine::observe`] refuses the guide or the item, and with
    /// [`GuideError::StepNotTakeable`] when the guide's step is no reveal.
    pub fn reveal_pick(
        &self,
        guide: &Guide,
        item: &Item,
        set: &RevealSet,
        cost: impl Fn(&Route) -> Option<f64>,
    ) -> Result<RevealPick, GuideError> {
        if guide.status != Status::Active {
            return Err(GuideError::NotActive {
                status: guide.status.clone(),
            });
        }
        let step = self.current(guide, item)?;
        if step.goal != Goal::Reveal {
            return Err(GuideError::StepNotTakeable {
                step: step.id,
                why: "it is not a reveal".to_string(),
            });
        }
        let mut options = Vec::with_capacity(set.options.len());
        for option in &set.options {
            options.push(match option {
                RevealOption::Offers(each) => self.option_worth(guide, item, each, &cost)?,
                RevealOption::Unread => OptionWorth::Unread,
                RevealOption::NoFit => OptionWorth::NoFit,
            });
        }
        let echoes = step
            .action
            .as_ref()
            .is_some_and(|a| has_omen_change(a, OmenChange::RerollOptions));
        let (answer, reroll) = answer(&options, set.complete, echoes && !set.earlier_set);
        Ok(RevealPick {
            options,
            answer,
            reroll,
        })
    }

    /// One option from the items it may leave; no fit when the guide would
    /// call any of them an unexpected change.
    fn option_worth(
        &self,
        guide: &Guide,
        before: &Item,
        each: &[Item],
        cost: &impl Fn(&Route) -> Option<f64>,
    ) -> Result<OptionWorth, GuideError> {
        let mut offers = Vec::with_capacity(each.len());
        for after in each {
            match self.offer_worth(guide, before, after, cost)? {
                Some(worth) => offers.push(worth),
                None => return Ok(OptionWorth::NoFit),
            }
        }
        Ok(if offers.is_empty() {
            OptionWorth::Unread
        } else {
            OptionWorth::Offers { offers }
        })
    }

    fn offer_worth(
        &self,
        guide: &Guide,
        before: &Item,
        after: &Item,
        cost: &impl Fn(&Route) -> Option<f64>,
    ) -> Result<Option<OfferWorth>, GuideError> {
        let outcome = self.observe(&mut guide.clone(), before, after)?;
        if outcome.result == OutcomeKind::Unexpected {
            return Ok(None);
        }
        let standing = match (outcome.gained.first(), outcome.below_floor.first()) {
            (Some(target), _) if outcome.lost.is_empty() => OfferStanding::Target {
                floor: target.floor,
            },
            (_, Some(low)) => OfferStanding::BelowFloor { floor: low.floor },
            _ => OfferStanding::Other,
        };
        // A listed route's chance is unknown whatever is left of it.
        let listed = self
            .blueprint(&guide.blueprint)
            .is_some_and(|b| b.blueprint().order() == Order::Listed);
        let (chance, cost, next) = if listed {
            (None, None, None)
        } else {
            match self.remainder(guide, after) {
                Ok(rest) => (rest.chance.chance, cost(&rest), NextUse::of(&rest)),
                Err(GuideError::Rejected { .. }) => (Some(0.0), None, None),
                Err(refused) => return Err(refused),
            }
        };
        let ctx = self
            .context(after, &guide.targets, &guide.blocked, guide.switches())
            .map_err(|refusal| GuideError::Refused { refusal })?;
        Ok(Some(OfferWorth {
            standing,
            chance,
            cost,
            next,
            whittle: Whittle::of(&ctx, &State::new(after, &ctx.targets)),
        }))
    }
}

/// The answer and whether to reroll first. `may_reroll`: the step's omen
/// offers a second set and none was seen yet.
fn answer(options: &[OptionWorth], complete: bool, may_reroll: bool) -> (RevealAnswer, bool) {
    let none = |why| (RevealAnswer::NoPick(why), false);
    let which = |worth: OptionWorth| -> Vec<usize> {
        let same = options.iter().enumerate().filter(|(_, o)| **o == worth);
        same.map(|(k, _)| k).collect()
    };
    let (strangers, unread) = (which(OptionWorth::NoFit), which(OptionWorth::Unread));
    if !strangers.is_empty() {
        return none(NoPick::NoFit { options: strangers });
    }
    if !unread.is_empty() {
        return none(NoPick::Unread { options: unread });
    }
    if !complete || options.is_empty() {
        return none(NoPick::Incomplete);
    }
    let offers: Vec<&[OfferWorth]> = options
        .iter()
        .filter_map(|o| match o {
            OptionWorth::Offers { offers } => Some(offers.as_slice()),
            _ => None,
        })
        .collect();
    settle(&offers, may_reroll)
}

/// [`answer`] with every option read: ranked once for each way the tiers of
/// the options that may be several can fall, and an answer only where all of
/// those agree on it.
fn settle(offers: &[&[OfferWorth]], may_reroll: bool) -> (RevealAnswer, bool) {
    // Way number `w` gives option `k` its tier `w / strides[k] % its tiers`.
    let mut strides = Vec::with_capacity(offers.len());
    let mut ways = 1;
    for each in offers {
        strides.push(ways);
        ways *= each.len();
    }
    let tier = |way: usize, k: usize| way / strides[k] % offers[k].len();
    let rankings: Vec<Ranking> = (0..ways)
        .map(|way| {
            let fallen: Vec<&OfferWorth> = (0..offers.len())
                .map(|k| &offers[k][tier(way, k)])
                .collect();
            rank(&fallen, may_reroll)
        })
        .collect();

    let first = &rankings[0];
    let same_answer = |a: &Ranking, b: &Ranking| a.leaders == b.leaders && a.reroll == b.reroll;
    let agree = rankings.iter().all(|r| same_answer(r, first));
    // Where only the reason differs, being a target is the one that holds
    // beside another.
    let shared = rankings.iter().try_fold(first.by, |by, r| by.shared(r.by));
    let by = shared.or_else(|| {
        let target = rankings.iter().any(|r| r.by == RevealRank::Target);
        target.then_some(RevealRank::Target)
    });
    let Some(by) = by.filter(|_| agree) else {
        let differ = |a: &Ranking, b: &Ranking| {
            if agree {
                a.by.shared(b.by).is_none()
            } else {
                !same_answer(a, b)
            }
        };
        // An option decides where another tier of it alone changes the answer.
        let decides = |k: &usize| {
            (0..ways).any(|way| {
                let at_its_first = way - tier(way, *k) * strides[*k];
                differ(&rankings[way], &rankings[at_its_first])
            })
        };
        let options = (0..offers.len()).filter(decides).collect();
        return (
            RevealAnswer::NoPick(NoPick::TierNotSettled { options }),
            false,
        );
    };
    let answer = match first.leaders[..] {
        [] => RevealAnswer::NoPick(NoPick::NoDifference),
        [option] => RevealAnswer::Best { option, by },
        _ => RevealAnswer::Tie {
            options: first.leaders.clone(),
            by,
        },
    };
    (answer, first.reroll)
}

/// The order of one set of settled offers.
struct Ranking {
    /// The best option, or each of a tie; none when nothing sets them apart
    /// and no number called them equal.
    leaders: Vec<usize>,
    by: RevealRank,
    reroll: bool,
}

fn rank(offers: &[&OfferWorth], may_reroll: bool) -> Ranking {
    let all = 0..offers.len();
    let targets: Vec<usize> = all
        .clone()
        .filter(|&k| matches!(offers[k].standing, OfferStanding::Target { .. }))
        .collect();
    let no_target = targets.is_empty();
    let ranking = |leaders, by| Ranking {
        leaders,
        by,
        reroll: no_target && may_reroll,
    };
    if targets.len() == 1 {
        return ranking(targets, RevealRank::Target);
    }
    let group: Vec<usize> = if no_target { all.collect() } else { targets };

    // One the route cannot finish from leads only when all are such.
    let able: Vec<usize> = group
        .iter()
        .copied()
        .filter(|&k| offers[k].chance.is_none_or(|c| c > TOLERANCE))
        .collect();
    let able = if able.is_empty() { group } else { able };
    let by_cost = able.iter().all(|&k| offers[k].cost.is_some());
    // Lower is better: the cost, or the chance negated.
    let score = |k: usize| {
        if by_cost {
            offers[k].cost
        } else {
            offers[k].chance.map(|c| -c)
        }
    };
    let best = able.iter().filter_map(|&k| score(k)).min_by(f64::total_cmp);
    let (leaders, by) = match best {
        Some(best) => {
            let least = best + TOLERANCE * best.abs().max(1.0);
            let leaders = able
                .iter()
                .copied()
                .filter(|&k| score(k).is_some_and(|s| s <= least))
                .collect();
            let by = if by_cost {
                RevealRank::Cost
            } else {
                RevealRank::Chance
            };
            (leaders, by)
        }
        None if no_target => (able, RevealRank::Chance),
        None => (able, RevealRank::Target),
    };
    if !no_target {
        return ranking(leaders, by);
    }
    let (leaders, by) = without_a_target(offers, leaders, by);
    if best.is_none() && leaders.len() == offers.len() {
        return ranking(Vec::new(), by);
    }
    ranking(leaders, by)
}

/// Options that are no target and that the numbers leave equal, `equal`, by
/// the two keys that come after those: the ones still equal, and the last key
/// that put one behind, or `by` when neither did.
fn without_a_target(
    offers: &[&OfferWorth],
    equal: Vec<usize>,
    by: RevealRank,
) -> (Vec<usize>, RevealRank) {
    let (mut leaders, mut by) = (equal, by);
    if let Some(ahead) = hits_more_often(offers, &leaders) {
        if ahead.len() < leaders.len() {
            (leaders, by) = (ahead, RevealRank::NextStep);
        }
    }
    if let Some(ahead) = easiest_to_remove(offers, &leaders) {
        if ahead.len() < leaders.len() {
            let mine = offers[ahead[0]].whittle.map(|w| w.level);
            let lowest_level = offers
                .iter()
                .all(|o| o.whittle.is_some_and(|w| Some(w.level) >= mine));
            (leaders, by) = (ahead, RevealRank::Removal { lowest_level });
        }
    }
    (leaders, by)
}

/// Those of `among` after which the route's next step hits most often. `None`
/// unless it is the same step after each and its chance is known.
fn hits_more_often(offers: &[&OfferWorth], among: &[usize]) -> Option<Vec<usize>> {
    let first = offers[*among.first()?].next.as_ref()?;
    let chance = |k: usize| {
        let next = offers[k].next.as_ref().filter(|n| n.same_use(first))?;
        next.chance
    };
    let chances: Vec<f64> = among.iter().map(|&k| chance(k)).collect::<Option<_>>()?;
    let most = chances.iter().copied().max_by(f64::total_cmp)?;
    let ahead = among.iter().zip(chances);
    Some(
        ahead
            .filter(|(_, c)| *c >= most - TOLERANCE)
            .map(|(k, _)| *k)
            .collect(),
    )
}

/// Those of `among` that come off again most easily ([`Whittle::order`]).
/// `None` unless each has the reading.
fn easiest_to_remove(offers: &[&OfferWorth], among: &[usize]) -> Option<Vec<usize>> {
    let orders: Vec<(WhittleReach, u32)> = among
        .iter()
        .map(|&k| offers[k].whittle.map(|w| w.order()))
        .collect::<Option<_>>()?;
    let best = *orders.iter().min()?;
    let ahead = among.iter().zip(orders);
    Some(ahead.filter(|(_, o)| *o == best).map(|(k, _)| *k).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGET: OfferStanding = OfferStanding::Target { floor: 2 };
    const BELOW: OfferStanding = OfferStanding::BelowFloor { floor: 2 };
    const OTHER: OfferStanding = OfferStanding::Other;

    fn offer(standing: OfferStanding, chance: Option<f64>, cost: Option<f64>) -> OfferWorth {
        OfferWorth {
            standing,
            chance,
            cost,
            next: None,
            whittle: None,
        }
    }

    /// No target, its finish unknown: the next step's chance (`None` with
    /// another step), and the level a whittle takes it by alone.
    fn plain(next: Option<f64>, level: u32) -> OfferWorth {
        OfferWorth {
            next: Some(NextUse {
                step: if next.is_some() { "slam" } else { "remove" }.to_string(),
                uses: "perfect-exalted-orb".to_string(),
                omens: vec!["omen-of-sinistral-exaltation".to_string()],
                chance: Some(next.unwrap_or(0.9)),
            }),
            whittle: Some(Whittle {
                reach: WhittleReach::Alone,
                level,
            }),
            ..offer(OTHER, None, None)
        }
    }

    /// The answer to a complete set of read options, each its tiers' offers.
    fn read(options: &[&[OfferWorth]], may_reroll: bool) -> (RevealAnswer, bool) {
        let options: Vec<OptionWorth> = options
            .iter()
            .map(|o| OptionWorth::Offers { offers: o.to_vec() })
            .collect();
        answer(&options, true, may_reroll)
    }

    fn best(option: usize, by: RevealRank) -> RevealAnswer {
        RevealAnswer::Best { option, by }
    }

    fn tie(options: &[usize], by: RevealRank) -> RevealAnswer {
        RevealAnswer::Tie {
            options: options.to_vec(),
            by,
        }
    }

    fn easiest(lowest_level: bool) -> RevealRank {
        RevealRank::Removal { lowest_level }
    }

    fn undecided(options: &[usize]) -> RevealAnswer {
        RevealAnswer::NoPick(NoPick::TierNotSettled {
            options: options.to_vec(),
        })
    }

    #[test]
    fn an_option_the_route_cannot_finish_from_never_leads_another() {
        let dead = offer(OTHER, Some(0.0), None);
        let dear = offer(OTHER, Some(0.9), Some(9.0));
        let cheap = offer(OTHER, Some(0.5), Some(3.0));
        // It has no cost, and the others are still ranked by theirs.
        let by_cost = read(&[&[dead.clone()], &[dear], &[cheap.clone()]], false);
        assert_eq!(by_cost.0, best(2, RevealRank::Cost));
        // Beside one whose chance is unknown it is still the worse.
        let unknown = offer(OTHER, None, None);
        let left = read(&[&[dead.clone()], &[unknown]], false);
        assert_eq!(left.0, best(1, RevealRank::Chance));
        // A target leads all the same.
        let target = offer(TARGET, Some(0.0), None);
        let kept = read(&[&[cheap], &[target]], true);
        assert_eq!(kept, (best(1, RevealRank::Target), false));
        // With nothing else on offer they are equal.
        let all = read(&[&[dead.clone()], &[dead]], false);
        assert_eq!(all.0, tie(&[0, 1], RevealRank::Chance));
    }

    /// The two keys come after a target and after a number that names one
    /// option, and rank only what those leave equal.
    #[test]
    fn the_two_keys_rank_only_what_is_still_equal() {
        let numbered = |chance, cost, next, level| OfferWorth {
            chance,
            cost,
            ..plain(Some(next), level)
        };
        // Worse by both keys, and still the pick by its number.
        let likely = numbered(Some(0.6), None, 0.1, 60);
        let easy = numbered(Some(0.5), None, 0.9, 1);
        let by_chance = read(&[&[easy], &[likely]], false).0;
        assert_eq!(by_chance, best(1, RevealRank::Chance));
        // Equal chances, equal costs: the keys, and never the dearer one.
        let dear = numbered(Some(1.0), Some(9.0), 0.9, 1);
        let slow = numbered(Some(1.0), Some(4.0), 0.2, 5);
        let quick = numbered(Some(1.0), Some(4.0), 0.3, 60);
        let by_step = read(&[&[dear.clone()], &[slow.clone()], &[quick]], false).0;
        assert_eq!(by_step, best(2, RevealRank::NextStep));
        let late = numbered(Some(1.0), Some(4.0), 0.2, 60);
        let by_level = read(&[&[dear], &[slow], &[late]], false).0;
        assert_eq!(by_level, best(1, easiest(false)));
        // Two targets that no number tells apart stay a tie.
        let target = |level| OfferWorth {
            standing: TARGET,
            ..plain(Some(0.5), level)
        };
        let both = read(&[&[target(60)], &[target(1)]], false).0;
        assert_eq!(both, tie(&[0, 1], RevealRank::Target));
    }

    /// Chances of different steps are not of one thing, nor is an unknown one
    /// the worse: the first key is then passed over.
    #[test]
    fn a_next_step_that_differs_or_is_unknown_ranks_nothing() {
        let (slam, removal) = (plain(Some(0.1), 1), plain(None, 60));
        let other_step = read(&[&[removal.clone()], &[slam.clone()]], false).0;
        assert_eq!(other_step, best(1, easiest(true)));
        let mut unknown = plain(Some(0.0), 60);
        unknown.next.as_mut().unwrap().chance = None;
        let not_known = read(&[&[unknown], &[slam]], false).0;
        assert_eq!(not_known, best(1, easiest(true)));
        // One without the reading, and levels rank nothing either.
        let unread = OfferWorth {
            whittle: None,
            ..plain(Some(0.1), 1)
        };
        let nothing = read(&[&[removal], &[unread]], false).0;
        assert_eq!(nothing, RevealAnswer::NoPick(NoPick::NoDifference));
    }

    #[test]
    fn a_span_goes_through_the_two_keys_tier_by_tier() {
        // Either tier hits as often; which is the easier to remove depends.
        let (low, high) = (plain(Some(0.3), 10), plain(Some(0.3), 40));
        let between = plain(Some(0.3), 33);
        let answer = read(&[&[low, high.clone()], &[between.clone()]], true);
        assert_eq!(answer, (undecided(&[0]), false));
        // Behind at either tier, one of them the lower level: the pick holds,
        // and claims the lowest level no more.
        let behind = [plain(Some(0.2), 10), plain(Some(0.2), 40)];
        let answer = read(&[&behind, &[between], &[high]], true);
        assert_eq!(answer, (best(1, easiest(false)), true));
    }

    #[test]
    fn a_known_chance_leads_an_unknown_one() {
        let known = offer(OTHER, Some(0.1), None);
        let unknown = offer(OTHER, None, None);
        let answer = read(&[&[unknown], &[known]], false).0;
        assert_eq!(answer, best(1, RevealRank::Chance));
    }

    #[test]
    fn a_tier_that_changes_only_the_reason_keeps_the_pick() {
        // The second option is a target at its better tier alone; the first
        // leads it there and is the only target at the other.
        let first = offer(TARGET, Some(0.9), None);
        let span = [
            offer(TARGET, Some(0.5), None),
            offer(BELOW, Some(0.4), None),
        ];
        let answer = read(&[&[first], &span], true);
        assert_eq!(answer, (best(0, RevealRank::Target), false));
    }

    #[test]
    fn a_tier_that_changes_the_reroll_advice_gives_no_pick() {
        // Best at either tier, but a target at one alone.
        let span = [
            offer(TARGET, Some(0.9), None),
            offer(BELOW, Some(0.8), None),
        ];
        let other = offer(OTHER, Some(0.5), None);
        let first_set = read(&[&[other.clone()], &span], true);
        assert_eq!(first_set, (undecided(&[1]), false));
        // With no reroll left it is taken whichever tier it is.
        let second_set = read(&[&[other], &span], false);
        assert_eq!(second_set, (best(1, RevealRank::Target), false));
    }

    #[test]
    fn only_the_options_that_decide_are_named() {
        let first = [offer(OTHER, Some(0.9), None), offer(OTHER, Some(0.3), None)];
        let second = offer(OTHER, Some(0.5), None);
        let third = [offer(OTHER, Some(0.2), None), offer(OTHER, Some(0.1), None)];
        let answer = read(&[&first, &[second], &third], false).0;
        assert_eq!(answer, undecided(&[0]));
        // A best option that is cheapest at one tier and likeliest at the
        // other has no one reason to give.
        let mixed = [
            offer(OTHER, Some(0.9), Some(1.0)),
            offer(OTHER, Some(0.9), None),
        ];
        let second = offer(OTHER, Some(0.5), Some(2.0));
        let answer = read(&[&[second], &mixed], false).0;
        assert_eq!(answer, undecided(&[1]));
    }

    #[test]
    fn a_doubtful_set_names_its_worst_doubt() {
        let fine = OptionWorth::Offers {
            offers: vec![offer(TARGET, Some(1.0), None)],
        };
        let set = [fine.clone(), OptionWorth::Unread, OptionWorth::NoFit];
        let why = |options: &[OptionWorth], complete| match answer(options, complete, true) {
            (RevealAnswer::NoPick(why), false) => why,
            other => panic!("{other:?}"),
        };
        assert_eq!(why(&set, false), NoPick::NoFit { options: vec![2] });
        assert_eq!(why(&set[..2], false), NoPick::Unread { options: vec![1] });
        assert_eq!(why(&set[..1], false), NoPick::Incomplete);
        assert_eq!(why(&[], true), NoPick::Incomplete);
        assert_eq!(answer(&set[..1], true, true).0, best(0, RevealRank::Target));
    }

    #[test]
    fn a_pick_serialises() {
        let pick = RevealPick {
            options: vec![
                OptionWorth::Unread,
                OptionWorth::Offers {
                    offers: vec![offer(BELOW, Some(0.5), None), plain(Some(0.25), 7)],
                },
            ],
            answer: RevealAnswer::NoPick(NoPick::Unread { options: vec![0] }),
            reroll: false,
        };
        assert_eq!(
            serde_json::to_value(&pick).unwrap(),
            serde_json::json!({
                "options": [
                    { "read": "unread" },
                    { "read": "offers", "offers": [
                        { "standing": "below-floor", "floor": 2, "chance": 0.5, "cost": null },
                        { "standing": "other", "chance": null, "cost": null,
                          "next": {
                              "step": "slam",
                              "uses": "perfect-exalted-orb",
                              "omens": ["omen-of-sinistral-exaltation"],
                              "chance": 0.25,
                          },
                          "whittle": { "reach": "alone", "level": 7 } },
                    ]},
                ],
                "answer": { "answer": "no-pick", "why": "unread", "options": [0] },
                "reroll": false,
            })
        );
    }
}
