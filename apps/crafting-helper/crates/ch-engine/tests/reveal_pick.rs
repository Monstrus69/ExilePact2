//! Which modifier of a reveal's offer is best for the craft
//! ([`ch_engine::Engine::reveal_pick`]; docs/models/crafting-slots-spec.md,
//! "Reveal pick"), over the shipped blueprints and the constructed belts in
//! `tests/items/last-desecration/` (see its README): a belt, or the helmet
//! of Live 3, that waits for its reveal, and that item with each offered
//! modifier in the unrevealed one's place, as the item read after the reveal
//! would show it.

mod common;

use ch_engine::ch_blueprint::catalogue::CATALOGUE;
use ch_engine::cost::{route_cost, PriceBook};
use ch_engine::{
    Engine, Guide, GuideError, NoPick, Odds, OfferStanding, OfferWorth, OptionWorth, OutcomeKind,
    RevealAnswer, RevealOption, RevealPick, RevealRank, RevealSet, Route, Status, Switches, Target,
    WhittleReach,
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

/// Level 2, and of the slams' tiers it keeps a lighter family out than
/// Strength: the easier to take off again, and the worse for the next exalt.
const CHARGES_T6: &str = "{ Desecrated Suffix Modifier \"of Plenty\" (Tier: 6) — Charm }
8(5-10)% increased Charm Charges gained";

// A Cryptic Helm's prefixes. The first three are what the owner's helmet was
// offered on 2026-12-27, the last the target its reveal was for.
const RARITY_T3: &str = "{ Desecrated Prefix Modifier \"Magpie's\" (Tier: 3) }
10(8-11)% increased Rarity of Items found";
const DEFENCES_T5: &str =
    "{ Desecrated Prefix Modifier \"Fencer's\" (Tier: 5) — Defences, Armour, Evasion }
47(43-55)% increased Armour and Evasion";
const MANA_T10: &str = "{ Desecrated Prefix Modifier \"Beryl\" (Tier: 10) — Mana }
+10(10-14) to maximum Mana";
/// Level 54, one under the helmet's lowest, and as heavy in the next slam as
/// [`MANA_T10`]; of the same level as [`DEFENCES_T5`], [`MANA_T6`].
const MANA_T3: &str = "{ Desecrated Prefix Modifier \"Gentian\" (Tier: 3) — Mana }
+95(90-104) to maximum Mana";
const MANA_T6: &str = "{ Desecrated Prefix Modifier \"Cerulean\" (Tier: 6) — Mana }
+60(55-64) to maximum Mana";
const FLAT_DEFENCES_T1: &str =
    "{ Desecrated Prefix Modifier \"Sturdy\" (Tier: 1) — Defences, Armour, Evasion }
+90(86-102) to Armour
+85(79-94) to Evasion Rating";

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

/// The owner's helmet as it waited for its reveal in Live 3, with the five
/// targets and the route of that session, `text` in its place.
fn helmet_as(text: String, block: &[&str]) -> Waiting {
    let mut list = targets(&[
        ("prefix-increased-armour-and-evasion-2", Some(1)),
        (COLD, Some(2)),
        ("suffix-to-dexterity", Some(3)),
    ]);
    // "As high as possible", as the app sends them.
    list.push(Target::flexible(LIFE));
    list.push(Target::flexible("prefix-to-armour-2"));
    Waiting::at(shipped(), DOUBLE_SLAM, text, &list, block)
}

fn helmet(block: &[&str]) -> Waiting {
    helmet_as(item_text("last-desecration/helmet-unrevealed.txt"), block)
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

fn tie(options: &[usize], by: RevealRank) -> RevealAnswer {
    RevealAnswer::Tie {
        options: options.to_vec(),
        by,
    }
}

const NO_DIFFERENCE: RevealAnswer = RevealAnswer::NoPick(NoPick::NoDifference);
/// The easiest to remove, and of the lowest level on offer.
const EASIEST: RevealRank = RevealRank::Removal { lowest_level: true };
/// The easiest to remove of those a better next step left.
const EASIEST_LEFT: RevealRank = RevealRank::Removal {
    lowest_level: false,
};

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

/// The chance of the route's next step after option `k`.
fn next_chance(pick: &RevealPick, k: usize) -> f64 {
    let next = offers(pick, k)[0].next.as_ref().expect("a next step");
    next.chance.expect("a known chance")
}

/// How sure a whittle takes option `k` off again, and its level.
fn whittle(pick: &RevealPick, k: usize) -> (WhittleReach, u32) {
    let whittle = offers(pick, k)[0].whittle.expect("levels that rank");
    (whittle.reach, whittle.level)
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

/// Baseline: where a target is on offer, or a known chance or cost names one
/// option, that one is the pick, though another is easier to take off again
/// and hits as often or more on the next step.
#[test]
fn a_target_or_a_known_number_is_never_overruled_baseline() {
    let easiest = helmet(&[]);
    let set = easiest.settled(&[MANA_T10, FLAT_DEFENCES_T1, RARITY_T3]);
    assert_eq!(easiest.pick(&set).answer, best(1, RevealRank::Target));

    // The chance: with no Orb of Annulment some misses cannot be taken off.
    let missing = [(COLD, Some(2))];
    let belt = suffix_reveal(SLAM, &missing, &["orb-of-annulment"]);
    let set = belt.settled(&[CHARGES_T6, STRENGTH_DEXTERITY]);
    let pick = belt.pick(&set);
    let chance = |k: usize| offers(&pick, k)[0].chance.expect("a known chance");
    assert!(chance(0) < chance(1) && chance(1) < 1.0, "{pick:?}");
    assert_eq!(pick.answer, best(1, RevealRank::Chance));

    // The cost, on a craft that always finishes.
    let belt = suffix_reveal(SLAM, &missing, &[]);
    let prices = one_each();
    let pick = belt.pick_with(
        &belt.settled(&[CHARGES_T6, STRENGTH_DEXTERITY]),
        per_item(&prices),
    );
    assert_eq!(pick.answer, best(1, RevealRank::Cost));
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

/// Equal options are a tie, the worse one left out of it; with prices off two
/// that both always finish are equal by that chance, and by the two keys after
/// it when they keep the same out of the next exalt and are of one level.
#[test]
fn equal_options_are_a_tie() {
    let missing = [(COLD, Some(2))];
    let belt = suffix_reveal(SLAM, &missing, &NO_REMOVAL);
    let set = belt.settled(&[STRENGTH_DEXTERITY, IGNITE, STRENGTH_INTELLIGENCE]);
    assert_eq!(belt.pick(&set).answer, tie(&[0, 2], RevealRank::Chance));

    let belt = suffix_reveal(SLAM, &missing, &[]);
    let set = belt.settled(&[STRENGTH_DEXTERITY, STRENGTH_INTELLIGENCE]);
    let pick = belt.pick(&set);
    assert_eq!(offers(&pick, 0)[0].chance, Some(1.0));
    assert_eq!(pick.answer, tie(&[0, 1], RevealRank::Chance));
}

/// Equal by the numbers, the better next step is the pick, though another is
/// easier to remove; unknown numbers, the same.
#[test]
fn with_no_target_the_better_next_step_is_the_pick() {
    // Both always finish.
    let belt = suffix_reveal(SLAM, &[(COLD, Some(2))], &[]);
    let set = belt.settled(&[CHARGES_T6, STRENGTH_DEXTERITY]);
    let pick = belt.pick(&set);
    let chance = |k: usize| offers(&pick, k)[0].chance;
    assert_eq!((chance(0), chance(1)), (Some(1.0), Some(1.0)));
    assert_eq!(pick.answer, best(1, RevealRank::NextStep));
    assert!(pick.reroll);
    assert!(next_chance(&pick, 1) > next_chance(&pick, 0));
    assert_eq!(whittle(&pick, 0), (WhittleReach::Alone, 2));
    assert_eq!(whittle(&pick, 1), (WhittleReach::NotCertain, 65));
    // The chance is that of the step the guide would show next.
    let rest = belt
        .engine
        .remainder(&belt.guide, &belt.after(STRENGTH_DEXTERITY));
    let Some(Odds::Known { percent, .. }) = &rest.unwrap().steps[0].odds else {
        panic!("no odds");
    };
    assert_eq!(next_chance(&pick, 1), percent / 100.0);

    // Neither has a known chance to finish.
    let helmet = helmet(&[]);
    let pick = helmet.pick(&helmet.settled(&[RARITY_T3, DEFENCES_T5]));
    assert_eq!(offers(&pick, 1)[0].chance, None);
    assert_eq!(pick.answer, best(1, RevealRank::NextStep));
    assert_eq!(whittle(&pick, 0), (WhittleReach::Alone, 10));
    assert_eq!(whittle(&pick, 1), (WhittleReach::Alone, 33));
}

/// Where the next step hits as often, the lowest modifier level a whittle
/// takes; it is called the lowest on offer only when it is.
#[test]
fn with_no_target_the_easiest_to_remove_is_the_pick() {
    let helmet = helmet(&[]);
    let pick = helmet.pick(&helmet.settled(&[DEFENCES_T5, MANA_T10]));
    assert_eq!(next_chance(&pick, 0), next_chance(&pick, 1));
    assert_eq!(pick.answer, best(1, EASIEST));
    let turned = helmet.pick(&helmet.settled(&[MANA_T10, DEFENCES_T5]));
    assert_eq!(turned.answer, best(0, EASIEST));

    // Rarity, of a lower level, was behind by the next step.
    let pick = helmet.pick(&helmet.settled(&[RARITY_T3, MANA_T3, DEFENCES_T5]));
    assert_eq!(whittle(&pick, 0), (WhittleReach::Alone, 10));
    assert_eq!(whittle(&pick, 1), (WhittleReach::Alone, 54));
    assert_eq!(pick.answer, best(2, EASIEST_LEFT));
}

/// With a suffix of level 12 beside it an option over that level is the lowest
/// prefix alone: a whittle takes it only with Omen of Sinistral Erasure, and
/// with that omen blocked its level counts no more.
#[test]
fn a_whittle_that_needs_an_erasure_omen_comes_second() {
    let low = "{ Suffix Modifier \"of the Salamander\" (Tier: 7) — Elemental, Fire, Resistance }
+12(11-15)% to Fire Resistance";
    let text = item_text("last-desecration/helmet-unrevealed.txt");
    let text = format!("{}\n{low}\n", text.trim_end());
    let offered = [MANA_T3, DEFENCES_T5, MANA_T10];

    let with = helmet_as(text.clone(), &[]);
    let pick = with.pick(&with.settled(&offered));
    assert_eq!(whittle(&pick, 0), (WhittleReach::WithErasure, 54));
    assert_eq!(whittle(&pick, 1), (WhittleReach::WithErasure, 33));
    assert_eq!(whittle(&pick, 2), (WhittleReach::Alone, 1));
    assert_eq!(pick.answer, best(2, EASIEST));
    // Of two that need it, the lower level.
    let pick = with.pick(&with.settled(&offered[..2]));
    assert_eq!(pick.answer, best(1, EASIEST));

    let without = helmet_as(text.clone(), &["omen-of-sinistral-erasure"]);
    let pick = without.pick(&without.settled(&offered));
    assert_eq!(whittle(&pick, 1), (WhittleReach::NotCertain, 33));
    assert_eq!(pick.answer, best(2, EASIEST));
    let pick = without.pick(&without.settled(&offered[..2]));
    assert_eq!(pick.answer, NO_DIFFERENCE);
    // The other side's omen is no matter.
    let other = helmet_as(text, &["omen-of-dextral-erasure"]);
    let pick = other.pick(&other.settled(&offered[..2]));
    assert_eq!(pick.answer, best(1, EASIEST));
}

/// Levels rank nothing where no whittle would be used, or where what it takes
/// is not known: with the orb or the omen blocked, beside a mark, or beside a
/// modifier whose level is not known.
#[test]
fn a_mark_or_a_blocked_whittle_ranks_nothing_by_level() {
    let text = item_text("last-desecration/helmet-unrevealed.txt");
    let beside = |suffix: &str| helmet_as(format!("{}\n{suffix}\n", text.trim_end()), &[]);
    let judged = |helmet: Waiting| {
        let pick = helmet.pick(&helmet.settled(&[DEFENCES_T5, MANA_T10]));
        let next = |k: usize| offers(&pick, k)[0].next.clone();
        assert_eq!(next(0), next(1), "the first key sets nothing apart");
        let read = [0, 1].map(|k| offers(&pick, k)[0].whittle.is_some());
        assert_eq!(read[0], read[1]);
        (pick.answer, read[0])
    };
    let nothing = (NO_DIFFERENCE, false);
    assert_eq!(judged(helmet(&["chaos-orb"])), nothing);
    assert_eq!(judged(helmet(&["omen-of-whittling"])), nothing);
    let mark = "{ Suffix Modifier \"\" (Tier: 1) }\nForgemark — Unscalable Value";
    assert_eq!(judged(beside(mark)), nothing);
    let stranger = "{ Suffix Modifier \"of Nowhere\" (Tier: 1) }\n+3 to Constructed Words";
    assert_eq!(judged(beside(stranger)), nothing);
    // The control: an ordinary third suffix.
    let ordinary = "{ Suffix Modifier \"of the Volcano\" (Tier: 3) — Elemental, Fire, Resistance }
+33(31-35)% to Fire Resistance";
    assert_eq!(judged(beside(ordinary)), (best(1, EASIEST), true));
}

/// No known number, the same next chance and one level: any will do. With one
/// behind them the equal ones are a tie, by what put it there.
#[test]
fn equal_in_everything_compared_is_no_difference() {
    let helmet = helmet(&[]);
    let pick = helmet.pick(&helmet.settled(&[DEFENCES_T5, MANA_T6]));
    assert_eq!(next_chance(&pick, 0), next_chance(&pick, 1));
    assert_eq!(whittle(&pick, 0), whittle(&pick, 1));
    assert_eq!(pick.answer, NO_DIFFERENCE);
    assert!(pick.reroll);

    let pick = helmet.pick(&helmet.settled(&[DEFENCES_T5, RARITY_T3, MANA_T6]));
    assert_eq!(pick.answer, tie(&[0, 2], RevealRank::NextStep));
    let pick = helmet.pick(&helmet.settled(&[DEFENCES_T5, MANA_T3, MANA_T6]));
    assert_eq!(pick.answer, tie(&[0, 2], EASIEST));
}

/// Live 3's helmet, targets, route and options: the owner took the Mana, the
/// app named none. One remainder for each option, as before the two keys, and
/// the answer in time to choose by.
#[test]
fn the_live_3_helmet_takes_the_mana() {
    let helmet = helmet(&[]);
    let set = helmet.settled(&[RARITY_T3, DEFENCES_T5, MANA_T10]);
    let planned = std::cell::Cell::new(0);
    let begun = std::time::Instant::now();
    let pick = helmet.pick_with(&set, |_| {
        planned.set(planned.get() + 1);
        None
    });
    let took = begun.elapsed();
    assert!(took < std::time::Duration::from_secs(2), "{took:?}");
    assert_eq!(planned.get(), 3);

    assert_eq!(pick.answer, best(2, EASIEST));
    assert!(pick.reroll, "the step uses Omen of Abyssal Echoes");
    for k in 0..3 {
        assert_eq!(standing(&pick, k), OfferStanding::Other);
        assert_eq!(offers(&pick, k)[0].chance, None);
        let next = offers(&pick, k)[0].next.as_ref().unwrap();
        assert_eq!(next.uses, "perfect-exalted-orb");
        assert_eq!(next.omens, ["omen-of-sinistral-exaltation"]);
    }
    // The next slam puts the Rarity behind, then the level decides.
    let percent = |k: usize| (next_chance(&pick, k) * 10_000.0).round() / 100.0;
    assert_eq!([0, 1, 2].map(percent), [29.85, 35.09, 35.09]);
    let whittles = [0, 1, 2].map(|k| whittle(&pick, k));
    assert_eq!(whittles, [10, 33, 1].map(|l| (WhittleReach::Alone, l)));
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

/// A listed route's chance is unknown: a lone target is still the pick and
/// several tie. With none its next step is not known either, and of two that no
/// whittle takes nothing sets one apart; a lower level does. A cost is never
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
    assert_eq!(several.answer, tie(&[0, 2], RevealRank::Target));
    let none = priced(&belt, &[CHARMS, ARMOUR_T3]);
    assert_eq!(none.answer, NO_DIFFERENCE);
    assert!(!none.reroll);
    let armour_t9 = "{ Desecrated Prefix Modifier \"Studded\" (Tier: 9) — Defences, Armour }
+30(23-51) to Armour";
    let easier = priced(&belt, &[CHARMS, armour_t9]);
    assert_eq!(easier.answer, best(1, EASIEST));
    assert_eq!(offers(&easier, 1)[0].next, None);

    // With the omen, a reroll is still the better half.
    let belt = listed("test-reveal-echoes", &two);
    let none = priced(&belt, &[CHARMS, ARMOUR_T3]);
    assert_eq!(none.answer, NO_DIFFERENCE);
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
