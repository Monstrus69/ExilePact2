//! Which modifier of a reveal's offer is best for the craft
//! ([`ch_engine::Engine::reveal_pick`]; docs/models/crafting-slots-spec.md,
//! "Reveal pick"), over the shipped blueprints and the constructed belts in
//! `tests/items/last-desecration/` (see its README): a belt that waits for
//! its reveal, and that belt with each offered modifier in the unrevealed
//! one's place, as the grab after the reveal would show it.

mod common;

use ch_engine::ch_blueprint::catalogue::CATALOGUE;
use ch_engine::cost::{route_cost, PriceBook};
use ch_engine::{
    Engine, Guide, GuideError, NoPick, OfferStanding, OfferWorth, OptionWorth, OutcomeKind,
    RevealAnswer, RevealOption, RevealPick, RevealRank, RevealSet, Route, Status, Switches, Target,
};
use ch_item::Item;
use common::{blocked, engine, item, item_text, next_step, observe, parse, shipped, targets};

const LIFE: &str = "prefix-to-maximum-life";
const ARMOUR: &str = "prefix-to-armour";
const FIRE: &str = "suffix-to-fire-resistance";
const COLD: &str = "suffix-to-cold-resistance";
const LIGHTNING: &str = "suffix-to-lightning-resistance";
/// The one exclusive modifier of the data with two tiers: 10 to 18, 10 to 15.
const FLASKS: &str = "desecrated-prefix-chance-for-flasks-you-use-to-not-consume-charges";

const SLAM: &str = "rare-clean-then-slam";
const DOUBLE_SLAM: &str = "essence-desecrate-double-slam";
const ECHOES: &str = "omen-of-abyssal-echoes";
/// With these blocked nothing takes a modifier off, so a missed exalt ends the
/// craft and the chance to finish is that exalt's.
const NO_REMOVAL: [&str; 2] = ["orb-of-annulment", "chaos-orb"];

const PREFIX: &str = "{ Unrevealed Desecrated Prefix Modifier }";
const SUFFIX: &str = "{ Unrevealed Desecrated Suffix Modifier }";

// The offers, as the copy after the reveal writes them.
const ARMOUR_T2: &str = "{ Desecrated Prefix Modifier \"Abating\" (Tier: 2) — Defences, Armour }
+290(268-311) to Armour";
const ARMOUR_T3: &str = "{ Desecrated Prefix Modifier \"Enveloped\" (Tier: 3) — Defences, Armour }
+240(226-267) to Armour";
const CHARMS: &str = "{ Desecrated Prefix Modifier \"Amanamu's\" (Tier: 1) — Charm }
14(10-18)% chance for Charms you use to not consume Charges";
const FLASKS_T1: &str = "{ Desecrated Prefix Modifier \"Ulaman's\" (Tier: 1) — Flask }
12(10-18)% chance for Flasks you use to not consume Charges";
const FLASKS_T2: &str = "{ Desecrated Prefix Modifier \"Kurgal's\" (Tier: 2) — Flask }
12(10-15)% chance for Flasks you use to not consume Charges";
const COLD_T2: &str =
    "{ Desecrated Suffix Modifier \"of the Ice\" (Tier: 2) — Elemental, Cold, Resistance }
+37(36-40)% to Cold Resistance";
const LIGHTNING_T2: &str = "{ Desecrated Suffix Modifier \"of the Lightning\" (Tier: 2) — Elemental, Lightning, Resistance }
+37(36-40)% to Lightning Resistance";
/// Both keep the ordinary Strength suffix out of the next exalt.
const STRENGTH_DEXTERITY: &str =
    "{ Desecrated Suffix Modifier \"of Ulaman\" (Tier: 1) — Attribute }
+12(9-15) to Strength and Dexterity";
const STRENGTH_INTELLIGENCE: &str =
    "{ Desecrated Suffix Modifier \"of Amanamu\" (Tier: 1) — Attribute }
+12(9-15) to Strength and Intelligence";
/// Keeps nothing out: no ordinary belt suffix shares its family.
const IGNITE: &str = "{ Desecrated Suffix Modifier \"of Amanamu\" (Tier: 1) — Ailment }
25(20-30)% reduced Ignite Duration on you";

/// A ring's, and no target of any craft here.
const REMNANTS: &str = "{ Desecrated Prefix Modifier \"Amanamu's\" (Tier: 1) — Remnant }
Remnants you create have 12(8-15)% increased effect";

/// A guide at its reveal step, and the item that waits for the reveal.
struct Waiting {
    engine: Engine,
    guide: Guide,
    text: String,
    item: Item,
}

impl Waiting {
    fn at(
        engine: Engine,
        blueprint: &str,
        text: String,
        list: &[Target],
        block: &[&str],
    ) -> Waiting {
        let item = parse(&text);
        let started = engine
            .start(blueprint, &item, list, &blocked(block))
            .unwrap_or_else(|e| panic!("{blueprint} does not start: {e}"));
        let step = next_step(&started.next);
        assert_eq!(
            step.goal,
            ch_engine::ch_blueprint::Goal::Reveal,
            "{}",
            step.id
        );
        Waiting {
            engine,
            guide: started.guide,
            text,
            item,
        }
    }

    /// The item a grab after the reveal of `offer` would show.
    fn after(&self, offer: &str) -> Item {
        let line = [PREFIX, SUFFIX]
            .into_iter()
            .find(|line| self.text.contains(line))
            .expect("an unrevealed modifier");
        parse(&self.text.replace(line, offer))
    }

    fn settled(&self, offers: &[&str]) -> RevealSet {
        let one = |offer: &&str| RevealOption::Offers(vec![self.after(offer)]);
        set(offers.iter().map(one).collect())
    }

    fn pick_with(&self, set: &RevealSet, cost: impl Fn(&Route) -> Option<f64>) -> RevealPick {
        self.engine
            .reveal_pick(&self.guide, &self.item, set, cost)
            .unwrap_or_else(|e| panic!("no reading of the set: {e}"))
    }

    /// With prices off.
    fn pick(&self, set: &RevealSet) -> RevealPick {
        self.pick_with(set, |_| None)
    }
}

/// A complete first set.
fn set(options: Vec<RevealOption>) -> RevealSet {
    RevealSet {
        options,
        complete: true,
        earlier_set: false,
    }
}

/// The owner's belt after the desecration, Armour its one missing target; the
/// reveal is a prefix, with Omen of Abyssal Echoes.
fn last_target(block: &[&str]) -> Waiting {
    let list = targets(&[(LIFE, Some(3)), (ARMOUR, Some(2)), (FIRE, Some(3))]);
    let text = item_text("last-desecration/belt-unrevealed.txt");
    Waiting::at(shipped(), SLAM, text, &list, block)
}

/// The same belt with the flask-charge modifier its missing target.
fn flasks_wanted(floor: u32) -> Waiting {
    let list = targets(&[(LIFE, Some(3)), (FLASKS, Some(floor)), (FIRE, Some(3))]);
    let text = item_text("last-desecration/belt-unrevealed.txt");
    Waiting::at(shipped(), SLAM, text, &list, &[])
}

/// The owner's belt with an unrevealed suffix, `missing` its missing suffix
/// targets: one suffix slot is still free for an exalt after the reveal.
fn suffix_reveal(blueprint: &str, missing: &[(&str, Option<u32>)], block: &[&str]) -> Waiting {
    let mut list = vec![(LIFE, Some(3)), (FIRE, Some(3))];
    list.extend(missing);
    let belt = item_text("last-desecration/belt-2p1s.txt");
    let text = format!("{}\n{SUFFIX}\n", belt.trim_end());
    Waiting::at(shipped(), blueprint, text, &targets(&list), block)
}

/// Every price 1, constructed, no market's.
fn one_each() -> PriceBook {
    PriceBook::new(CATALOGUE.iter().map(|e| (e.id.to_string(), 1.0)).collect()).unwrap()
}

/// The cost per finished item in full, as the app gives it.
fn per_item(prices: &PriceBook) -> impl Fn(&Route) -> Option<f64> + '_ {
    |route| {
        let cost = route_cost(&route.chance, prices, None);
        cost.per_item.filter(|_| cost.complete)
    }
}

fn best(option: usize, by: RevealRank) -> RevealAnswer {
    RevealAnswer::Best { option, by }
}

fn tie(options: &[usize]) -> RevealAnswer {
    RevealAnswer::Tie {
        options: options.to_vec(),
    }
}

/// Option `k`'s offers; panics on one that was not read.
fn offers(pick: &RevealPick, k: usize) -> &[OfferWorth] {
    match &pick.options[k] {
        OptionWorth::Offers { offers } => offers,
        other => panic!("option {k}: {other:?}"),
    }
}

/// What option `k`'s one offer is.
fn standing(pick: &RevealPick, k: usize) -> OfferStanding {
    let [only] = offers(pick, k) else {
        panic!("option {k} is a span");
    };
    only.standing
}

// --- The baseline -----------------------------------------------------------

/// Baseline: the guide, and what the grab after the reveal is judged as, are
/// what they were before any option was ranked.
#[test]
fn reveal_pick_never_moves_the_guide_baseline() {
    let belt = last_target(&[]);
    let untouched = belt.guide.clone();
    for offer in [ARMOUR_T2, ARMOUR_T3, CHARMS] {
        let grabbed = belt.after(offer);
        let mut before = untouched.clone();
        let judged = observe(&belt.engine, &mut before, &belt.item, &grabbed);

        belt.pick(&belt.settled(&[ARMOUR_T2, ARMOUR_T3, CHARMS]));
        assert_eq!(belt.guide, untouched);

        let mut after = belt.guide.clone();
        assert_eq!(
            observe(&belt.engine, &mut after, &belt.item, &grabbed),
            judged
        );
        assert_eq!(after, before);
    }
    // The control: the grab itself does move it.
    let mut moved = untouched.clone();
    let hit = observe(&belt.engine, &mut moved, &belt.item, &belt.after(ARMOUR_T2));
    assert_eq!(hit.result, OutcomeKind::Hit);
    assert_ne!(moved, untouched);
}

// --- Targets ----------------------------------------------------------------

/// The missing target at its floor is the pick wherever it stands, and no
/// reroll is advised against it.
#[test]
fn an_offered_target_at_its_floor_is_the_pick() {
    let belt = last_target(&[]);
    let pick = belt.pick(&belt.settled(&[CHARMS, ARMOUR_T2, ARMOUR_T3]));
    assert_eq!(pick.answer, best(1, RevealRank::Target));
    assert!(!pick.reroll);
    assert_eq!(standing(&pick, 0), OfferStanding::Other);
    assert_eq!(standing(&pick, 1), OfferStanding::Target { floor: 2 });
    // It is the last one: the craft is done with it.
    assert_eq!(offers(&pick, 1)[0].chance, Some(1.0));

    // A target the step was not aiming at counts the same.
    let belt = suffix_reveal(DOUBLE_SLAM, &[(COLD, Some(2)), (LIGHTNING, Some(3))], &[]);
    let aims = belt
        .engine
        .current(&belt.guide, &belt.item)
        .unwrap()
        .targets;
    assert_eq!(aims, [COLD]);
    let pick = belt.pick(&belt.settled(&[IGNITE, LIGHTNING_T2]));
    assert_eq!(pick.answer, best(1, RevealRank::Target));
}

/// The target's modifier a tier under its floor is no target, and says so.
#[test]
fn a_target_below_its_floor_is_not_a_target() {
    let belt = last_target(&[]);
    let pick = belt.pick(&belt.settled(&[ARMOUR_T3, CHARMS]));
    assert_eq!(standing(&pick, 0), OfferStanding::BelowFloor { floor: 2 });
    assert_ne!(pick.answer, best(0, RevealRank::Target));
    assert!(pick.reroll, "no target is on offer");
}

/// Of two targets the one that leaves the better chance to finish: Cold
/// Resistance at T2, since Lightning Resistance may still land at T3.
#[test]
fn two_offered_targets_go_to_the_better_finish() {
    let missing = [(COLD, Some(2)), (LIGHTNING, Some(3))];
    let belt = suffix_reveal(DOUBLE_SLAM, &missing, &NO_REMOVAL);
    let pick = belt.pick(&belt.settled(&[LIGHTNING_T2, IGNITE, COLD_T2]));
    assert_eq!(pick.answer, best(2, RevealRank::Chance));
    let chance = |k: usize| offers(&pick, k)[0].chance.expect("a known chance");
    assert!(chance(2) > chance(0) && chance(0) > 0.0, "{pick:?}");
    // The number is the remainder's of the item that option leaves.
    let rest = belt
        .engine
        .remainder(&belt.guide, &belt.after(COLD_T2))
        .unwrap();
    assert_eq!(rest.chance.chance, Some(chance(2)));

    // Swapped floors, swapped pick: it is not the order, nor the name.
    let missing = [(COLD, Some(3)), (LIGHTNING, Some(2))];
    let belt = suffix_reveal(DOUBLE_SLAM, &missing, &NO_REMOVAL);
    let pick = belt.pick(&belt.settled(&[LIGHTNING_T2, IGNITE, COLD_T2]));
    assert_eq!(pick.answer, best(0, RevealRank::Chance));
}

/// The cost leads the chance where every target on offer has one; with one
/// missing, the chance decides as with prices off.
#[test]
fn a_cost_ranks_only_when_every_option_has_one() {
    let missing = [(COLD, Some(2)), (LIGHTNING, Some(3))];
    let belt = suffix_reveal(DOUBLE_SLAM, &missing, &NO_REMOVAL);
    let set = belt.settled(&[LIGHTNING_T2, IGNITE, COLD_T2]);
    // What is left after Lightning Resistance is a Cold Resistance: here the
    // cheaper of the two, though the less likely.
    let after_lightning = |route: &Route| route.steps[0].targets == [COLD];
    let full = belt.pick_with(&set, |r| Some(if after_lightning(r) { 4.0 } else { 5.0 }));
    assert_eq!(full.answer, best(0, RevealRank::Cost));
    assert_eq!(offers(&full, 0)[0].cost, Some(4.0));
    // The option the route cannot finish from has none, and is no target.
    assert_eq!(offers(&full, 1)[0].cost, None);

    let partial = belt.pick_with(&set, |r| after_lightning(r).then_some(4.0));
    assert_eq!(partial.answer, best(2, RevealRank::Chance));
    assert_eq!(partial.answer, belt.pick(&set).answer);
}

// --- No target --------------------------------------------------------------

/// With no target on offer, the one that keeps a competitor out of the next
/// exalt: by the chance where a miss ends the craft, by the cost where the
/// craft always finishes.
#[test]
fn no_target_takes_the_option_that_helps_the_next_exalt() {
    let missing = [(COLD, Some(2))];
    let belt = suffix_reveal(SLAM, &missing, &NO_REMOVAL);
    let set = belt.settled(&[IGNITE, STRENGTH_DEXTERITY]);
    assert_eq!(belt.pick(&set).answer, best(1, RevealRank::Chance));

    let belt = suffix_reveal(SLAM, &missing, &[]);
    let set = belt.settled(&[IGNITE, STRENGTH_DEXTERITY]);
    let prices = one_each();
    let pick = belt.pick_with(&set, per_item(&prices));
    assert_eq!(pick.answer, best(1, RevealRank::Cost));
    let cost = |k: usize| offers(&pick, k)[0].cost.expect("a full cost");
    assert!(cost(1) < cost(0));
}

/// Equal options are a tie, the worse one left out of it; and with prices off
/// two that both always finish are equal.
#[test]
fn equal_options_are_a_tie() {
    let missing = [(COLD, Some(2))];
    let belt = suffix_reveal(SLAM, &missing, &NO_REMOVAL);
    let set = belt.settled(&[STRENGTH_DEXTERITY, IGNITE, STRENGTH_INTELLIGENCE]);
    assert_eq!(belt.pick(&set).answer, tie(&[0, 2]));

    let belt = suffix_reveal(SLAM, &missing, &[]);
    let set = belt.settled(&[STRENGTH_DEXTERITY, IGNITE]);
    assert_eq!(belt.pick(&set).answer, tie(&[0, 1]));
    let prices = one_each();
    let priced = belt.pick_with(&set, per_item(&prices));
    assert_eq!(priced.answer, best(0, RevealRank::Cost), "the control");
}

/// Reroll or take: only on a step with the omen, and beside the best of these
/// all the same.
#[test]
fn no_target_with_echoes_says_reroll_or_take() {
    let missing = [(COLD, Some(2))];
    let belt = suffix_reveal(SLAM, &missing, &NO_REMOVAL);
    let set = belt.settled(&[IGNITE, STRENGTH_DEXTERITY]);
    let pick = belt.pick(&set);
    assert_eq!(pick.answer, best(1, RevealRank::Chance));
    assert!(pick.reroll);

    // The step without the omen, which the player blocks.
    let mut block = NO_REMOVAL.to_vec();
    block.push(ECHOES);
    let plain = suffix_reveal(SLAM, &missing, &block);
    let pick = plain.pick(&set);
    assert_eq!(pick.answer, best(1, RevealRank::Chance));
    assert!(!pick.reroll);

    // A target on offer is never rerolled away.
    assert!(!belt.pick(&belt.settled(&[IGNITE, COLD_T2])).reroll);
}

/// The omen rerolls once: after another set the best of these is taken.
#[test]
fn a_second_set_drops_the_reroll_advice() {
    let belt = suffix_reveal(SLAM, &[(COLD, Some(2))], &NO_REMOVAL);
    let first = belt.settled(&[IGNITE, STRENGTH_DEXTERITY]);
    let second = RevealSet {
        earlier_set: true,
        ..first.clone()
    };
    let (first, second) = (belt.pick(&first), belt.pick(&second));
    assert!(first.reroll && !second.reroll);
    assert_eq!(first.answer, second.answer);
    assert_eq!(first.options, second.options);
}

// --- No pick ----------------------------------------------------------------

/// One option unread: no best, though a target is on offer; the others are
/// still judged. One the guide would call an unexpected change does not fit.
#[test]
fn an_unread_option_gives_no_pick() {
    let belt = last_target(&[]);
    let mut options = belt.settled(&[ARMOUR_T2, CHARMS]).options;
    options.push(RevealOption::Unread);
    let pick = belt.pick(&set(options));
    let unread = NoPick::Unread { options: vec![2] };
    assert_eq!(pick.answer, RevealAnswer::NoPick(unread));
    assert!(!pick.reroll);
    assert_eq!(standing(&pick, 0), OfferStanding::Target { floor: 2 });
    assert_eq!(standing(&pick, 1), OfferStanding::Other);
    assert_eq!(pick.options[2], OptionWorth::Unread);

    // A suffix in the place of an unrevealed prefix, and a reader's no fit.
    let mut options = belt.settled(&[ARMOUR_T2, COLD_T2]).options;
    options.push(RevealOption::NoFit);
    let pick = belt.pick(&set(options));
    let strangers = NoPick::NoFit {
        options: vec![1, 2],
    };
    assert_eq!(pick.answer, RevealAnswer::NoPick(strangers));
    assert_eq!(standing(&pick, 0), OfferStanding::Target { floor: 2 });
}

/// A set that may miss an option names no best, not even its one target.
#[test]
fn an_incomplete_set_gives_no_pick() {
    let belt = last_target(&[]);
    let complete = belt.settled(&[ARMOUR_T2, CHARMS]);
    let incomplete = RevealSet {
        complete: false,
        ..complete.clone()
    };
    let pick = belt.pick(&incomplete);
    assert_eq!(pick.answer, RevealAnswer::NoPick(NoPick::Incomplete));
    assert!(!pick.reroll);
    let whole = belt.pick(&complete);
    assert_eq!(whole.answer, best(0, RevealRank::Target));
    assert_eq!(pick.options, whole.options);
}

/// 12% fits both tiers of the flask-charge modifier. Wanted at T1 the tier
/// decides; wanted at T2 either is the target.
#[test]
fn a_tier_span_that_changes_the_winner_gives_no_pick() {
    let either = |belt: &Waiting| {
        let span = [FLASKS_T1, FLASKS_T2].map(|tier| belt.after(tier)).to_vec();
        set(vec![
            RevealOption::Offers(vec![belt.after(CHARMS)]),
            RevealOption::Offers(span),
        ])
    };
    let belt = flasks_wanted(1);
    let pick = belt.pick(&either(&belt));
    let undecided = NoPick::TierNotSettled { options: vec![1] };
    assert_eq!(pick.answer, RevealAnswer::NoPick(undecided));
    assert!(!pick.reroll);
    let standings: Vec<OfferStanding> = offers(&pick, 1).iter().map(|o| o.standing).collect();
    assert_eq!(
        standings,
        [
            OfferStanding::Target { floor: 1 },
            OfferStanding::BelowFloor { floor: 1 },
        ]
    );

    let belt = flasks_wanted(2);
    let pick = belt.pick(&either(&belt));
    assert_eq!(pick.answer, best(1, RevealRank::Target));

    // Nor does a span matter that is no target at either tier.
    let belt = last_target(&[]);
    let mut set = either(&belt);
    set.options
        .push(RevealOption::Offers(vec![belt.after(ARMOUR_T2)]));
    assert_eq!(belt.pick(&set).answer, best(2, RevealRank::Target));
}

// --- Listed routes, and the guide's own state -------------------------------

/// A listed route's chance is unknown: a lone target is still the pick,
/// several tie, and with none nothing sets the options apart. A cost is never
/// asked for.
#[test]
fn a_listed_route_ranks_by_targets_alone() {
    let listed = |blueprint: &str, list: &[(&str, Option<u32>)]| {
        let engine = engine(&[
            "reveal-odds/test-reveal.toml",
            "reveal-odds/test-reveal-echoes.toml",
        ]);
        let text = item_text("last-desecration/belt-unrevealed.txt");
        Waiting::at(engine, blueprint, text, &targets(list), &[])
    };
    let priced = |belt: &Waiting, offers: &[&str]| {
        belt.pick_with(&belt.settled(offers), |_| {
            panic!("a listed route has no cost")
        })
    };
    let two = [(LIFE, Some(3)), (ARMOUR, Some(2)), (FLASKS, Some(1))];

    let belt = listed("test-reveal", &two);
    let lone = priced(&belt, &[CHARMS, ARMOUR_T2]);
    assert_eq!(lone.answer, best(1, RevealRank::Target));
    assert_eq!(offers(&lone, 1)[0].chance, None);
    let several = priced(&belt, &[FLASKS_T1, CHARMS, ARMOUR_T2]);
    assert_eq!(several.answer, tie(&[0, 2]));
    let none = priced(&belt, &[CHARMS, ARMOUR_T3]);
    assert_eq!(none.answer, RevealAnswer::NoPick(NoPick::NoDifference));
    assert!(!none.reroll);

    // With the omen, a reroll is still the better half.
    let belt = listed("test-reveal-echoes", &two);
    let none = priced(&belt, &[CHARMS, ARMOUR_T3]);
    assert_eq!(none.answer, RevealAnswer::NoPick(NoPick::NoDifference));
    assert!(none.reroll);
}

/// What is left of the route is planned with the guide's own switches: a craft
/// that may take the two-sided slam counts it after an option.
#[test]
fn an_option_is_weighed_with_the_guides_switches() {
    let ring = item_text("engine/ring-rare-mana-fire.txt");
    let suffix = "{ Suffix Modifier \"of the Kiln\"";
    assert!(ring.contains(suffix));
    let dexterity =
        "{ Suffix Modifier \"of the Jaguar\" (Tier: 2) — Attribute }\n+29(28-30) to Dexterity";
    let text = ring.replace(suffix, &format!("{PREFIX}\n{dexterity}\n{suffix}"));
    let list = targets(&[(LIFE, Some(4)), (FIRE, Some(5)), (COLD, Some(4))]);
    let mut belt = Waiting::at(shipped(), DOUBLE_SLAM, text, &list, &[]);
    let set = belt.settled(&[REMNANTS]);
    let slams = |belt: &Waiting| {
        let seen = std::cell::Cell::new(false);
        belt.pick_with(&set, |route| {
            seen.set(route.steps.iter().any(|s| s.two_sided.is_some()));
            None
        });
        seen.get()
    };
    assert!(!slams(&belt));
    let switches = Switches {
        two_sided: true,
        ..belt.guide.switches()
    };
    belt.guide = belt
        .engine
        .start_with(DOUBLE_SLAM, &belt.item, &list, &[], switches)
        .unwrap()
        .guide;
    assert!(slams(&belt));
}

/// A guide at another step, or one that is not waiting for a grab, has no
/// reveal to judge.
#[test]
fn a_guide_at_another_step_is_refused() {
    let belt = last_target(&[]);
    let before = item("last-desecration/belt-2p1s.txt");
    let set = belt.settled(&[ARMOUR_T2]);
    let refused = |guide: &Guide, item: &Item| {
        belt.engine
            .reveal_pick(guide, item, &set, |_| None)
            .unwrap_err()
    };
    let desecrate = belt
        .engine
        .start(SLAM, &before, &belt.guide.targets, &[])
        .unwrap()
        .guide;
    assert!(matches!(
        refused(&desecrate, &before),
        GuideError::StepNotTakeable { step, .. } if step == "desecrate-last"
    ));
    let mut done = belt.guide.clone();
    done.status = Status::Done;
    assert!(matches!(
        refused(&done, &belt.item),
        GuideError::NotActive { .. }
    ));
}
