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
//! No best is named on a guess: not with an option unread, one that does not
//! fit the item, or a set that may be incomplete, nor where an option may be
//! several tiers and which one it is changes the answer.

use ch_blueprint::catalogue::OmenChange;
use ch_blueprint::{Goal, Order};
use ch_item::Item;
use serde::Serialize;

use crate::chain::TOLERANCE;
use crate::engine::Engine;
use crate::guide::{Guide, GuideError, OutcomeKind, Status};
use crate::odds::has_omen_change;
use crate::route::Route;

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

/// An offered modifier at one tier: what it is, and what finishing the
/// guide's route takes with it on the item.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct OfferWorth {
    #[serde(flatten)]
    pub standing: OfferStanding,
    /// 0 to 1; 0 also where the route cannot go on to the end from it.
    /// `None` when it is unknown, as on every listed route.
    pub chance: Option<f64>,
    /// The cost per finished item, as the caller's prices have it.
    pub cost: Option<f64>,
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
    /// None is a target and no chance is known: nothing sets them apart.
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
    /// Equal within the tolerance, and no other option better.
    Tie {
        options: Vec<usize>,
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
    /// number. The guide is not moved: the player's next grab does that.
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
        let (chance, cost) = if listed {
            (None, None)
        } else {
            match self.remainder(guide, after) {
                Ok(rest) => (rest.chance.chance, cost(&rest)),
                Err(GuideError::Rejected { .. }) => (Some(0.0), None),
                Err(refused) => return Err(refused),
            }
        };
        Ok(Some(OfferWorth {
            standing,
            chance,
            cost,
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
            let fallen: Vec<OfferWorth> =
                (0..offers.len()).map(|k| offers[k][tier(way, k)]).collect();
            rank(&fallen, may_reroll)
        })
        .collect();

    let first = &rankings[0];
    let same_answer = |a: &Ranking, b: &Ranking| a.leaders == b.leaders && a.reroll == b.reroll;
    let agree = rankings.iter().all(|r| same_answer(r, first));
    // Where only the reason differs, being a target is the one that holds
    // beside another.
    let by = if rankings.iter().all(|r| r.by == first.by) {
        Some(first.by)
    } else {
        let target = rankings.iter().any(|r| r.by == RevealRank::Target);
        target.then_some(RevealRank::Target)
    };
    let Some(by) = by.filter(|_| agree) else {
        let differ = |a: &Ranking, b: &Ranking| {
            if agree {
                a.by != b.by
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
        },
    };
    (answer, first.reroll)
}

/// The order of one set of settled offers.
struct Ranking {
    /// The best option, or each of a tie; none when nothing sets them apart.
    leaders: Vec<usize>,
    by: RevealRank,
    reroll: bool,
}

fn rank(offers: &[OfferWorth], may_reroll: bool) -> Ranking {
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
    let Some(best) = able.iter().filter_map(|&k| score(k)).min_by(f64::total_cmp) else {
        return if !no_target {
            ranking(able, RevealRank::Target)
        } else if able.len() < offers.len() {
            ranking(able, RevealRank::Chance)
        } else {
            ranking(Vec::new(), RevealRank::Chance)
        };
    };
    let least = best + TOLERANCE * best.abs().max(1.0);
    let leaders = able
        .iter()
        .copied()
        .filter(|&k| score(k).is_some_and(|s| s <= least))
        .collect();
    ranking(
        leaders,
        if by_cost {
            RevealRank::Cost
        } else {
            RevealRank::Chance
        },
    )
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
        let by_cost = read(&[&[dead], &[dear], &[cheap]], false);
        assert_eq!(by_cost.0, best(2, RevealRank::Cost));
        // Beside one whose chance is unknown it is still the worse.
        let unknown = offer(OTHER, None, None);
        let left = read(&[&[dead], &[unknown]], false);
        assert_eq!(left.0, best(1, RevealRank::Chance));
        // A target leads all the same.
        let target = offer(TARGET, Some(0.0), None);
        let kept = read(&[&[cheap], &[target]], true);
        assert_eq!(kept, (best(1, RevealRank::Target), false));
        // With nothing else on offer they are equal.
        let all = read(&[&[dead], &[dead]], false);
        assert_eq!(
            all.0,
            RevealAnswer::Tie {
                options: vec![0, 1]
            }
        );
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
        let first_set = read(&[&[other], &span], true);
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
                    offers: vec![offer(BELOW, Some(0.5), None)],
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
                    ]},
                ],
                "answer": { "answer": "no-pick", "why": "unread", "options": [0] },
                "reroll": false,
            })
        );
    }
}
