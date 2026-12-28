//! The matcher, over tooltip lines built from the whittled ring's texts
//! (`ch-engine/tests/items/gear/rings-resist-whittle/`): each read is
//! classified against the item the step was shown on.

mod common;

use ch_engine::ch_data::{self, ClassData, DataMod, Kind, Section, Tier};
use ch_engine::ch_item::{Item, ItemClass, ModKind, Rarity};
use ch_watch::{
    classify, classify_step, classify_step_detailed, item_key, judge_step, ItemKey, MostChange,
    OptionBox, OptionRead, ReadKind, RefusalDetail, RevealPool, StepChange, TooltipBox,
    TooltipRead, Unreadable, UnrevealedChange,
};
use common::{as_read, parse, ring, ring_text, tooltip, Tip};
use qt_screen::{PixelLine, PixelRect};

fn read_of(tips: &[&Tip]) -> TooltipRead {
    TooltipRead::Boxes(tips.iter().map(|t| t.boxed()).collect())
}

fn changed(kind: ReadKind) -> Item {
    match kind {
        ReadKind::Changed(item) => *item,
        other => panic!("not a change: {other:?}"),
    }
}

fn key(item: &Item) -> ItemKey {
    item_key(item).expect("every explicit modifier joins")
}

fn has(key: &ItemKey, id: &str, tier: u32) -> bool {
    key.mods.iter().any(|(m, t)| m == id && *t == tier)
}

/// The start ring with its Strength suffix swapped for `with` (a header and
/// its lines).
fn start_with_suffix(with: &str) -> String {
    let text = ring_text("01-start");
    let lion = "{ Suffix Modifier \"of the Lion\" (Tier: 5) — Attribute }\n+18(17-20) to Strength";
    assert!(text.contains(lion));
    text.replace(lion, with)
}

#[test]
fn plain_tooltip_lines_match_the_items_mods() {
    let steps = [
        ("01-start", "02-chaos-fire"),
        ("02-chaos-fire", "03-whittle-cold"),
        ("03-whittle-cold", "05-revealed-lightning"),
        ("02-chaos-fire", "06-chaos-below-floor"),
        ("05-revealed-lightning", "07-revealed-wrong"),
    ];
    for (before, after) in steps {
        let tip = tooltip(&ring_text(after), false);
        let read = changed(classify(&read_of(&[&tip]), &ring(before)));
        assert_eq!(key(&read), key(&ring(after)), "{before} -> {after}");
    }
    // The plain form has no header to lean on: the sides and tiers come from
    // the templates and the values alone.
    let tip = tooltip(&ring_text("02-chaos-fire"), false);
    assert!(tip
        .lines
        .iter()
        .all(|l| !l.contains("Modifier") && !l.contains('(')));
    let read = changed(classify(&read_of(&[&tip]), &ring("01-start")));
    let k = key(&read);
    assert!(has(&k, "prefix-to-maximum-mana", 5), "{k:?}");
    assert!(has(&k, "suffix-to-fire-resistance", 3), "{k:?}");
    assert_eq!(k.mods.len(), 2);
}

#[test]
fn alt_tooltip_headers_give_side_and_tier() {
    // 13% increased Rarity fits a prefix tier and a suffix tier alike: the
    // plain form cannot tell them apart, the Alt form's header can.
    let raiding = start_with_suffix(
        "{ Suffix Modifier \"of Raiding\" (Tier: 2) — Drop }\n13(11-14)% increased Rarity of Items found",
    );
    let start = ring("01-start");
    assert_eq!(
        classify(&read_of(&[&tooltip(&raiding, false)]), &start),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    let read = changed(classify(&read_of(&[&tooltip(&raiding, true)]), &start));
    assert!(has(
        &key(&read),
        "suffix-increased-rarity-of-items-found",
        2
    ));
    assert_eq!(key(&read), key(&parse(&raiding)));

    let collector = raiding.replace(
        "Suffix Modifier \"of Raiding\" (Tier: 2) — Drop",
        "Prefix Modifier \"Collector's\" (Tier: 2) — Drop",
    );
    let read = changed(classify(&read_of(&[&tooltip(&collector, true)]), &start));
    assert!(has(
        &key(&read),
        "prefix-increased-rarity-of-items-found",
        2
    ));
    let side = read
        .modifiers
        .iter()
        .find(|m| m.affix_name.as_deref() == Some("Collector's"))
        .map(|m| m.kind);
    assert_eq!(side, Some(ModKind::Prefix));

    // A header's tier and the values agree: the revealed desecrated suffix
    // reads as its tier.
    let alt = tooltip(&ring_text("05-revealed-lightning"), true);
    let read = changed(classify(&read_of(&[&alt]), &ring("03-whittle-cold")));
    assert_eq!(key(&read), key(&ring("05-revealed-lightning")));

    // What an unrevealed modifier shows is not established yet: unreadable.
    let alt = tooltip(&ring_text("04-desecrated"), true);
    assert_eq!(
        classify(&read_of(&[&alt]), &ring("03-whittle-cold")),
        ReadKind::Unreadable(Unreadable::NotEstablished)
    );
}

#[test]
fn ocr_confusions_are_tolerated() {
    let tip = tooltip(&ring_text("02-chaos-fire"), false)
        .replace("Doom Loop", "D00m Loop")
        .replace("Amethyst Ring", "Amethyst R1ng")
        .replace("Requires: Level 20", "REQUIRES: Level 2O")
        .replace("Item Level: 76", "ltem Level:76")
        .replace("+7% to Chaos Resistance", "7% to Chaos Resistance.")
        .replace("+95 to maximum Mana", "+95 to rnaximum  Mana")
        .replace("+33% to Fire Resistance", "+3l to F1re resistance");
    let read = changed(classify(&read_of(&[&tip]), &ring("01-start")));
    assert_eq!(key(&read), key(&ring("02-chaos-fire")));
    let fire = read
        .modifiers
        .iter()
        .find(|m| m.affix_name.as_deref() == Some("of the Volcano"))
        .expect("the fire suffix");
    assert_eq!(fire.lines[0].values[0].value, 31.0);

    // Tolerance stops short of a different modifier: Cold is not Fire.
    let cold = tooltip(&ring_text("02-chaos-fire"), false)
        .replace("+33% to Fire Resistance", "+33% to Cold Resistance");
    let read = changed(classify(&read_of(&[&cold]), &ring("01-start")));
    assert!(has(&key(&read), "suffix-to-cold-resistance", 3));
}

#[test]
fn hybrid_mod_lines_match_one_modifier() {
    let hearth = start_with_suffix(
        "{ Suffix Modifier \"of the Hearth\" (Tier: 1) — Mana }\n18(18-22)% increased Mana Regeneration Rate\n15(15-15)% increased Light Radius",
    );
    let hybrid = parse(&hearth);
    assert!(has(
        &key(&hybrid),
        "suffix-increased-mana-regeneration-rate-2",
        1
    ));
    let tip = tooltip(&hearth, false);
    let read = changed(classify(&read_of(&[&tip]), &ring("01-start")));
    assert_eq!(key(&read), key(&hybrid));
    let suffix = read
        .modifiers
        .iter()
        .find(|m| m.kind == ModKind::Suffix)
        .expect("the hybrid suffix");
    assert_eq!(suffix.lines.len(), 2);
    assert_eq!(classify(&read_of(&[&tip]), &hybrid), ReadKind::Unchanged);
}

/// `ch-item`'s constructed crossbow with a hybrid Physical Damage and
/// Accuracy prefix beside the plain Physical Damage prefix, LF endings.
fn hybrid_crossbow_text() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ch-item/fixtures/constructed/crossbows-rare-hybrid-physical.txt"
    );
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.replace("\r\n", "\n")
}

/// The plain tooltip of a crossbow text with the plain and the hybrid
/// `#% increased Physical Damage` lines shown as one line of their sum, in
/// the plain one's place, and the hybrid's Accuracy line on its own.
fn summed_tooltip(text: &str, plain: &str, hybrid: &str, sum: &str) -> Tip {
    let mut tip = tooltip(text, false);
    let at = tip
        .lines
        .iter()
        .position(|l| l == plain)
        .expect("plain line");
    tip.lines[at] = sum.to_string();
    let hybrid_at = tip
        .lines
        .iter()
        .position(|l| l == hybrid)
        .expect("hybrid line");
    tip.lines.remove(hybrid_at);
    tip
}

#[test]
fn a_summed_hybrid_line_never_reads_as_another_item() {
    // What the plain tooltip shows for two modifiers with the same line is
    // not measured; if it sums them, the sum (92 + 28) is a tier of the plain
    // modifier and the hybrid's Accuracy alone a tier of the plain Accuracy
    // prefix, three prefixes the item could hold. That reading is not the
    // item: unreadable, never a change.
    let text = hybrid_crossbow_text();
    let crossbow = parse(&text);
    let own = key(&crossbow);
    assert!(has(&own, "prefix-increased-physical-damage", 5), "{own:?}");
    assert!(
        has(&own, "prefix-increased-physical-damage-2", 6),
        "{own:?}"
    );

    // Positive control: each modifier on its own line reads unchanged.
    let separate = tooltip(&text, false);
    assert_eq!(
        classify(&read_of(&[&separate]), &crossbow),
        ReadKind::Unchanged
    );

    let summed = summed_tooltip(
        &text,
        "92% increased Physical Damage",
        "28% increased Physical Damage",
        "120% increased Physical Damage",
    );
    assert!(summed.lines.contains(&"+55 to Accuracy Rating".to_string()));
    // The same lines, read as an item of their own, are a different item:
    // the summed line is the plain prefix's tier 4, the Accuracy line the
    // Accuracy prefix's tier 9.
    let read = classify(&read_of(&[&summed]), &crossbow);
    assert_eq!(
        read,
        ReadKind::Unreadable(Unreadable::Ambiguous),
        "summed line read as {read:?}"
    );

    // A sum past every plain tier (154 + 28) is unreadable too. Not by the
    // hybrid guard: no tier of the plain modifier holds 182, so the line
    // reads as no modifier at all.
    let high = text.replace(
        "{ Prefix Modifier \"Vicious\" (Tier: 5) — Damage, Physical, Attack }\n92(85-109)%",
        "{ Prefix Modifier \"Cruel\" (Tier: 3) — Damage, Physical, Attack }\n154(135-154)%",
    );
    assert_ne!(high, text);
    let high_item = parse(&high);
    let summed = summed_tooltip(
        &high,
        "154% increased Physical Damage",
        "28% increased Physical Damage",
        "182% increased Physical Damage",
    );
    let read = classify(&read_of(&[&summed]), &high_item);
    assert!(
        matches!(read, ReadKind::Unreadable(_)),
        "summed line read as {read:?}"
    );
}

#[test]
fn a_held_plain_pair_with_a_hybrids_lines_reads_as_a_change() {
    // The crossbow with the Reaver's hybrid swapped for a plain Accuracy
    // prefix: it holds plain %Physical (tier 5) and plain Accuracy (tier 8),
    // the two lines of the Physical Damage and Accuracy hybrid, and no
    // modifier shares a line with another.
    let reavers = "{ Prefix Modifier \"Reaver's\" (Tier: 6) — Damage, Physical, Attack }\n28(25-34)% increased Physical Damage\n+55(47-72) to Accuracy Rating\n";
    let focused =
        "{ Prefix Modifier \"Focused\" (Tier: 8) — Attack }\n+70(61-84) to Accuracy Rating\n";
    let calamity = "\n{ Suffix Modifier \"of Calamity\" (Tier: 3) — Attack, Critical }\n40(37-46)% increased Critical Hit Chance";
    let text = hybrid_crossbow_text();
    assert!(text.contains(reavers) && text.contains(calamity));
    let after = text.replace(reavers, focused);
    let before = after.replace(calamity, "");
    let prior = parse(&before);
    let own = key(&prior);
    assert!(has(&own, "prefix-increased-physical-damage", 5), "{own:?}");
    assert!(has(&own, "prefix-to-accuracy-rating", 8), "{own:?}");
    assert!(prior.modifiers.iter().all(|m| m.lines.len() == 1));

    // The step adds "of Calamity": both carriers are held by the item before
    // it, so no summed hybrid line can hide in the read, which is the
    // change it is in either form.
    for alt in [false, true] {
        let read = changed(classify(&read_of(&[&tooltip(&after, alt)]), &prior));
        assert_eq!(key(&read), key(&parse(&after)), "alt={alt}");
        assert!(
            has(&key(&read), "suffix-increased-critical-hit-chance", 3),
            "alt={alt}"
        );
    }
}

#[test]
fn unchanged_item_reads_as_unchanged() {
    for name in ["01-start", "02-chaos-fire", "08-whittle-lightning"] {
        let item = ring(name);
        for alt in [false, true] {
            let tip = tooltip(&ring_text(name), alt);
            assert_eq!(
                classify(&read_of(&[&tip]), &item),
                ReadKind::Unchanged,
                "{name} alt={alt}"
            );
        }
    }
    // Ids, tiers and rarity decide, not the desecrated mark: the whittled
    // ring after 05's reveal reads the same.
    let tip = tooltip(&ring_text("08-whittle-lightning"), false);
    assert_eq!(
        classify(&read_of(&[&tip]), &ring("05-revealed-lightning")),
        ReadKind::Unchanged
    );
}

#[test]
fn an_item_whose_key_does_not_join_never_reads_as_a_change() {
    // The start ring with its Strength suffix swapped for one the data does
    // not hold: the item has no key, so no read can say it changed.
    let unknown = parse(&start_with_suffix(
        "{ Suffix Modifier \"of Nowhere\" (Tier: 5) — Attribute }\n+18(17-20) to Nonsense",
    ));
    assert!(!unknown.has_unrevealed() && !unknown.has_fractured());
    assert_eq!(item_key(&unknown), None);
    for after in ["01-start", "02-chaos-fire"] {
        for alt in [false, true] {
            let tip = tooltip(&ring_text(after), alt);
            assert_eq!(
                classify(&read_of(&[&tip]), &unknown),
                ReadKind::Unreadable(Unreadable::UnknownModifier),
                "{after} alt={alt}"
            );
        }
    }
    // Positive control: the same reads against the start ring itself.
    let start = ring("01-start");
    let tip = tooltip(&ring_text("01-start"), false);
    assert_eq!(classify(&read_of(&[&tip]), &start), ReadKind::Unchanged);
    let tip = tooltip(&ring_text("02-chaos-fire"), false);
    assert_eq!(
        key(&changed(classify(&read_of(&[&tip]), &start))),
        key(&ring("02-chaos-fire"))
    );
}

#[test]
fn another_base_reads_as_another_item() {
    let start = ring("01-start");
    let ruby = tooltip(&ring_text("01-start"), false).replace("Amethyst Ring", "Ruby Ring");
    assert_eq!(classify(&read_of(&[&ruby]), &start), ReadKind::AnotherItem);

    let orb = TooltipBox::from_text(
        &["Exalted Orb"],
        &[
            "Stack Size: 3/20",
            "Augments a Rare item with a new random modifier",
        ],
        Some(Rarity::Other("Currency".into())),
    );
    let currency = TooltipRead::Boxes(vec![orb.clone()]);
    assert_eq!(classify(&currency, &start), ReadKind::AnotherItem);

    // Beside another item's tooltip, the item's own is read.
    let fire = tooltip(&ring_text("02-chaos-fire"), false);
    let both = TooltipRead::Boxes(vec![orb, fire.boxed()]);
    let read = changed(classify(&both, &start));
    assert_eq!(key(&read), key(&ring("02-chaos-fire")));

    // Two tooltips that both carry the base: which is the item is not known.
    let two = read_of(&[&fire, &tooltip(&ring_text("01-start"), false)]);
    assert_eq!(
        classify(&two, &start),
        ReadKind::Unreadable(Unreadable::SeveralTooltips)
    );

    // An item with no base type cannot be matched at all.
    let mut no_base = start.clone();
    no_base.base_type = None;
    assert_eq!(
        classify(&read_of(&[&fire]), &no_base),
        ReadKind::Unreadable(Unreadable::NoBaseType)
    );

    // No tooltip, a black copy and the overlay are their own answers.
    assert_eq!(
        classify(&TooltipRead::NoTooltip, &start),
        ReadKind::NoTooltip
    );
    assert_eq!(classify(&TooltipRead::Black, &start), ReadKind::NoTooltip);
    assert_eq!(classify(&TooltipRead::Covered, &start), ReadKind::Covered);
}

#[test]
fn an_unaccounted_line_makes_the_read_unreadable() {
    let start = ring("01-start");
    let fire = tooltip(&ring_text("02-chaos-fire"), false);
    assert!(matches!(
        classify(&read_of(&[&fire]), &start),
        ReadKind::Changed(_)
    ));

    let mut junk = fire.clone();
    junk.lines.push("Grants Skill: Level 5 Fireball".into());
    assert_eq!(
        classify(&read_of(&[&junk]), &start),
        ReadKind::Unreadable(Unreadable::UnaccountedLine)
    );

    // A known template with a value no tier holds is not accounted for.
    let too_high = fire
        .clone()
        .replace("+33% to Fire Resistance", "+80% to Fire Resistance");
    assert_eq!(
        classify(&read_of(&[&too_high]), &start),
        ReadKind::Unreadable(Unreadable::UnaccountedLine)
    );

    // A cut tooltip is never trusted.
    let mut cut = fire.boxed();
    cut.touches_edge = true;
    assert_eq!(
        classify(&TooltipRead::Boxes(vec![cut]), &start),
        ReadKind::Unreadable(Unreadable::Cut)
    );

    // A missing implicit line is not taken for a lost modifier.
    let mut no_implicit = fire;
    no_implicit.lines.retain(|l| l != "+7% to Chaos Resistance");
    assert_eq!(
        classify(&read_of(&[&no_implicit]), &start),
        ReadKind::Unreadable(Unreadable::MissingLine)
    );
}

#[test]
fn an_ambiguous_tier_makes_the_read_unreadable() {
    let start = ring("01-start");
    let base = tooltip(&ring_text("01-start"), false);
    // 11 to 20 lies in both tier 2 (10-15 to 18-26) and tier 3 (7-11 to
    // 14-20).
    let both = base.clone().replace(
        "+95 to maximum Mana",
        "Adds 11 to 20 Physical Damage to Attacks",
    );
    assert_eq!(
        classify(&read_of(&[&both]), &start),
        ReadKind::Unreadable(Unreadable::AmbiguousTier)
    );
    // 16 to 30 lies in tier 1 alone.
    let one = base.replace(
        "+95 to maximum Mana",
        "Adds 16 to 30 Physical Damage to Attacks",
    );
    let read = changed(classify(&read_of(&[&one]), &start));
    assert!(has(
        &key(&read),
        "prefix-adds-to-physical-damage-to-attacks",
        1
    ));
}

#[test]
fn rarity_is_read_or_the_read_is_unreadable() {
    let start = ring("01-start");
    let fire = tooltip(&ring_text("02-chaos-fire"), false);

    // No colour read.
    let mut unknown = fire.boxed();
    unknown.rarity = None;
    assert_eq!(
        classify(&TooltipRead::Boxes(vec![unknown]), &start),
        ReadKind::Unreadable(Unreadable::Rarity)
    );

    // A rare's colour with one name line.
    let mut one_line = fire.clone();
    one_line.name_lines.remove(0);
    assert_eq!(
        classify(&read_of(&[&one_line]), &start),
        ReadKind::Unreadable(Unreadable::Rarity)
    );

    // A magic item: one name line holding the base, one prefix, one suffix.
    let magic = Tip {
        rarity: Rarity::Magic,
        name_lines: vec!["Gentian Amethyst Ring of the Volcano".into()],
        lines: fire.lines.clone(),
    };
    let read = changed(classify(&read_of(&[&magic]), &start));
    assert_eq!(read.rarity, Rarity::Magic);
    assert_eq!(key(&read).rarity, Rarity::Magic);
    assert_eq!(key(&read).mods, key(&ring("02-chaos-fire")).mods);

    // A magic item with two suffixes, a normal item with a modifier: not
    // what the colour says.
    let mut two_suffixes = magic.clone();
    two_suffixes.lines.push("+32% to Cold Resistance".into());
    assert_eq!(
        classify(&read_of(&[&two_suffixes]), &start),
        ReadKind::Unreadable(Unreadable::Rarity)
    );
    let normal_with_mods = Tip {
        rarity: Rarity::Normal,
        name_lines: vec!["Amethyst Ring".into()],
        lines: fire.lines.clone(),
    };
    assert_eq!(
        classify(&read_of(&[&normal_with_mods]), &start),
        ReadKind::Unreadable(Unreadable::Rarity)
    );

    // A normal item with no explicit modifier reads as normal.
    let normal = Tip {
        rarity: Rarity::Normal,
        name_lines: vec!["Amethyst Ring".into()],
        lines: fire.lines[..3].to_vec(),
    };
    let read = changed(classify(&read_of(&[&normal]), &start));
    assert_eq!(read.rarity, Rarity::Normal);
    assert!(key(&read).mods.is_empty());
}

#[test]
fn the_read_item_joins_to_the_read_mods() {
    let start = ring("01-start");
    let after = ring("02-chaos-fire");
    let tip = tooltip(&ring_text("02-chaos-fire"), false);
    let read = changed(classify(&read_of(&[&tip]), &start));

    let joined = ch_data::join(&read);
    assert_eq!(joined.variant, Ok("all".to_string()));
    let mut ids: Vec<(String, u32)> = joined
        .mods
        .iter()
        .map(|m| {
            let found = m.matched().expect("every read modifier joins");
            (found.mod_id.clone(), found.tier)
        })
        .collect();
    ids.sort();
    assert_eq!(ids, key(&after).mods);

    // Every other field is the step's item's.
    assert_eq!(read.rarity, Rarity::Rare);
    assert_eq!(read.base_type, start.base_type);
    assert_eq!(read.name, start.name);
    assert_eq!(read.item_level, start.item_level);
    assert_eq!(read.requirements, start.requirements);
    let implicit = |item: &Item| {
        item.modifiers
            .iter()
            .filter(|m| m.kind == ModKind::Implicit)
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(implicit(&read), implicit(&start));

    // The lines are the data's templates with the read values.
    let texts: Vec<&str> = read
        .modifiers
        .iter()
        .filter(|m| matches!(m.kind, ModKind::Prefix | ModKind::Suffix))
        .flat_map(|m| m.lines.iter().map(|l| l.text.as_str()))
        .collect();
    assert_eq!(texts, ["+95 to maximum Mana", "+33% to Fire Resistance"]);
}

#[test]
fn measured_tooltip_lines_are_accounted_for() {
    // What the owner's screenshots show besides the item text (2026-10-29):
    // the class above the requirements, and the key hints the game draws
    // over the box, OCR spacing their small letters.
    let start = ring("01-start");
    let mut tip = tooltip(&ring_text("01-start"), false);
    tip.lines.insert(0, "RING".to_string());
    tip.lines.push("ALT INSPECT".to_string());
    tip.lines.push("P R t C E CHEC K".to_string());
    assert_eq!(classify(&read_of(&[&tip]), &start), ReadKind::Unchanged);

    // A line that only looks like a hint is still unaccounted for.
    let mut odd = tip.clone();
    odd.lines.push("ALT INSPECTION OF RINGS".to_string());
    assert_eq!(
        classify(&read_of(&[&odd]), &start),
        ReadKind::Unreadable(Unreadable::UnaccountedLine)
    );

    // The note under an unrevealed modifier, whose own line OCR does not
    // read: never read as the item without it.
    let mut veiled = tip.clone();
    veiled
        .lines
        .push("TAKE THIS ITEM TO THE WELL OF SOULS TO REVEAL THE DESECRATED MODIFIER".to_string());
    assert_eq!(
        classify(&read_of(&[&veiled]), &start),
        ReadKind::Unreadable(Unreadable::NotEstablished)
    );
    // Nor is an item that has one, whatever its tooltip shows.
    let plain = tooltip(&ring_text("04-desecrated"), false);
    assert_eq!(
        classify(&read_of(&[&plain]), &ring("04-desecrated")),
        ReadKind::Unreadable(Unreadable::NotEstablished)
    );
}

#[test]
fn a_class_line_read_short_is_the_class_line() {
    // OCR read `HELM` of the owner's `Helmet` (2026-12-27).
    let text = "Item Class: Helmets\nRarity: Rare\nCinder Crown\nBrimmed Helm\n--------\n\
        Item Level: 75\n--------\n\
        { Suffix Modifier \"of the Volcano\" (Tier: 3) — Elemental, Fire, Resistance }\n+33(31-35)% to Fire Resistance\n";
    let helmet = parse(text);
    let tip = |class: &str| {
        let mut tip = tooltip(text, false);
        tip.lines.insert(0, class.to_string());
        tip
    };
    let unaccounted = ReadKind::Unreadable(Unreadable::UnaccountedLine);
    for class in ["HELMET", "HELME", "HELM"] {
        let read = classify(&read_of(&[&tip(class)]), &helmet);
        assert_eq!(read, ReadKind::Unchanged, "{class}");
    }
    // Three letters, a number, the word's end instead of its beginning, or
    // another word say nothing of the class.
    for odd in ["HEL", "HELM 5", "LMET", "HELMS", "HELM OF"] {
        let read = classify(&read_of(&[&tip(odd)]), &helmet);
        assert_eq!(read, unaccounted, "{odd}");
    }
    // Nor does the same beginning anywhere but under the name lines.
    for at in [1, 2] {
        let mut lower = tooltip(text, false);
        lower.lines.insert(at, "HELM".to_string());
        let read = classify(&read_of(&[&lower]), &helmet);
        assert_eq!(read, unaccounted, "{at}");
    }
}

#[test]
fn a_belt_with_charm_slots_and_a_flask_implicit_reads_unchanged() {
    // A rare belt of the shape Live 1 could not read (2026-10-29): a charm
    // slot block, a requirement, a flask implicit, two prefixes and a
    // suffix. Its name and values are its own.
    let text = "Item Class: Belts\n\
        Rarity: Rare\n\
        Bramble Clasp\n\
        Utility Belt\n\
        --------\n\
        Charm Slots: 1\n\
        --------\n\
        Requires: Level 55\n\
        --------\n\
        Item Level: 79\n\
        --------\n\
        { Implicit Modifier }\n\
        20% of Flask Recovery applied Instantly\n\
        --------\n\
        { Prefix Modifier \"Virile\" (Tier: 3) — Life }\n\
        +131(120-139) to maximum Life\n\
        { Prefix Modifier \"Cobalt\" (Tier: 8) — Mana }\n\
        +19(15-24) to maximum Mana\n\
        { Suffix Modifier \"of the Goliath\" (Tier: 4) — Attribute }\n\
        +26(25-27) to Strength\n";
    let belt = parse(text);
    let k = key(&belt);
    assert!(has(&k, "prefix-to-maximum-life", 3), "{k:?}");
    assert!(has(&k, "prefix-to-maximum-mana", 8), "{k:?}");
    assert!(has(&k, "suffix-to-strength", 4), "{k:?}");

    // The plain tooltip names the class above the charm slots, as the shot
    // shows it.
    let mut tip = tooltip(text, false);
    tip.lines.insert(0, "BELT".to_string());
    assert_eq!(classify(&read_of(&[&tip]), &belt), ReadKind::Unchanged);
    assert_eq!(
        classify(&read_of(&[&tooltip(text, true)]), &belt),
        ReadKind::Unchanged
    );

    // Shot 13's requirement line as OCR read it over the stash (measured,
    // 2026-10-29): its first word split in two and mangled, the colon, the
    // level and its value intact. The part after the colon says what it is.
    let mangled = tip
        .clone()
        .replace("Requires: Level 55", "RQUEl S: LEVEL 55");
    assert_eq!(classify(&read_of(&[&mangled]), &belt), ReadKind::Unchanged);
    let with_attributes = tip
        .clone()
        .replace("Requires: Level 55", "RQUEl S: Level 55, 40 Str, 12 Int");
    assert_eq!(
        classify(&read_of(&[&with_attributes]), &belt),
        ReadKind::Unchanged
    );
    // Without the colon, or with more than a level and attributes after it,
    // the line is still unaccounted for.
    for odd in [
        "RQUEl S LEVEL 55",
        "RQUEl S: LEVEL 55 of all Spell Skills",
        "RQUEl S: 55",
    ] {
        let line = tip.clone().replace("Requires: Level 55", odd);
        assert_eq!(
            classify(&read_of(&[&line]), &belt),
            ReadKind::Unreadable(Unreadable::UnaccountedLine),
            "{odd}"
        );
    }

    // Negative control: one more Strength reads as the next tier up, a change.
    let stronger = tip.clone().replace("+26 to Strength", "+31 to Strength");
    let read = changed(classify(&read_of(&[&stronger]), &belt));
    assert!(has(&key(&read), "suffix-to-strength", 2));
}

/// A belt that rolled before 1.0 moved the tiers: its life prefix keeps its
/// name, and its value lies outside that tier's range now.
fn belt_with_life(name: &str, tier: u32, life: u32) -> String {
    format!(
        "Item Class: Belts\n\
        Rarity: Rare\n\
        Bramble Clasp\n\
        Utility Belt\n\
        --------\n\
        Item Level: 79\n\
        --------\n\
        {{ Prefix Modifier \"{name}\" (Tier: {tier}) — Life }}\n\
        +{life} to maximum Life\n\
        {{ Suffix Modifier \"of the Goliath\" (Tier: 4) — Attribute }}\n\
        +26(25-27) to Strength\n"
    )
}

#[test]
fn a_held_roll_outside_its_tiers_range_reads_unchanged() {
    // 107 lies in another tier's range (tier 4 since 1.0), 500 in none.
    for life in [107, 500] {
        let text = belt_with_life("Virile", 3, life);
        let belt = parse(&text);
        assert!(has(&key(&belt), "prefix-to-maximum-life", 3), "{life}");
        assert_eq!(
            classify(&read_of(&[&tooltip(&text, false)]), &belt),
            ReadKind::Unchanged,
            "{life}"
        );
    }
}

#[test]
fn a_new_roll_beside_a_held_one_outside_its_range_is_still_told() {
    let text = belt_with_life("Virile", 3, 107);
    let belt = parse(&text);
    let tip = |life: &str| tooltip(&text, false).replace("+107 to maximum Life", life);
    // One point off the held value: the value alone gives the tier.
    let read = changed(classify(&read_of(&[&tip("+108 to maximum Life")]), &belt));
    assert!(has(&key(&read), "prefix-to-maximum-life", 4));
    // A value the item does not hold and no tier has accounts for nothing.
    assert_eq!(
        classify(&read_of(&[&tip("+500 to maximum Life")]), &belt),
        ReadKind::Unreadable(Unreadable::UnaccountedLine)
    );
}

/// The owner's body armour after a desecration was revealed (2026-12-21,
/// constructed from their advanced copy in `ch-item`'s
/// `fixtures/constructed/`): a plain `#% increased Armour` prefix held from
/// before the step, a revealed desecrated `+# to maximum Life` prefix, and
/// two suffixes, one crafted.
fn revealed_armour_text() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ch-item/fixtures/constructed/body-armours-rare-revealed-desecrated.txt"
    );
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

const ATHLETES: &str = "{ Desecrated Prefix Modifier \"Athlete's\" (Tier: 5) — Life }\n+153(140-159) to maximum Life\n";

#[test]
fn a_revealed_desecrated_life_prefix_beside_a_held_armour_prefix_reads() {
    // Body armours roll the hybrid `#% increased Armour` with `+# to
    // maximum Life` (at most 42% and +49). The held 105% cannot carry a sum
    // (its value is unchanged) and no hybrid tier holds 105%, so the new
    // Life line is the plain modifier: the read is the revealed item, not
    // "the lines read more than one way".
    let after_text = revealed_armour_text();
    assert!(after_text.contains(ATHLETES));
    let after = parse(&after_text);
    let before = parse(&after_text.replace(ATHLETES, ""));
    for alt in [false, true] {
        let tip = tooltip(&after_text, alt);
        let read = changed(classify(&read_of(&[&tip]), &before));
        assert_eq!(key(&read), key(&after), "alt {alt}");
        assert_eq!(read.modifiers.iter().filter(|m| m.unrevealed).count(), 0);
        if alt {
            // The Alt form's header says the Life prefix is desecrated.
            let life = read
                .modifiers
                .iter()
                .find(|m| m.lines.iter().any(|l| l.template == "+# to maximum Life"))
                .expect("the Life prefix");
            assert!(life.desecrated, "{life:?}");
        }
    }
    // The revealed item itself reads unchanged.
    let tip = tooltip(&after_text, false);
    assert_eq!(classify(&read_of(&[&tip]), &after), ReadKind::Unchanged);
}

#[test]
fn a_held_armour_prefix_inside_the_hybrids_range_still_refuses_a_new_life_line() {
    // The control: a held `Layered` 40% Armour lies inside the hybrid's top
    // tier (39-42%), so it and a new Life line may be that one hybrid in
    // place of the plain prefix: still refused.
    let after_text = revealed_armour_text().replace(
        "{ Prefix Modifier \"Impenetrable\" (Tier: 1) — Armour }\n105(101-110)% increased Armour",
        "{ Prefix Modifier \"Layered\" (Tier: 7) — Armour }\n40(27-42)% increased Armour",
    );
    assert!(after_text.contains("Layered"));
    let before = parse(&after_text.replace(ATHLETES, ""));
    let tip = tooltip(&after_text, false);
    assert_eq!(
        classify(&read_of(&[&tip]), &before),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
}

/// The owner's body armour whose one prefix is the hybrid `#% increased
/// Evasion Rating` with `+# to maximum Life` (2026-12-22, constructed from
/// their advanced copy in `ch-item`'s `fixtures/constructed/`), its values
/// inside the plain modifiers' ranges too.
fn evasion_life_armour_text() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ch-item/fixtures/constructed/body-armours-rare-hybrid-evasion-life.txt"
    );
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

const STAGS: &str = "{ Prefix Modifier \"Stag's\" (Tier: 1) — Life, Evasion }\n41(39-42)% increased Evasion Rating\n+42(42-49) to maximum Life\n";
const POLAR_BEAR: &str = "{ Crafted Suffix Modifier \"of the Polar Bear\" (Tier: 3) — Elemental, Cold, Resistance }\n+32(31-35)% to Cold Resistance";

#[test]
fn a_held_hybrid_whose_lines_fit_two_plain_modifiers_reads_unchanged() {
    let text = evasion_life_armour_text();
    let item = parse(&text);
    for alt in [false, true] {
        let tip = tooltip(&text, alt);
        assert_eq!(
            classify(&read_of(&[&tip]), &item),
            ReadKind::Unchanged,
            "alt {alt}"
        );
    }
}

#[test]
fn a_step_beside_a_held_hybrid_reads_as_that_steps_change() {
    // The step that added the Cold Resistance suffix.
    let text = evasion_life_armour_text();
    assert!(text.contains(POLAR_BEAR));
    let before = parse(&text.replace(POLAR_BEAR, ""));
    let read = changed(classify(&read_of(&[&tooltip(&text, false)]), &before));
    assert_eq!(key(&read), key(&parse(&text)));
}

#[test]
fn a_hybrids_lines_the_item_does_not_hold_as_that_hybrid_stay_ambiguous() {
    let text = evasion_life_armour_text();
    assert!(text.contains(STAGS));
    let tip = tooltip(&text, false);
    let plain_evasion =
        "{ Prefix Modifier \"Plain\" (Tier: 7) — Evasion }\n41(27-42)% increased Evasion Rating\n";
    for (what, before) in [
        // One step may land the hybrid, another the two plain prefixes.
        ("no prefix", text.replace(STAGS, "")),
        // The hybrid with another value is not the one held.
        ("another value", text.replace("+42(42-49)", "+45(42-49)")),
        // The hybrid beside a plain prefix with one of its lines: that
        // prefix removed, or the hybrid swapped for a plain Life prefix.
        (
            "a held plain part",
            text.replace(STAGS, &format!("{STAGS}{plain_evasion}")),
        ),
    ] {
        assert_eq!(
            classify(&read_of(&[&tip]), &parse(&before)),
            ReadKind::Unreadable(Unreadable::Ambiguous),
            "{what}"
        );
    }
}

/// A step that can add at most `adds` modifiers and remove at most
/// `removes`.
fn at_most(adds: usize, removes: usize) -> StepChange {
    StepChange {
        most: Some(MostChange { adds, removes }),
        ..StepChange::default()
    }
}

/// A step that leaves a Forgemark or Bloodmark, or forges one.
const MARKS_OR_FORGES: StepChange = StepChange {
    most: None,
    marks_or_forges: true,
    unrevealed: UnrevealedChange::Nothing,
    essence: false,
};

/// A plain Evasion prefix with the value of the hybrid's Evasion line.
const PLAIN_EVASION: &str =
    "{ Prefix Modifier \"Plain\" (Tier: 7) — Evasion }\n41(27-42)% increased Evasion Rating\n";

#[test]
fn a_step_that_adds_one_modifier_settles_a_newly_landed_hybrid() {
    let text = evasion_life_armour_text();
    let before = parse(&text.replace(STAGS, ""));
    let read = read_of(&[&tooltip(&text, false)]);
    // The two plain prefixes would take two adds: told nothing, both
    // readings stand.
    assert_eq!(
        classify(&read, &before),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    // An add, and a swap that may take another modifier.
    for step in [at_most(1, 0), at_most(1, 1)] {
        let after = changed(classify_step(&read, &before, step));
        assert_eq!(key(&after), key(&parse(&text)), "{step:?}");
        assert!(
            after
                .modifiers
                .iter()
                .any(|m| m.kind == ModKind::Prefix && m.lines.len() == 2),
            "{step:?}"
        );
    }
    // Values count: a held hybrid with another value is removed for the read
    // one to be there, which a swap can do and an add cannot. The same
    // hybrid at the same tier is the same item to the guide.
    let other_value = parse(&text.replace("+42(42-49)", "+45(42-49)"));
    assert_eq!(
        classify_step(&read, &other_value, at_most(1, 0)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    assert_eq!(
        classify_step(&read, &other_value, at_most(1, 1)),
        ReadKind::Unchanged
    );
}

#[test]
fn a_step_that_can_add_two_keeps_a_newly_landed_hybrid_ambiguous() {
    let text = evasion_life_armour_text();
    let before = parse(&text.replace(STAGS, ""));
    let read = read_of(&[&tooltip(&text, false)]);
    assert_eq!(
        classify_step(&read, &before, at_most(2, 0)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    // Nor does a step that can produce neither reading settle one.
    assert_eq!(
        classify_step(&read, &before, at_most(0, 1)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
}

#[test]
fn a_bound_both_readings_fit_stays_ambiguous() {
    // A swap on an item that holds the plain Evasion prefix: it may add a
    // plain Life prefix, or take the Evasion prefix and land the hybrid.
    let text = evasion_life_armour_text();
    let before = parse(&text.replace(STAGS, PLAIN_EVASION));
    let read = read_of(&[&tooltip(&text, false)]);
    assert_eq!(
        classify_step(&read, &before, at_most(1, 1)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    // A step that takes a held hybrid with another value and may add two:
    // the read hybrid, or the two plain prefixes. Either alone would be
    // trusted, so neither is preferred for changing less.
    let other_value = parse(&text.replace("+42(42-49)", "+45(42-49)"));
    assert_eq!(
        classify_step(&read, &other_value, at_most(2, 1)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
}

#[test]
fn a_bound_does_not_lift_the_summed_line_refusals() {
    // The bound leaves one reading, the plain Life prefix beside the held
    // plain Evasion. Two modifiers that carry a hybrid's two lines are trusted
    // when nothing can be removed and the held one is as it was, as here.
    let armour = evasion_life_armour_text();
    let before = parse(&armour.replace(STAGS, PLAIN_EVASION));
    let read = changed(classify_step(
        &read_of(&[&tooltip(&armour, false)]),
        &before,
        at_most(1, 0),
    ));
    assert!(has(&key(&read), "prefix-increased-evasion-rating", 7));
    assert_eq!(read.prefix_count(), 2);

    // The crossbow's plain and hybrid Physical Damage shown as one sum, read
    // against the item that holds both and the item before the hybrid.
    let text = hybrid_crossbow_text();
    let reavers = "{ Prefix Modifier \"Reaver's\" (Tier: 6) — Damage, Physical, Attack }\n28(25-34)% increased Physical Damage\n+55(47-72) to Accuracy Rating\n";
    assert!(text.contains(reavers));
    let summed = read_of(&[&summed_tooltip(
        &text,
        "92% increased Physical Damage",
        "28% increased Physical Damage",
        "120% increased Physical Damage",
    )]);
    for before in [parse(&text), parse(&text.replace(reavers, ""))] {
        for step in [at_most(1, 0), at_most(1, 1), at_most(2, 1), at_most(0, 0)] {
            assert_eq!(
                classify_step(&summed, &before, step),
                ReadKind::Unreadable(Unreadable::Ambiguous),
                "{step:?}"
            );
        }
    }

    // An item two of whose modifiers share a line reads unchanged or not at
    // all, a plain removal told as one included.
    let calamity = "\n{ Suffix Modifier \"of Calamity\" (Tier: 3) — Attack, Critical }\n40(37-46)% increased Critical Hit Chance";
    assert!(text.contains(calamity));
    let removed = read_of(&[&tooltip(&text.replace(calamity, ""), false)]);
    assert_eq!(
        classify_step(&removed, &parse(&text), at_most(0, 1)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );

    // Nor any other reason: a tier that cannot be told stays untold.
    let start = ring("01-start");
    let two_tiers = tooltip(&ring_text("01-start"), false).replace(
        "+95 to maximum Mana",
        "Adds 11 to 20 Physical Damage to Attacks",
    );
    assert_eq!(
        classify_step(&read_of(&[&two_tiers]), &start, at_most(1, 1)),
        ReadKind::Unreadable(Unreadable::AmbiguousTier)
    );
    // And it adds none: a tooltip with one reading is that reading.
    let fire = read_of(&[&tooltip(&ring_text("02-chaos-fire"), false)]);
    assert_eq!(
        classify_step(&fire, &start, at_most(0, 0)),
        classify(&fire, &start)
    );
}

/// One of `ch-item`'s real amulets: the one with a Bloodmark, or the same
/// one forged.
fn real_amulet_text(name: &str) -> String {
    let path = format!(
        "{}/../ch-item/fixtures/real/amulets-magic-{name}-advanced.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .replace("\r\n", "\n")
}

const BLOODMARK: &str =
    "{ Suffix Modifier \"\" (Tier: 1) }\nBloodmarked by Rithva — Unscalable Value";

#[test]
fn an_item_with_a_bloodmark_is_unreadable_on_hover() {
    let text = real_amulet_text("bloodmark");
    assert!(text.contains(BLOODMARK));
    let without = text.replace(BLOODMARK, "");
    let marked = parse(&text);
    assert!(marked.has_bench_mark());
    // Whether the tooltip shows the Bloodmark as the copy does, or OCR reads
    // nothing of it, and whatever is known of the step.
    for shown in [&text, &without] {
        for alt in [false, true] {
            let read = read_of(&[&tooltip(shown, alt)]);
            for step in [StepChange::default(), at_most(1, 1), MARKS_OR_FORGES] {
                assert_eq!(
                    classify_step(&read, &marked, step),
                    ReadKind::Unreadable(Unreadable::NotEstablished),
                    "alt {alt}, {step:?}"
                );
            }
        }
    }
    // Positive control: the same amulet without it reads.
    assert_eq!(
        classify(&read_of(&[&tooltip(&without, false)]), &parse(&without)),
        ReadKind::Unchanged
    );
}

/// The start ring, a mark of `line` in its suffix's place, unreadable on
/// hover however its tooltip draws the mark; and the same ring without it,
/// which reads.
fn assert_a_mark_is_unreadable(line: &str) -> Item {
    let mark = format!("{{ Suffix Modifier \"\" (Tier: 1) }}\n{line}");
    let text = start_with_suffix(&mark);
    let without = start_with_suffix("");
    let marked = parse(&text);
    assert!(marked.has_bench_mark(), "{line}");
    for shown in [&text, &without] {
        for alt in [false, true] {
            let read = read_of(&[&tooltip(shown, alt)]);
            for step in [StepChange::default(), at_most(1, 1), MARKS_OR_FORGES] {
                assert_eq!(
                    classify_step(&read, &marked, step),
                    ReadKind::Unreadable(Unreadable::NotEstablished),
                    "{line}: alt {alt}, {step:?}"
                );
            }
        }
    }
    assert_eq!(
        classify(&read_of(&[&tooltip(&without, false)]), &parse(&without)),
        ReadKind::Unchanged
    );
    marked
}

/// Every grade, the owner's own copy of a plain and an Upgrading one among
/// them; the words the player reads name a Forgemark.
#[test]
fn an_item_with_a_forgemark_is_unreadable_on_hover() {
    for grade in ["", "Greater ", "Perfect ", "Upgrading "] {
        let marked = assert_a_mark_is_unreadable(&format!("{grade}Forgemark — Unscalable Value"));
        assert!(marked.modifiers.iter().any(|m| m.forgemark.is_some()), "{grade}");
    }
    let path = format!(
        "{}/../ch-item/fixtures/real/two-hand-swords-magic-forgemarks-advanced.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    let sword = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
    assert_eq!(
        classify(&read_of(&[&tooltip(&sword, false)]), &parse(&sword)),
        ReadKind::Unreadable(Unreadable::NotEstablished)
    );
    assert!(Unreadable::NotEstablished.as_str().contains("a Forgemark"));
}

/// A mark in a wording the item reader does not know is a mark all the same.
#[test]
fn an_item_with_an_unknown_mark_is_unreadable_on_hover() {
    let marked = assert_a_mark_is_unreadable("Grand Forgemark — Unscalable Value");
    assert_eq!(marked.unknown_marks().count(), 1);
    assert!(Unreadable::NotEstablished.as_str().contains("a mark in an unknown wording"));
}

#[test]
fn a_read_after_a_mark_or_forge_step_is_never_a_change() {
    let start = ring("01-start");
    // What the tooltip draws for a mark is not established: OCR may read
    // the marked suffix as gone, or a line of the mark's own.
    let gone = read_of(&[&tooltip(&start_with_suffix(""), false)]);
    let mut drawn = tooltip(&start_with_suffix(""), false);
    drawn.lines.push("Bloodmarked by Rithva".to_string());
    let drawn = read_of(&[&drawn]);
    let other = read_of(&[&tooltip(&ring_text("02-chaos-fire"), false)]);
    // Without the step's word the first is a change, the second a line
    // nothing accounts for.
    assert!(matches!(classify(&gone, &start), ReadKind::Changed(_)));
    assert_eq!(
        classify(&drawn, &start),
        ReadKind::Unreadable(Unreadable::UnaccountedLine)
    );
    for read in [&gone, &drawn, &other] {
        for step in [
            MARKS_OR_FORGES,
            StepChange {
                marks_or_forges: true,
                ..at_most(1, 1)
            },
        ] {
            assert_eq!(
                classify_step(read, &start, step),
                ReadKind::Unreadable(Unreadable::NotEstablished),
                "{step:?}"
            );
        }
    }
    // The item before the step still reads unchanged, and what is no read of
    // the item is what it was.
    let same = read_of(&[&tooltip(&ring_text("01-start"), false)]);
    assert_eq!(
        classify_step(&same, &start, MARKS_OR_FORGES),
        ReadKind::Unchanged
    );
    let ruby = tooltip(&ring_text("01-start"), false).replace("Amethyst Ring", "Ruby Ring");
    for (read, kind) in [
        (TooltipRead::NoTooltip, ReadKind::NoTooltip),
        (TooltipRead::Covered, ReadKind::Covered),
        (read_of(&[&ruby]), ReadKind::AnotherItem),
    ] {
        assert_eq!(classify_step(&read, &start, MARKS_OR_FORGES), kind);
    }
    // The forge, on the owner's amulet.
    let forged = read_of(&[&tooltip(&real_amulet_text("bloodforged"), false)]);
    assert_eq!(
        classify_step(
            &forged,
            &parse(&real_amulet_text("bloodmark")),
            MARKS_OR_FORGES
        ),
        ReadKind::Unreadable(Unreadable::NotEstablished)
    );
}

/// The game may spell a line with other letter case than the data
/// (`Cooldown Uses`, `Cooldown uses`): the copy, the tooltip and the data
/// may each differ, and the item is still itself.
#[test]
fn a_trap_line_reads_in_either_letter_case() {
    const ID: &str = "desecrated-prefix-skills-which-throw-traps-have-cooldown-uses";
    let trap = |uses: &str| {
        format!(
            "Item Class: Traps\nRarity: Rare\nGale Snare\nConduit Trap\n--------\n\
             Item Level: 82\n--------\n\
             {{ Desecrated Prefix Modifier \"Kurgal's\" (Tier: 1) }}\n\
             Skills which Throw Traps have +1 Cooldown {uses}\n\
             {{ Suffix Modifier \"of the Lamprey\" (Tier: 2) — Life, Physical, Attack }}\n\
             Leeches 8.4(8-8.9)% of Physical Damage as Life\n"
        )
    };
    for copied in ["Uses", "uses"] {
        let held = parse(&trap(copied));
        assert!(has(&key(&held), ID, 1), "{copied}");
        for shown in ["Uses", "uses"] {
            for alt in [false, true] {
                let tip = tooltip(&trap(shown), alt);
                assert_eq!(
                    classify(&read_of(&[&tip]), &held),
                    ReadKind::Unchanged,
                    "{copied} {shown} {alt}"
                );
            }
        }
    }
}

/// The owner's gloves (2026-12-26), as copied after the essence step.
const VAAL_MITTS: &str = "Item Class: Gloves
Rarity: Rare
Storm Vise
Vaal Mitts
--------
Quality: +20% (augmented)
Armour: 440 (augmented)
--------
Requires: Level 75, 94 Str
--------
Sockets: S 
--------
Item Level: 81
--------
{ Prefix Modifier \"Encased\" (Tier: 1) — Armour }
+188(160-190) to Armour
{ Crafted Prefix Modifier \"Rotund\" (Tier: 3) — Life }
+107(100-119) to maximum Life
{ Suffix Modifier \"of Dueling\" (Tier: 1) — Attack }
+2 to Level of all Melee Skills
";

/// `text` without its quality line and its sockets section.
fn without_quality_and_sockets(text: &str) -> String {
    let out = text
        .replace("Quality: +20% (augmented)\n", "")
        .replace("Sockets: S \n--------\n", "");
    assert!(!out.contains("Quality") && !out.contains("Sockets"));
    out
}

#[test]
fn quality_and_a_socket_added_during_the_craft_are_accounted_for() {
    let grabbed = without_quality_and_sockets(VAAL_MITTS);
    let life = "{ Crafted Prefix Modifier \"Rotund\" (Tier: 3) — Life }\n+107(100-119) to maximum Life\n";
    assert!(grabbed.contains(life));
    for alt in [false, true] {
        let tip = tooltip(VAAL_MITTS, alt);
        assert!(tip.lines.iter().any(|l| l.starts_with("Quality")));
        // Positive control: grabbed with the quality and the socket on it.
        assert_eq!(
            classify(&read_of(&[&tip]), &parse(VAAL_MITTS)),
            ReadKind::Unchanged
        );
        // Grabbed before they were added: the same modifiers, and the
        // essence's one still read as the change.
        assert_eq!(
            classify(&read_of(&[&tip]), &parse(&grabbed)),
            ReadKind::Unchanged
        );
        let read = changed(classify(
            &read_of(&[&tip]),
            &parse(&grabbed.replace(life, "")),
        ));
        assert_eq!(key(&read), key(&parse(VAAL_MITTS)));
    }
}

// ---------------------------------------------------------------------------
// An unrevealed modifier: the reveal and the bone before it.

/// The note under an unrevealed modifier, in the tooltip's capitals; the
/// modifier's own line is glyphs OCR returns nothing for.
const NOTE: &str = "TAKE THIS ITEM TO THE WELL OF SOULS TO REVEAL THE DESECRATED MODIFIER";

const REVEALS: StepChange = StepChange {
    most: None,
    marks_or_forges: false,
    unrevealed: UnrevealedChange::Reveals,
    essence: false,
};

/// A step that leaves an unrevealed modifier, with the omen's side.
fn leaves(omen: Option<Kind>) -> StepChange {
    StepChange {
        unrevealed: UnrevealedChange::Leaves(omen),
        ..StepChange::default()
    }
}

/// `text` with an unrevealed modifier on `side` as the game copies one.
fn unrevealed(text: &str, side: Kind) -> String {
    let words = match side {
        Kind::Prefix => "{ Prefix Modifier \"Veiled\" }\nDesecrated Prefix\n",
        Kind::Suffix => "{ Suffix Modifier \"of the Veil\" }\nDesecrated Suffix\n",
    };
    format!("{}\n{words}", text.trim_end())
}

/// `item` with its unrevealed modifier on no side its text gives.
fn side_not_given(item: &Item) -> Item {
    let mut item = item.clone();
    let waiting = item.modifiers.iter_mut().find(|m| m.unrevealed);
    waiting.expect("an unrevealed modifier").kind = ModKind::Unknown;
    item
}

/// The plain tooltip of `text` with an unrevealed modifier more: the note.
fn noted(text: &str) -> Tip {
    let mut tip = tooltip(text, false);
    tip.lines.push(NOTE.to_string());
    tip
}

fn classed(tip: &Tip, item: &Item, step: StepChange) -> ReadKind {
    classify_step(&read_of(&[tip]), item, step)
}

const COLD: &str = "{ Suffix Modifier \"of the Polar Bear\" (Tier: 3) — Elemental, Cold, Resistance }\n+32(31-35)% to Cold Resistance\n";

/// The read item is the grab as far as the join and the engine read it.
fn assert_as_grabbed(read: Item, grab: &str) {
    let grabbed = parse(grab);
    assert_eq!(ch_data::join(&read), ch_data::join(&grabbed));
    assert_eq!(key(&read), key(&grabbed));
    assert_eq!(as_read(read), as_read(grabbed));
}

#[test]
fn an_unrevealed_modifiers_side_is_part_of_the_key() {
    let text = ring_text("03-whittle-cold");
    let [prefix, suffix] = [Kind::Prefix, Kind::Suffix].map(|s| parse(&unrevealed(&text, s)));
    let plain = parse(&text);
    assert_eq!(key(&prefix).unrevealed, Some(Kind::Prefix));
    assert_eq!(key(&prefix).mods, key(&plain).mods);
    assert_ne!(key(&prefix), key(&plain));
    assert_ne!(key(&suffix), key(&plain));
    assert_ne!(key(&prefix), key(&suffix));
    // The same whichever way the text names it.
    assert_eq!(key(&suffix), key(&ring("04-desecrated")));

    // None for one whose side the text does not give, for two, and on a base
    // the data does not hold.
    assert_eq!(item_key(&side_not_given(&prefix)), None);
    let two = parse(&unrevealed(&unrevealed(&text, Kind::Prefix), Kind::Suffix));
    assert_eq!(item_key(&two), None);
    let mut no_base = suffix.clone();
    no_base.base_type = Some("Nowhere Ring".to_string());
    assert_eq!(item_key(&no_base), None);
}

#[test]
fn an_unrevealed_modifier_at_any_other_step_is_refused_baseline() {
    let text = ring_text("03-whittle-cold");
    let before = parse(&text);
    let refused = ReadKind::Unreadable(Unreadable::NotEstablished);
    for side in [Kind::Prefix, Kind::Suffix] {
        let waiting = parse(&unrevealed(&text, side));
        // Positive controls: the reveal and the bone read the same tooltip.
        assert_eq!(
            classed(&noted(&text), &waiting, REVEALS),
            ReadKind::Unchanged
        );
        changed(classed(&noted(&text), &before, leaves(Some(side))));

        for step in [
            StepChange::default(),
            at_most(1, 0),
            at_most(1, 1),
            MARKS_OR_FORGES,
            // It has one already, and a bone leaves none beside it.
            leaves(None),
            leaves(Some(side)),
        ] {
            for tip in [
                noted(&text),
                tooltip(&text, false),
                tooltip(&ring_text("05-revealed-lightning"), false),
            ] {
                assert_eq!(classed(&tip, &waiting, step), refused, "{step:?}");
            }
        }
    }
    // The note on an item without one, at a step that leaves none.
    for step in [
        StepChange::default(),
        at_most(1, 0),
        MARKS_OR_FORGES,
        REVEALS,
    ] {
        assert_eq!(classed(&noted(&text), &before, step), refused, "{step:?}");
    }
    // At the bone's step the item before it still reads unchanged.
    assert_eq!(
        classed(&tooltip(&text, false), &before, leaves(None)),
        ReadKind::Unchanged
    );
}

#[test]
fn a_hover_after_the_reveal_is_the_change() {
    // An ordinary modifier and an exclusive one.
    let waiting = ring("04-desecrated");
    for after in ["05-revealed-lightning", "07-revealed-wrong"] {
        let read = changed(classed(
            &tooltip(&ring_text(after), false),
            &waiting,
            REVEALS,
        ));
        assert_eq!(key(&read), key(&ring(after)), "{after}");
        assert!(!read.has_unrevealed());
    }

    // Lines that read more than one way are settled by what a reveal can do.
    // The rarity line is a prefix's and a suffix's alike: the one side that
    // waits decides.
    let text = ring_text("03-whittle-cold");
    let mut rarity = tooltip(&text, false);
    rarity
        .lines
        .push("13% increased Rarity of Items found".to_string());
    for (side, id) in [
        (Kind::Prefix, "prefix-increased-rarity-of-items-found"),
        (Kind::Suffix, "suffix-increased-rarity-of-items-found"),
    ] {
        let read = changed(classed(&rarity, &parse(&unrevealed(&text, side)), REVEALS));
        assert!(has(&key(&read), id, 2), "{side:?}");
    }
    assert_eq!(
        classed(&rarity, &parse(&text), StepChange::default()),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    // A hybrid's two lines are not two plain prefixes: one was revealed.
    let hybrid = evasion_life_armour_text();
    let waiting = parse(&unrevealed(&hybrid.replace(STAGS, ""), Kind::Prefix));
    let read = changed(classed(&tooltip(&hybrid, false), &waiting, REVEALS));
    assert_eq!(key(&read), key(&parse(&hybrid)));
}

#[test]
fn the_item_read_after_a_reveal_equals_the_grab() {
    let waiting = ring("04-desecrated");
    for after in ["05-revealed-lightning", "07-revealed-wrong"] {
        let text = ring_text(after);
        let read = changed(classed(&tooltip(&text, false), &waiting, REVEALS));
        let revealed = read.modifiers.last().unwrap();
        assert!(revealed.desecrated && !revealed.unrevealed, "{after}");
        // The held modifiers are the grab's own, their ranges included.
        let others = waiting.modifiers.len() - 1;
        assert_eq!(read.modifiers[..others], waiting.modifiers[..others]);
        assert_as_grabbed(read, &text);
    }
}

#[test]
fn a_reveal_step_with_the_note_still_shown_is_unchanged() {
    let text = ring_text("03-whittle-cold");
    for side in [Kind::Prefix, Kind::Suffix] {
        let waiting = parse(&unrevealed(&text, side));
        assert_eq!(
            classed(&noted(&text), &waiting, REVEALS),
            ReadKind::Unchanged
        );
        // The note beside a modifier too few, another value or one more is
        // no read of the item.
        for (tip, why) in [
            (noted(&text.replace(COLD, "")), Unreadable::MissingLine),
            (
                noted(&text).replace("+32% to Cold Resistance", "+33% to Cold Resistance"),
                Unreadable::UnaccountedLine,
            ),
            (
                noted(&ring_text("05-revealed-lightning")),
                Unreadable::UnaccountedLine,
            ),
        ] {
            let read = classed(&tip, &waiting, REVEALS);
            assert_eq!(read, ReadKind::Unreadable(why), "{side:?}");
        }
    }
}

#[test]
fn a_reveal_read_that_changes_a_held_modifier_is_refused() {
    let after = ring_text("05-revealed-lightning");
    let waiting = ring("04-desecrated");
    let tip = || tooltip(&after, false);
    changed(classed(&tip(), &waiting, REVEALS));
    let without = |line: &str| {
        let mut tip = tip();
        tip.lines.retain(|l| l != line);
        tip
    };
    let two_new = {
        let mut tip = tip();
        tip.lines.push("+95 to maximum Mana".to_string());
        tip
    };
    for (what, tip, why) in [
        (
            "a held one gone",
            without("+32% to Cold Resistance"),
            Unreadable::MissingLine,
        ),
        (
            "another value of the same tier",
            tip().replace("+32% to Cold Resistance", "+34% to Cold Resistance"),
            Unreadable::MissingLine,
        ),
        (
            "another tier",
            tip().replace("+32% to Cold Resistance", "+38% to Cold Resistance"),
            Unreadable::MissingLine,
        ),
        ("two new ones", two_new, Unreadable::UnaccountedLine),
    ] {
        let read = classed(&tip, &waiting, REVEALS);
        assert_eq!(read, ReadKind::Unreadable(why), "{what}");
    }

    // Another rarity, whatever its modifiers.
    let mut magic = tip().boxed();
    magic.rarity = Some(Rarity::Magic);
    magic.name_lines.remove(0);
    assert_eq!(
        classify_step(&TooltipRead::Boxes(vec![magic]), &waiting, REVEALS),
        ReadKind::Unreadable(Unreadable::Rarity)
    );

    // A revealed hybrid summed into a held line, if the tooltip does so,
    // gives that line another value (92 + 28).
    let reavers = "{ Prefix Modifier \"Reaver's\" (Tier: 6) — Damage, Physical, Attack }\n28(25-34)% increased Physical Damage\n+55(47-72) to Accuracy Rating\n";
    let text = hybrid_crossbow_text();
    let waiting = parse(&unrevealed(&text.replace(reavers, ""), Kind::Prefix));
    changed(classed(&tooltip(&text, false), &waiting, REVEALS));
    let summed = summed_tooltip(
        &text,
        "92% increased Physical Damage",
        "28% increased Physical Damage",
        "120% increased Physical Damage",
    );
    assert_eq!(
        classed(&summed, &waiting, REVEALS),
        ReadKind::Unreadable(Unreadable::MissingLine)
    );
}

#[test]
fn a_reveal_keeps_the_refusals_of_shared_lines_and_open_tiers() {
    // Two held modifiers with one line (the crossbow's plain and hybrid
    // Physical Damage): only the item unchanged is read.
    let calamity = "\n{ Suffix Modifier \"of Calamity\" (Tier: 3) — Attack, Critical }\n40(37-46)% increased Critical Hit Chance";
    let after = hybrid_crossbow_text();
    assert!(after.contains(calamity));
    let before = after.replace(calamity, "");
    let waiting = parse(&unrevealed(&before, Kind::Suffix));
    assert_eq!(
        classed(&noted(&before), &waiting, REVEALS),
        ReadKind::Unchanged
    );
    assert_eq!(
        classed(&tooltip(&after, false), &waiting, REVEALS),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
    // A held Armour prefix whose value a hybrid with the revealed Life line
    // could have reads: it is still there, so the line is its own.
    let after = revealed_armour_text().replace(
        "{ Prefix Modifier \"Impenetrable\" (Tier: 1) — Armour }\n105(101-110)% increased Armour",
        "{ Prefix Modifier \"Layered\" (Tier: 7) — Armour }\n40(27-42)% increased Armour",
    );
    let waiting = parse(&unrevealed(&after.replace(ATHLETES, ""), Kind::Prefix));
    let read = changed(classed(&tooltip(&after, false), &waiting, REVEALS));
    assert_eq!(key(&read), key(&parse(&after)));

    // Values of two tiers.
    let text = ring_text("03-whittle-cold");
    let waiting = parse(&unrevealed(&text, Kind::Prefix));
    let physical = |values: &str| {
        let mut tip = tooltip(&text, false);
        tip.lines
            .push(format!("Adds {values} Physical Damage to Attacks"));
        classed(&tip, &waiting, REVEALS)
    };
    assert_eq!(
        physical("11 to 20"),
        ReadKind::Unreadable(Unreadable::AmbiguousTier)
    );
    changed(physical("16 to 30"));
    // Words an ordinary and an exclusive modifier share, at a value of both.
    let jewel = "Item Class: Jewels\nRarity: Rare\nGrim Shard\nRuby\n--------\n\
        Item Level: 80\n--------\n{ Prefix Modifier \"Veiled\" }\nDesecrated Prefix\n";
    let minions = |life: u32| {
        let tip = Tip {
            rarity: Rarity::Rare,
            name_lines: vec!["Grim Shard".into(), "Ruby".into()],
            lines: vec![format!("Minions have {life}% increased maximum Life")],
        };
        classed(&tip, &parse(jewel), REVEALS)
    };
    assert_eq!(minions(8), ReadKind::Unreadable(Unreadable::Ambiguous));
    for (life, id) in [
        (10, "prefix-minions-have-increased-maximum-life"),
        (5, "desecrated-prefix-minions-have-increased-maximum-life"),
    ] {
        assert!(has(&key(&changed(minions(life))), id, 1), "{life}");
    }
}

#[test]
fn a_revealed_modifier_on_the_other_side_is_refused() {
    let text = ring_text("03-whittle-cold");
    for (line, side) in [
        ("+95 to maximum Mana", Kind::Prefix),
        ("+33% to Lightning Resistance", Kind::Suffix),
    ] {
        let mut tip = tooltip(&text, false);
        tip.lines.push(line.to_string());
        changed(classed(&tip, &parse(&unrevealed(&text, side)), REVEALS));
        let other = parse(&unrevealed(&text, side.other()));
        assert_eq!(
            classed(&tip, &other, REVEALS),
            ReadKind::Unreadable(Unreadable::UnaccountedLine),
            "{line}"
        );
    }
}

#[test]
fn a_reveal_read_with_nothing_new_is_refused() {
    // Neither the note nor a new line: OCR lost the one or the other.
    let text = ring_text("03-whittle-cold");
    for side in [Kind::Prefix, Kind::Suffix] {
        let waiting = parse(&unrevealed(&text, side));
        assert_eq!(
            classed(&noted(&text), &waiting, REVEALS),
            ReadKind::Unchanged
        );
        assert_eq!(
            classed(&tooltip(&text, false), &waiting, REVEALS),
            ReadKind::Unreadable(Unreadable::NotEstablished)
        );
    }
}

#[test]
fn fractured_and_marked_items_stay_refused_at_a_reveal() {
    let before = ring_text("03-whittle-cold");
    let refused = ReadKind::Unreadable(Unreadable::NotEstablished);
    let fire = "{ Suffix Modifier \"of the Volcano\"";
    assert!(before.contains(fire));
    let fractured = |text: &str| text.replace(fire, &fire.replace("Suffix", "Fractured Suffix"));
    let marked = |text: &str| {
        text.replace(
            COLD.trim_end(),
            "{ Suffix Modifier \"\" (Tier: 1) }\nForgemark — Unscalable Value",
        )
    };
    let same = |text: &str| text.to_string();
    let after = ring_text("05-revealed-lightning");
    type Make<'a> = &'a dyn Fn(&str) -> String;
    let makes: [Make; 3] = [&same, &fractured, &marked];
    for (what, make) in ["control", "fractured", "marked"].into_iter().zip(makes) {
        let is_refused = what != "control";
        let item = parse(&make(&before));
        let waiting = parse(&unrevealed(&make(&before), Kind::Suffix));
        assert_eq!(item.has_fractured() || item.has_bench_mark(), is_refused);
        for (tip, item, step) in [
            (tooltip(&make(&after), false), &waiting, REVEALS),
            (noted(&make(&before)), &waiting, REVEALS),
            (noted(&make(&before)), &item, leaves(Some(Kind::Suffix))),
        ] {
            let read = classed(&tip, item, step);
            assert_eq!(read == refused, is_refused, "{what} {step:?}: {read:?}");
            assert_eq!(
                matches!(read, ReadKind::Unreadable(_)),
                is_refused,
                "{what}"
            );
        }
    }
    // Two unrevealed modifiers, or one on a side the text does not give.
    let waiting = unrevealed(&before, Kind::Suffix);
    let two = parse(&unrevealed(&waiting, Kind::Prefix));
    for item in [two, side_not_given(&parse(&waiting))] {
        for tip in [tooltip(&after, false), noted(&before)] {
            assert_eq!(classed(&tip, &item, REVEALS), refused);
        }
    }
}

const MANA: &str =
    "{ Prefix Modifier \"Gentian\" (Tier: 5) — Mana }\n+95(90-104) to maximum Mana\n";
const LIGHTNING: &str = "{ Suffix Modifier \"of the Maelstrom\" (Tier: 3) — Elemental, Lightning, Resistance }\n+33(31-35)% to Lightning Resistance\n";

#[test]
fn the_item_read_after_a_bone_equals_the_grab() {
    let both_free = ring_text("03-whittle-cold");
    let full_suffixes = format!("{}\n{MANA}{LIGHTNING}", both_free.trim_end());
    // A jewel holds two of a side.
    let jewel = "Item Class: Jewels\nRarity: Rare\nGrim Shard\nDiamond\n--------\n\
        Item Level: 80\n--------\n\
        { Prefix Modifier \"Combat\" (Tier: 1) — Damage, Attack }\n10(8-12)% increased Attack Damage\n\
        { Prefix Modifier \"Chilling\" (Tier: 1) — Cold }\n9(8-12)% increased Cold Damage\n\
        { Suffix Modifier \"of Frenzy\" (Tier: 1) — Life }\n10(8-12)% increased amount of Life Leeched\n";
    for (what, text, omen, side) in [
        ("omen", both_free.as_str(), Some(Kind::Prefix), Kind::Prefix),
        ("omen", &both_free, Some(Kind::Suffix), Kind::Suffix),
        ("one side free", &full_suffixes, None, Kind::Prefix),
        (
            "one side free, omen",
            &full_suffixes,
            Some(Kind::Prefix),
            Kind::Prefix,
        ),
        ("jewel", jewel, None, Kind::Suffix),
    ] {
        let grab = unrevealed(text, side);
        let read = changed(classed(&noted(text), &parse(text), leaves(omen)));
        let added = read.modifiers.last().unwrap();
        assert!(added.unrevealed && added.desecrated, "{what}");
        // The reveal's pool takes it, and the reveal is read on it.
        assert!(RevealPool::of(&read).is_some(), "{what}");
        assert_eq!(
            classed(&noted(text), &read, REVEALS),
            ReadKind::Unchanged,
            "{what}"
        );
        assert_as_grabbed(read, &grab);
    }
}

#[test]
fn a_bone_on_a_side_that_cannot_be_told_is_refused() {
    let both_free = ring_text("03-whittle-cold");
    let refused = ReadKind::Unreadable(Unreadable::NotEstablished);
    let tip = noted(&both_free);
    let item = parse(&both_free);
    changed(classed(&tip, &item, leaves(Some(Kind::Suffix))));
    assert_eq!(classed(&tip, &item, leaves(None)), refused);

    // The omen names a side without room, on which the bone would have
    // replaced a modifier, but none is gone.
    let full_suffixes = format!("{}\n{MANA}{LIGHTNING}", both_free.trim_end());
    let (tip, item) = (noted(&full_suffixes), parse(&full_suffixes));
    changed(classed(&tip, &item, leaves(Some(Kind::Prefix))));
    assert_eq!(classed(&tip, &item, leaves(Some(Kind::Suffix))), refused);

    // Nor on an item that has a desecrated modifier.
    let revealed = ring_text("05-revealed-lightning");
    assert_eq!(
        classed(
            &noted(&revealed),
            &parse(&revealed),
            leaves(Some(Kind::Prefix))
        ),
        refused
    );
}

#[test]
fn a_bone_that_took_a_modifier_is_refused() {
    let text = ring_text("03-whittle-cold");
    let item = parse(&text);
    let refused = |why| ReadKind::Unreadable(why);
    for omen in [None, Some(Kind::Prefix), Some(Kind::Suffix)] {
        // Replaced, or a line lost to OCR: the same tooltip.
        assert_eq!(
            classed(&noted(&text.replace(COLD, "")), &item, leaves(omen)),
            refused(Unreadable::NotEstablished)
        );
        // Another value, and a modifier more: no bone's work.
        let other = noted(&text).replace("+32% to Cold Resistance", "+34% to Cold Resistance");
        assert_eq!(
            classed(&other, &item, leaves(omen)),
            refused(Unreadable::UnaccountedLine)
        );
        let more = noted(&ring_text("05-revealed-lightning"));
        assert_eq!(
            classed(&more, &item, leaves(omen)),
            refused(Unreadable::UnaccountedLine)
        );
        // The note lost with it: not the item without that modifier, as at a
        // step that may remove one.
        let gone = tooltip(&text.replace(COLD, ""), false);
        changed(classed(&gone, &item, at_most(0, 1)));
        assert_eq!(
            classed(&gone, &item, leaves(omen)),
            refused(Unreadable::MissingLine)
        );
    }
    changed(classed(&noted(&text), &item, leaves(Some(Kind::Prefix))));
}

/// A helmet as Live 3's (2026-12-27; constructed, with a made-up name): its one
/// prefix is the hybrid of Armour and Evasion with Life, on a base that rolls
/// the hybrid with Mana too.
const HELMET: &str = "Item Class: Helmets\nRarity: Rare\nGrim Visor\nCryptic Helm\n--------\n\
    Armour: 267 (augmented)\nEvasion Rating: 243 (augmented)\n--------\n\
    Requires: Level 70, 50 (augmented) Str, 50 (augmented) Dex\n--------\n\
    Item Level: 82\n--------\n\
    { Prefix Modifier \"Predator's\" (Tier: 1) — Life, Armour, Evasion }\n\
    42(39-42)% increased Armour and Evasion\n+42(42-49) to maximum Life\n\
    { Suffix Modifier \"of the Ice\" (Tier: 2) — Elemental, Cold, Resistance }\n\
    +39(36-40)% to Cold Resistance\n\
    { Crafted Suffix Modifier \"of the Leopard\" (Tier: 3) — Attribute }\n\
    +25(25-27) to Dexterity\n";
const DEXTERITY: &str =
    "{ Crafted Suffix Modifier \"of the Leopard\" (Tier: 3) — Attribute }\n+25(25-27) to Dexterity\n";
const LOW_MANA: &str =
    "{ Desecrated Prefix Modifier \"Beryl\" (Tier: 10) — Mana }\n+10(10-14) to maximum Mana\n";

const HYBRID: &str = "prefix-increased-armour-and-evasion-2";
const HYBRID_WITH_MANA: &str = "prefix-increased-armour-and-evasion-3";
const PLAIN_MANA: &str = "prefix-to-maximum-mana";

#[test]
fn a_reveal_beside_a_held_hybrid_reads_when_nothing_was_removed() {
    let after = format!("{HELMET}{LOW_MANA}");
    let waiting = parse(&unrevealed(HELMET, Kind::Prefix));
    let read = changed(classed(&tooltip(&after, false), &waiting, REVEALS));
    assert!(has(&key(&read), HYBRID, 1) && has(&key(&read), PLAIN_MANA, 10));
    assert_as_grabbed(read, &after);

    // A held line with another value is one the hybrid with Mana may be summed
    // into, or that hybrid's own.
    for (from, to) in [
        ("42% increased", "41% increased"),
        ("42% increased", "48% increased"),
        ("+42 to maximum Life", "+43 to maximum Life"),
    ] {
        let mut tip = tooltip(&after, false);
        let line = tip.lines.iter_mut().find(|l| l.contains(from)).unwrap();
        *line = line.replace(from, to);
        assert!(
            matches!(classed(&tip, &waiting, REVEALS), ReadKind::Unreadable(_)),
            "{to}"
        );
    }
}

#[test]
fn an_exalt_beside_a_held_hybrid_reads_when_nothing_can_be_removed() {
    let refused = ReadKind::Unreadable(Unreadable::Ambiguous);
    let before = parse(HELMET);
    let after = format!("{HELMET}{LOW_MANA}");
    let tip = tooltip(&after, false);
    for adds in [1, 2] {
        let read = changed(classed(&tip, &before, at_most(adds, 0)));
        assert_eq!(key(&read), key(&parse(&after)));
    }
    // A step that can remove one may have taken the held hybrid and landed the
    // one with Mana on its Armour and Evasion line, and so may one nothing is
    // known of.
    for step in [at_most(1, 1), at_most(0, 1), StepChange::default()] {
        assert_eq!(classed(&tip, &before, step), refused, "{step:?}");
    }
    // The held one with another value was not left alone, whatever the step.
    let other_value = parse(&HELMET.replace("+42(42-49)", "+44(42-49)"));
    assert_eq!(classed(&tip, &other_value, at_most(1, 0)), refused);
    // Nor was the item, when another held modifier is gone or has another
    // value: the bound says that cannot be, so the read is not trusted.
    let dexterity = after.replace(DEXTERITY, "");
    let cold = after.replace("+39(36-40)%", "+37(36-40)%");
    for other in [dexterity, cold] {
        assert_eq!(
            classed(&tooltip(&other, false), &before, at_most(1, 0)),
            refused
        );
    }
    // Neither carrier was there before: two new plain ones, or the hybrid
    // beside one of them.
    let plain = "{ Prefix Modifier \"Layered\" (Tier: 6) — Armour, Evasion }\n\
        36(27-42)% increased Armour and Evasion\n";
    let bare = HELMET.replace(
        "{ Prefix Modifier \"Predator's\" (Tier: 1) — Life, Armour, Evasion }\n\
         42(39-42)% increased Armour and Evasion\n+42(42-49) to maximum Life\n",
        "",
    );
    let both = format!("{bare}{plain}{FIRE_SUFFIX}{LOW_MANA}");
    assert_eq!(
        classed(&tooltip(&both, false), &parse(&bare), at_most(3, 0)),
        refused
    );
    let held = parse(&format!("{bare}{plain}"));
    changed(classed(&tooltip(&both, false), &held, at_most(2, 0)));
}

/// A suffix to stand between two prefixes' lines.
const FIRE_SUFFIX: &str =
    "{ Suffix Modifier \"of the Kiln\" (Tier: 5) — Elemental, Fire, Resistance }\n+25(21-25)% to Fire Resistance\n";

/// The plain tooltip `tip` as the reader reports it in a copy `height` high, its
/// lines standing as the owner's shots have them (pixels at 1440: at most 24
/// apart, 66 over the unrevealed note), then `scene`: each line's text and its
/// gap to the one above. Lines OCR lost leave their gap to the one after them.
fn over_a_scene(tip: &Tip, height: i32, scene: &[(i32, &str)]) -> TooltipBox {
    let own = tip.lines.iter().map(|l| {
        let gap = if l == NOTE { 66 } else { 24 };
        (gap, l.as_str())
    });
    laid_out(tip, height, own.chain(scene.iter().copied()))
}

/// `tip`'s name lines above `lines`, each with its gap to the one above.
fn laid_out<'t>(tip: &Tip, height: i32, lines: impl Iterator<Item = (i32, &'t str)>) -> TooltipBox {
    let mut at = 100.0;
    let scale = f64::from(height) / 1440.0;
    let px = |v: f64| (v * scale).round() as i32;
    let lines = lines
        .map(|(gap, text)| {
            let top = at + f64::from(gap);
            at = top + 19.0;
            PixelLine::new(text, PixelRect::new(300, px(top), 700, px(at)))
        })
        .collect();
    TooltipBox {
        lines,
        copy_height: height,
        ..tip.boxed()
    }
}

fn one(tip: TooltipBox) -> TooltipRead {
    TooltipRead::Boxes(vec![tip])
}

/// The inventory's gold count and a word OCR makes of the helmet's icon, both
/// made up, as far below the last line as in Live 3's shots.
const GOLD: (i32, &str) = (320, "1,234,567");
const ICON: (i32, &str) = (52, "wug");

const UNACCOUNTED: ReadKind = ReadKind::Unreadable(Unreadable::UnaccountedLine);

#[test]
fn scene_text_far_below_a_tooltip_is_not_its_line() {
    let veiled = unrevealed(HELMET, Kind::Prefix);
    let (item, waiting) = (parse(HELMET), parse(&veiled));
    let revealed = format!("{HELMET}{LOW_MANA}");
    let less = HELMET.replace(DEXTERITY, "");
    let bone = leaves(Some(Kind::Prefix));
    // Each step of Live 3, and one that takes a modifier.
    type Case<'c> = (&'c str, Tip, &'c Item, StepChange, Option<&'c String>);
    let cases: [Case; 6] = [
        (
            "none",
            tooltip(HELMET, false),
            &item,
            StepChange::default(),
            None,
        ),
        ("before the bone", tooltip(HELMET, false), &item, bone, None),
        ("after the bone", noted(HELMET), &item, bone, Some(&veiled)),
        ("before the reveal", noted(HELMET), &waiting, REVEALS, None),
        (
            "after the reveal",
            tooltip(&revealed, false),
            &waiting,
            REVEALS,
            Some(&revealed),
        ),
        (
            "a removal",
            tooltip(&less, false),
            &item,
            at_most(0, 1),
            Some(&less),
        ),
    ];
    for (what, tip, item, step, to) in cases {
        let gold = &[GOLD][..];
        let mixed = &[GOLD, (24, "zorb"), (300, "88")][..];
        // Every size at one step, the other steps at one size.
        type Scenes<'s> = &'s [&'s [(i32, &'s str)]];
        let sizes: &[(i32, Scenes)] = match what {
            "after the bone" => &[
                (1440, &[&[], gold, mixed]),
                (1417, &[gold]),
                (1080, &[gold]),
                (720, &[gold]),
            ],
            _ => &[(1440, &[&[], gold, mixed])],
        };
        for &(height, scenes) in sizes {
            let read = |scene: &[(i32, &str)]| {
                classify_step(&one(over_a_scene(&tip, height, scene)), item, step)
            };
            let right = |kind: &ReadKind| match (kind, to) {
                (ReadKind::Changed(read), Some(text)) => key(read) == key(&parse(text)),
                (ReadKind::Unchanged, None) => true,
                _ => false,
            };
            for &scene in scenes {
                let kind = read(scene);
                assert!(right(&kind), "{what}, {height}, {scene:?}: {kind:?}");
            }
            // The same text as near as a line of the tooltip is one of its
            // lines, which nobody knows.
            assert_eq!(read(&[(24, GOLD.1)]), UNACCOUNTED, "{what}, {height}");
        }
    }
    // The widest gap a tooltip may have inside it ends at 120.
    let read = |gap: i32| {
        let less = tooltip(&less, false);
        let tip = over_a_scene(&less, 1440, &[(gap, GOLD.1)]);
        classify_step(&one(tip), &item, at_most(0, 1))
    };
    assert_eq!(read(120), UNACCOUNTED);
    changed(read(121));
    // With no line of its own read, the scene's text is not left out: there
    // is no tooltip read to say anything.
    let empty = Tip {
        lines: Vec::new(),
        ..tooltip(HELMET, false)
    };
    let read = classify(&one(over_a_scene(&empty, 1440, &[GOLD])), &item);
    assert_eq!(read, UNACCOUNTED);
}

#[test]
fn scene_text_just_below_is_dropped_only_beside_every_held_modifier() {
    let item = parse(HELMET);
    let read = |text: &str, scene: &[(i32, &str)], step: StepChange| {
        let tip = over_a_scene(&tooltip(text, false), 1440, scene);
        classify_step(&one(tip), &item, step)
    };
    let any = StepChange::default();
    assert_eq!(read(HELMET, &[ICON], any), ReadKind::Unchanged);
    assert_eq!(read(HELMET, &[ICON, GOLD], any), ReadKind::Unchanged);
    assert_eq!(read(HELMET, &[(41, ICON.1)], any), ReadKind::Unchanged);
    assert_eq!(read(HELMET, &[(40, ICON.1)], any), UNACCOUNTED);
    // A modifier more beside the held ones: an exalt's change.
    let more = format!("{HELMET}{FIRE_SUFFIX}");
    let grown = changed(read(&more, &[ICON], at_most(1, 0)));
    assert_eq!(key(&grown), key(&parse(&more)));

    // One held modifier gone: the text may be what is left of its line, so
    // the read stays refused, although the same step reads it without the
    // text, and far text would be left out.
    let less = HELMET.replace(DEXTERITY, "");
    for step in [any, at_most(0, 1), at_most(1, 1)] {
        assert_eq!(read(&less, &[ICON], step), UNACCOUNTED, "{step:?}");
        changed(read(&less, &[], step));
        changed(read(&less, &[GOLD], step));
    }
    // Nor beside a held one with another value of its tier, which alone is
    // the item to the guide.
    let other = HELMET.replace("+39(36-40)%", "+37(36-40)%");
    assert_eq!(read(&other, &[ICON], any), UNACCOUNTED);
    assert_eq!(read(&other, &[], any), ReadKind::Unchanged);

    // At the bone and the reveal.
    let bone = leaves(Some(Kind::Prefix));
    let waiting = parse(&unrevealed(HELMET, Kind::Prefix));
    let noted_tip = one(over_a_scene(&noted(HELMET), 1440, &[ICON, GOLD]));
    let after_bone = changed(classify_step(&noted_tip, &item, bone));
    assert_eq!(key(&after_bone), key(&waiting));
    let still = classify_step(&noted_tip, &waiting, REVEALS);
    assert_eq!(still, ReadKind::Unchanged);
    let revealed = format!("{HELMET}{LOW_MANA}");
    let tip = one(over_a_scene(&tooltip(&revealed, false), 1440, &[ICON]));
    let after_reveal = changed(classify_step(&tip, &waiting, REVEALS));
    assert_eq!(key(&after_reveal), key(&parse(&revealed)));
    let gone = one(over_a_scene(&noted(&less), 1440, &[ICON]));
    assert_eq!(classify_step(&gone, &item, bone), UNACCOUNTED);
}

#[test]
fn a_tail_with_one_explained_line_is_kept_whole() {
    let item = parse(HELMET);
    let tip = tooltip(HELMET, false);
    // OCR lost the line before the last: the last is 52 below the line that is
    // left, as below the glyphs of the gloves' unrevealed modifier with Alt
    // held, or further. It is still the tooltip's, so the lost one is missed,
    // not both.
    let without_cold = HELMET.replace(
        "{ Suffix Modifier \"of the Ice\" (Tier: 2) — Elemental, Cold, Resistance }\n\
         +39(36-40)% to Cold Resistance\n",
        "",
    );
    let lost = |gap: i32, scene: &[(i32, &str)]| {
        let mut left = tooltip(&without_cold, false);
        let last = left.lines.pop().unwrap();
        assert!(last.contains("Dexterity"));
        let tail = [&[(gap, last.as_str())], scene].concat();
        classify(&one(over_a_scene(&left, 1440, &tail)), &item)
    };
    for gap in [52, 130] {
        let read = changed(lost(gap, &[]));
        assert_eq!(key(&read), key(&parse(&without_cold)), "{gap}");
        // What stands far below that last line is still the scene's.
        assert_eq!(changed(lost(gap, &[GOLD])), read, "{gap}");
        // Text near it, or right under it, is not told from its own.
        assert_eq!(lost(gap, &[ICON]), UNACCOUNTED, "{gap}");
        assert_eq!(lost(gap, &[(24, GOLD.1)]), UNACCOUNTED, "{gap}");
    }

    // A line that may be a new modifier's, at any gap, keeps the unknown one
    // above it or below it: the whole tail is refused, not left out.
    let read = |tail: &[(i32, &str)]| classify(&one(over_a_scene(&tip, 1440, tail)), &item);
    let fire = "+25% to Fire Resistance";
    for gap in [52, 320] {
        assert_eq!(read(&[(gap, "zorb"), (24, fire)]), UNACCOUNTED, "{gap}");
        assert_eq!(read(&[(gap, fire), (24, "zorb")]), UNACCOUNTED, "{gap}");
        // The controls: neither of the two alone is refused.
        assert_eq!(read(&[(gap, "zorb")]), ReadKind::Unchanged, "{gap}");
        changed(read(&[(gap, fire)]));
        // One whose number OCR lost, a line of the item's own and the note
        // are the tooltip's too.
        for own in [
            "to Fire Resistance",
            "Evasion Rating: 243",
            "Grim Visor",
            NOTE,
        ] {
            let kind = read(&[(gap, "zorb"), (24, own)]);
            assert!(matches!(kind, ReadKind::Unreadable(_)), "{gap} {own}");
        }
    }
    // The interface strings keep nothing: they are ignored wherever they are.
    for hint in ["Alt Inspect", "Shift Compare"] {
        let kind = read(&[(92, hint), (24, "zorb")]);
        assert_eq!(kind, ReadKind::Unchanged, "{hint}");
        assert_eq!(read(&[(92, hint)]), ReadKind::Unchanged, "{hint}");
        assert_eq!(read(&[(24, hint)]), ReadKind::Unchanged, "{hint}");
    }
}

#[test]
fn an_unknown_line_among_the_modifiers_is_still_refused() {
    let item = parse(HELMET);
    let tip = tooltip(HELMET, false);
    let first = tip.lines.iter().position(|l| l.contains("42%")).unwrap();
    for at in first..=tip.lines.len() {
        for gap in [10, 24, 66, 130] {
            let mut lines: Vec<(i32, &str)> = tip.lines.iter().map(|l| (24, l.as_str())).collect();
            lines.insert(at, (gap, "zorb"));
            let read = classify(&one(laid_out(&tip, 1440, lines.into_iter())), &item);
            // Only below every line of the tooltip, and clear of them, is it
            // the scene's.
            let scene = at == tip.lines.len() && gap > 40;
            let want = if scene {
                ReadKind::Unchanged
            } else {
                UNACCOUNTED
            };
            assert_eq!(read, want, "at {at}, gap {gap}");
        }
    }
    // The same line with no place told.
    let mut tip = tip;
    tip.lines.push("zorb".to_string());
    assert_eq!(classify(&read_of(&[&tip]), &item), UNACCOUNTED);
}

/// The detail of a read, which must be refused with `why`.
fn refusal(
    read: TooltipBox,
    item: &Item,
    step: StepChange,
    why: Unreadable,
) -> Option<RefusalDetail> {
    let read = one(read);
    let (kind, detail) = classify_step_detailed(&read, item, step);
    assert_eq!(kind, ReadKind::Unreadable(why));
    assert_eq!(kind, classify_step(&read, item, step));
    detail
}

#[test]
fn a_refusal_names_its_line_or_readings_and_no_text() {
    let (item, waiting) = (parse(HELMET), parse(&unrevealed(HELMET, Kind::Prefix)));
    let any = StepChange::default();
    let tip = tooltip(HELMET, false);
    let count = tip.lines.len();

    // A line nobody knows: its place, its gap at 1440, what it holds and the
    // nearest modifier, never the line. One word OCR misread, two numbers.
    let near = "+7731 to maxinun Mona 8842";
    let read = over_a_scene(&tip, 1080, &[(20, near)]);
    let detail = refusal(read, &item, any, Unreadable::UnaccountedLine).unwrap();
    let RefusalDetail::Line { nearest, .. } = &detail else {
        panic!("{detail:?}");
    };
    let (id, score) = nearest.clone().expect("a modifier like it");
    assert_eq!(id, PLAIN_MANA);
    assert!((50..100).contains(&score), "{score}");
    let n = count + 1;
    assert_eq!(
        detail.to_string(),
        format!(
            "line {n} of {n}, 20 px below the one above, words 3, numbers 2, \
             nearest {PLAIN_MANA} at {score} of 100"
        )
    );
    // One like no modifier, with the scene's text left out below it.
    let read = over_a_scene(&tip, 1440, &[(24, "Zqxj 7731"), GOLD]);
    let detail = refusal(read, &item, any, Unreadable::UnaccountedLine).unwrap();
    assert_eq!(
        detail.to_string(),
        format!(
            "line {n} of {}, 24 px below the one above, words 1, numbers 1",
            n + 1
        )
    );
    // The first line, with nothing above it.
    let lone = Tip {
        lines: vec!["Zqxj".into()],
        ..tip.clone()
    };
    let read = over_a_scene(&lone, 1440, &[]);
    let detail = refusal(read, &item, any, Unreadable::UnaccountedLine).unwrap();
    assert!(
        detail.to_string().starts_with("line 1 of 1, 0 px"),
        "{detail}"
    );
    // A line that reads as a modifier the reveal cannot have left.
    let mut other_side = tip.clone();
    other_side.lines.push("+25% to Fire Resistance".into());
    let read = over_a_scene(&other_side, 1440, &[]);
    let detail = refusal(read, &waiting, REVEALS, Unreadable::UnaccountedLine).unwrap();
    let RefusalDetail::Line { line, nearest, .. } = detail else {
        panic!("{detail:?}");
    };
    assert_eq!(line, n);
    assert_eq!(
        nearest,
        Some(("suffix-to-fire-resistance".to_string(), 100))
    );

    // More than one way: the readings.
    let text = evasion_life_armour_text();
    let bare = parse(&text.replace(STAGS, ""));
    let read = tooltip(&text, false).boxed();
    let detail = refusal(read, &bare, any, Unreadable::Ambiguous).unwrap();
    let RefusalDetail::Readings { named, of } = &detail else {
        panic!("{detail:?}");
    };
    assert_eq!((named.len(), *of), (2, 2));
    let plain = ("prefix-increased-evasion-rating".to_string(), Some(7));
    assert!(named.iter().any(|mods| mods.contains(&plain)), "{detail}");
    let said = detail.to_string();
    assert!(
        said.starts_with("2 readings: ") && said.contains(" | "),
        "{said}"
    );
    assert!(
        said.contains("prefix-increased-evasion-rating T7"),
        "{said}"
    );

    // The hybrid that may hide, and its two carriers.
    let read = tooltip(&format!("{HELMET}{LOW_MANA}"), false).boxed();
    let detail = refusal(read, &item, at_most(1, 1), Unreadable::Ambiguous).unwrap();
    assert_eq!(
        detail,
        RefusalDetail::Hybrid {
            hybrid: HYBRID_WITH_MANA.to_string(),
            carriers: [HYBRID.to_string(), PLAIN_MANA.to_string()],
        }
    );
    assert_eq!(
        detail.to_string(),
        format!("{HYBRID_WITH_MANA} may hide under {HYBRID} and {PLAIN_MANA}")
    );

    // A held modifier that is missing, at the reveal and after a bone (which
    // may have taken it), or that has another value.
    let held = Some(RefusalDetail::Held("suffix-to-dexterity".to_string()));
    let less = noted(&HELMET.replace(DEXTERITY, ""));
    let bone = leaves(Some(Kind::Prefix));
    let missing = refusal(less.boxed(), &waiting, REVEALS, Unreadable::MissingLine);
    assert_eq!(missing, held);
    let taken = refusal(less.boxed(), &item, bone, Unreadable::NotEstablished);
    assert_eq!(taken, held);
    assert_eq!(taken.unwrap().to_string(), "held suffix-to-dexterity");
    let other = noted(HELMET).replace("+25 to Dexterity", "+26 to Dexterity");
    let differs = refusal(
        other.boxed(),
        &waiting,
        REVEALS,
        Unreadable::UnaccountedLine,
    );
    assert_eq!(differs, held);

    // Any other reason says it all, and no read that is not refused has one.
    let mut colourless = tip.boxed();
    colourless.rarity = None;
    assert_eq!(refusal(colourless, &item, any, Unreadable::Rarity), None);
    let mut cut = tip.boxed();
    cut.touches_edge = true;
    assert_eq!(refusal(cut, &item, any, Unreadable::Cut), None);
    let read = over_a_scene(&tip, 1440, &[(24, "Zqxj")]);
    let forged = refusal(read, &item, MARKS_OR_FORGES, Unreadable::NotEstablished);
    assert_eq!(forged, None);
    let read = one(tip.boxed());
    let unchanged = classify_step_detailed(&read, &item, any);
    assert_eq!(unchanged, (ReadKind::Unchanged, None));
}

// ---------------------------------------------------------------------------
// The item as the craft holds it, at every step, and what only an essence or an
// alloy adds. Every item here is made up.

/// A step whose currency is an essence, an alloy or a liquid emotion.
fn by_an_essence(adds: usize, removes: usize) -> StepChange {
    StepChange {
        essence: true,
        ..at_most(adds, removes)
    }
}

/// The steps a craft may be at with an item no modifier of which is
/// unrevealed: nothing known of the step; one on; one off; one off and one on,
/// by an orb and by an essence; an essence that only adds; values rerolled; and
/// the bone, whose note does not show yet.
fn steps() -> [StepChange; 10] {
    [
        StepChange::default(),
        at_most(1, 0),
        at_most(0, 1),
        at_most(1, 1),
        by_an_essence(1, 1),
        by_an_essence(1, 0),
        at_most(0, 0),
        leaves(None),
        leaves(Some(Kind::Prefix)),
        leaves(Some(Kind::Suffix)),
    ]
}

/// The data modifier `m` at its tier `t` as an item's copy writes it, each
/// value at one `end` (0 or 1) of its range.
fn written(m: &DataMod, t: &Tier, end: usize) -> String {
    let mark = match m.section {
        Section::Normal => "",
        Section::Desecrated => "Desecrated ",
        Section::Essence => "Crafted ",
    };
    let side = match m.kind {
        Kind::Prefix => "Prefix",
        Kind::Suffix => "Suffix",
    };
    let mut values = t.values.iter().map(|range| range[end].to_string());
    let mut text = format!(
        "{{ {mark}{side} Modifier \"{}\" (Tier: {}) }}\n",
        t.name, t.tier
    );
    for line in &m.lines {
        for (n, part) in line.split('#').enumerate() {
            if n > 0 {
                text.push_str(&values.next().expect("a value for each #"));
            }
            text.push_str(part);
        }
        text.push('\n');
    }
    text
}

/// A made-up item of the class, on the first base of `variant`.
fn made_up(data: &ClassData, variant: &str, rarity: &str, mods: &str) -> String {
    let base = data.bases.iter().find(|b| b.variant == variant);
    let base = &base.expect("a base of the variant").name;
    let names = match rarity {
        "Rare" => format!("Grim Shard\n{base}"),
        _ => base.clone(),
    };
    format!(
        "Item Class: {}\nRarity: {rarity}\n{names}\n--------\nItem Level: 86\n--------\n{mods}",
        data.class
    )
}

fn class(name: &str) -> &'static ClassData {
    ch_data::class_data_by_name(name).expect("a class of the data")
}

/// The first variant that has both the modifier and a base.
fn a_variant<'d>(data: &'d ClassData, m: &DataMod) -> &'d str {
    let on = |b: &&ch_data::Base| !m.tiers_on(&b.variant).is_empty();
    &data.bases.iter().find(on).expect("a base for it").variant
}

/// Whether the two are worded the same.
fn same_words(a: &DataMod, b: &DataMod) -> bool {
    a.id != b.id && ch_data::same_lines(&a.lines, &b.lines)
}

/// An ordinary modifier of one line on `side` of `variant`, for a made-up item
/// that has `beside`: of no family of it, worded like no other modifier of the
/// class, no line of it and part of no hybrid with one, and with a value of its
/// best tier alone.
fn ordinary(data: &'static ClassData, variant: &str, side: Kind, beside: &DataMod) -> String {
    let alone = |m: &DataMod| {
        let tiers = m.tiers_on(variant);
        let value = |t: &Tier| t.values.iter().map(|r| r[0]).collect::<Vec<f64>>();
        let holds = |t: &Tier, values: &[f64]| {
            let within = |(r, v): (&[f64; 2], &f64)| {
                let (low, high) = ch_data::low_high(*r);
                (low..=high).contains(v)
            };
            t.values.iter().zip(values).all(within)
        };
        let has = |o: &DataMod, line: &String| o.lines.iter().any(|l| l.eq_ignore_ascii_case(line));
        !tiers.is_empty()
            && tiers[1..].iter().all(|t| !holds(t, &value(&tiers[0])))
            && !data.mods.iter().any(|o| same_words(o, m))
            && !has(beside, &m.lines[0])
            && !data
                .mods
                .iter()
                .any(|o| has(o, &m.lines[0]) && beside.lines.iter().any(|l| has(o, l)))
    };
    let fits = |m: &&DataMod| {
        m.section == Section::Normal
            && m.kind == side
            && m.lines.len() == 1
            && m.lines[0].contains('#')
            && !m.shares_family(&beside.family)
            && alone(m)
    };
    let found = data.mods.iter().find(fits);
    let m = found.unwrap_or_else(|| panic!("{} {variant}: no ordinary {side:?}", data.class));
    written(m, &m.tiers_on(variant)[0], 0)
}

/// Where the untouched item of `text` does not read as held: at every step a
/// craft may be at, under the bone's note, waiting, and with one of `news` (a
/// prefix and a suffix) revealed beside it. After a bone an item with a
/// desecrated modifier is refused: a second one is no bone's work.
fn not_as_held(text: &str, news: [&str; 2]) -> Vec<String> {
    let item = parse(text);
    if item_key(&item).is_none() {
        return vec!["it has no key".to_string()];
    }
    let mut wrong = Vec::new();
    let mut see = |what: &str, right: bool, read: &ReadKind| {
        if !right {
            wrong.push(format!("{what}: {}", said(read)));
        }
    };
    let changed_to = |read: &ReadKind, text: &str| match read {
        ReadKind::Changed(read) => item_key(read) == item_key(&parse(text)),
        _ => false,
    };
    let tip = tooltip(text, false);
    for step in steps() {
        let read = classed(&tip, &item, step);
        see(&format!("{step:?}"), read == ReadKind::Unchanged, &read);
    }
    for (side, new) in [Kind::Prefix, Kind::Suffix].into_iter().zip(news) {
        let with_one = unrevealed(text, side);
        let waiting = parse(&with_one);
        let read = classed(&noted(text), &item, leaves(Some(side)));
        let right = if item.has_desecrated() {
            read == ReadKind::Unreadable(Unreadable::NotEstablished)
        } else {
            changed_to(&read, &with_one)
        };
        see("after the bone", right, &read);
        let read = classed(&noted(text), &waiting, REVEALS);
        see("waiting", read == ReadKind::Unchanged, &read);
        let after = format!("{text}{new}");
        let read = classed(&tooltip(&after, false), &waiting, REVEALS);
        see("after the reveal", changed_to(&read, &after), &read);
    }
    wrong
}

/// A read in words: its state, or its reason.
fn said(read: &ReadKind) -> String {
    match read {
        ReadKind::Unreadable(why) => why.as_str().to_string(),
        ReadKind::Changed(read) => format!("changed to {:?}", item_key(read)),
        other => other.state().to_string(),
    }
}

/// Runs `check` over every class of the data, shared among threads, and gives
/// back what it finds.
fn over_every_class(check: fn(&'static ClassData) -> Vec<String>) -> Vec<String> {
    let count = ch_data::index().classes.len();
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        let run = || {
            let mut found = Vec::new();
            loop {
                let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if at >= count {
                    return found;
                }
                found.extend(check(ch_data::embedded_class(at)));
            }
        };
        let runs: Vec<_> = (0..threads).map(|_| scope.spawn(run)).collect();
        runs.into_iter()
            .flat_map(|r| r.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    })
}

/// `text`'s tooltip as the game draws it: the class first, with the item level
/// beside it when Alt is held, and no line of the item level's own. With Alt
/// the ranges show; the side and the tier stand at the box's edges, where the
/// reader drops them.
fn as_drawn(text: &str, class: &str, alt: bool) -> Tip {
    let mut tip = tooltip(text, alt);
    tip.lines.retain(|l| !l.contains("Modifier \""));
    let at = tip.lines.iter().position(|l| l.starts_with("Item Level"));
    let level = tip.lines.remove(at.expect("the item level"));
    let first = if alt {
        format!("{class}: {level}")
    } else {
        class.to_string()
    };
    tip.lines.insert(0, first);
    tip
}

/// A made-up helmet whose Rarity, at a value of both its best tiers, is a
/// suffix, beside an ordinary prefix and an ordinary suffix.
const RARE_HELMET: &str = "Item Class: Helmets\nRarity: Rare\nDusk Brow\nHunter Hood\n--------\n\
    Evasion Rating: 388 (augmented)\n--------\nRequires: Level 52, 71 Dex\n--------\n\
    Item Level: 79\n--------\n\
    { Prefix Modifier \"Vaporous\" (Tier: 2) — Evasion }\n+163(147-176) to Evasion Rating\n\
    { Suffix Modifier \"of Archaeology\" (Tier: 1) }\n17(15-18)% increased Rarity of Items found\n\
    { Crafted Suffix Modifier \"of the Jaguar\" (Tier: 2) — Attribute }\n+29(28-30) to Dexterity\n";
const RARITY_SUFFIX: &str =
    "{ Suffix Modifier \"of Archaeology\" (Tier: 1) }\n17(15-18)% increased Rarity of Items found\n";
const RARITY_PREFIX: &str =
    "{ Prefix Modifier \"Hoarder's\" (Tier: 1) }\n17(16-19)% increased Rarity of Items found\n";
const CRAFTED: &str =
    "{ Crafted Suffix Modifier \"of the Jaguar\" (Tier: 2) — Attribute }\n+29(28-30) to Dexterity\n";
const LIFE: &str = "{ Prefix Modifier \"Stout\" (Tier: 6) — Life }\n+75(60-79) to maximum Life\n";
const COLD_SUFFIX: &str =
    "{ Suffix Modifier \"of the Ice\" (Tier: 2) — Elemental, Cold, Resistance }\n\
    +39(36-40)% to Cold Resistance\n";

const RARITY_P: &str = "prefix-increased-rarity-of-items-found";
const RARITY_S: &str = "suffix-increased-rarity-of-items-found";

#[test]
fn the_item_as_held_reads_at_every_step() {
    let as_a_prefix = RARE_HELMET.replace(RARITY_SUFFIX, RARITY_PREFIX);
    let both = RARE_HELMET.replace(RARITY_SUFFIX, &format!("{RARITY_PREFIX}{RARITY_SUFFIX}"));
    for (what, text) in [
        ("a suffix", RARE_HELMET),
        ("a prefix", &as_a_prefix),
        ("both, at one value", &both),
    ] {
        // Of a pair that shares a line a reveal is refused, as ever: one line
        // of a tooltip may be the sum of the two.
        let refused: &[&str] = match text == both {
            true => &["after the reveal: the lines read more than one way"; 2],
            false => &[],
        };
        assert_eq!(not_as_held(text, [LIFE, FIRE_SUFFIX]), refused, "{what}");
        // As the game draws it, and with the headers that settle it alone.
        let item = parse(text);
        for step in steps() {
            for tip in [
                as_drawn(text, "Helmet", false),
                as_drawn(text, "Helmet", true),
                tooltip(text, true),
            ] {
                let read = classed(&tip, &item, step);
                assert_eq!(read, ReadKind::Unchanged, "{what}, {step:?}");
            }
        }
    }
    // The control: the held lines in another order are the same item, and the
    // held one gone is no longer it.
    let item = parse(RARE_HELMET);
    let mut turned = tooltip(RARE_HELMET, false);
    turned.lines.reverse();
    let gone = tooltip(&RARE_HELMET.replace(RARITY_SUFFIX, ""), false);
    for step in [StepChange::default(), at_most(1, 1), at_most(0, 1)] {
        assert_eq!(classed(&turned, &item, step), ReadKind::Unchanged);
        let read = changed(classed(&gone, &item, step));
        assert_eq!(key(&read).mods.len(), 2, "{step:?}");
    }
}

#[test]
fn every_modifier_only_an_essence_adds_or_worded_twice_reads_as_held() {
    fn check(data: &'static ClassData) -> Vec<String> {
        let mut found = Vec::new();
        for m in &data.mods {
            let twice = data.mods.iter().any(|o| same_words(m, o));
            if m.section != Section::Essence && !twice {
                continue;
            }
            let variant = a_variant(data, m);
            let news = [Kind::Prefix, Kind::Suffix].map(|side| ordinary(data, variant, side, m));
            // Its best tier at the one end, its worst at the other.
            let tiers = m.tiers_on(variant);
            let mut texts = vec![
                written(m, &tiers[0], 0),
                written(m, &tiers[tiers.len() - 1], 1),
            ];
            texts.dedup();
            for text in &texts {
                let text = made_up(data, variant, "Rare", text);
                let wrong = not_as_held(&text, [&news[0], &news[1]]);
                found.push(format!("{} {}: {wrong:?}", data.class, m.id));
            }
        }
        found
    }
    let found = over_every_class(check);
    let wrong: Vec<&String> = found.iter().filter(|f| !f.ends_with(": []")).collect();
    assert!(
        wrong.is_empty(),
        "{} of {}: {wrong:#?}",
        wrong.len(),
        found.len()
    );
    // 215 only an essence or an alloy adds and the two each of 18 wordings.
    assert!(found.len() >= 215 + 36, "{}", found.len());
}

#[test]
fn a_new_modifier_worded_alike_on_both_sides_is_still_refused() {
    let before = RARE_HELMET.replace(RARITY_SUFFIX, "");
    let item = parse(&before);
    let after = format!("{before}{RARITY_SUFFIX}");
    for step in steps() {
        for (what, text) in [
            ("beside the held ones", &after),
            ("for a held one", &after.replace(CRAFTED, "")),
        ] {
            let read = classed(&tooltip(text, false), &item, step);
            assert_eq!(
                read,
                ReadKind::Unreadable(Unreadable::Ambiguous),
                "{what}, {step:?}"
            );
        }
    }
    // Under the note it is no bone's work, whichever side it is on.
    for side in [Kind::Prefix, Kind::Suffix] {
        let waiting = parse(&unrevealed(&before, side));
        assert_eq!(
            classed(&noted(&after), &item, leaves(Some(side))),
            UNACCOUNTED
        );
        assert_eq!(classed(&noted(&after), &waiting, REVEALS), UNACCOUNTED);
        // The reveal: the side that waited tells it.
        let read = changed(classed(&tooltip(&after, false), &waiting, REVEALS));
        let id = if side == Kind::Prefix {
            RARITY_P
        } else {
            RARITY_S
        };
        assert!(has(&key(&read), id, 1), "{side:?}");
    }

    // The held one with another value: rerolled, or gone and its twin landed.
    let held = parse(RARE_HELMET);
    let other = RARE_HELMET.replace("17(15-18)%", "16(15-18)%");
    let refused = |read: ReadKind, what: &dyn std::fmt::Debug| {
        assert!(
            matches!(read, ReadKind::Unreadable(_)),
            "{what:?}: {}",
            said(&read)
        );
    };
    for step in steps() {
        refused(classed(&tooltip(&other, false), &held, step), &step);
    }
    for side in [Kind::Prefix, Kind::Suffix] {
        let waiting = parse(&unrevealed(RARE_HELMET, side));
        refused(
            classed(&noted(&other), &held, leaves(Some(side))),
            &"the bone",
        );
        refused(classed(&noted(&other), &waiting, REVEALS), &"waiting");
        let revealed = format!("{other}{}", [LIFE, FIRE_SUFFIX][side as usize]);
        refused(
            classed(&tooltip(&revealed, false), &waiting, REVEALS),
            &"the reveal",
        );
    }
}

#[test]
fn a_second_rarity_beside_the_held_one_is_read() {
    let suffix = |value: u32| RARITY_SUFFIX.replace("17(", &format!("{value}("));
    let bare = RARE_HELMET.replace(RARITY_SUFFIX, "");
    for (what, held, new, lands) in [
        ("a suffix", RARITY_PREFIX.to_string(), suffix(15), RARITY_S),
        (
            "a suffix, either's value",
            RARITY_PREFIX.to_string(),
            suffix(18),
            RARITY_S,
        ),
        (
            "a suffix, the held value",
            RARITY_PREFIX.to_string(),
            suffix(17),
            RARITY_S,
        ),
        ("a prefix", suffix(18), RARITY_PREFIX.to_string(), RARITY_P),
    ] {
        let before = format!("{bare}{held}");
        let item = parse(&before);
        // Whichever of the two the tooltip draws first.
        for after in [format!("{before}{new}"), format!("{bare}{new}{held}")] {
            for step in [
                StepChange::default(),
                at_most(1, 0),
                at_most(1, 1),
                by_an_essence(1, 0),
                by_an_essence(1, 1),
            ] {
                let read = changed(classed(&tooltip(&after, false), &item, step));
                assert_eq!(key(&read), key(&parse(&after)), "{what}, {step:?}");
                assert!(has(&key(&read), lands, 1), "{what}, {step:?}");
            }
        }
        // An orb that takes another one for it.
        let swapped = format!("{before}{new}").replace(CRAFTED, "");
        let read = changed(classed(&tooltip(&swapped, false), &item, at_most(1, 1)));
        assert_eq!(key(&read), key(&parse(&swapped)), "{what}");
    }
}

#[test]
fn a_full_side_tells_a_new_modifiers_side() {
    let bare = RARE_HELMET.replace(RARITY_SUFFIX, "");
    let steps = [
        StepChange::default(),
        at_most(1, 0),
        at_most(1, 1),
        by_an_essence(1, 0),
    ];
    let two_suffixes = format!("{bare}{COLD_SUFFIX}");
    let mana = MANA.replace("(Tier: 5)", "(Tier: 3)");
    let two_prefixes = format!("{bare}{LIFE}");
    for (one_free, full, lands, twin) in [
        (
            &two_suffixes,
            format!("{two_suffixes}{FIRE_SUFFIX}"),
            RARITY_PREFIX,
            RARITY_P,
        ),
        (
            &two_prefixes,
            format!("{two_prefixes}{mana}"),
            RARITY_SUFFIX,
            RARITY_S,
        ),
    ] {
        for step in steps {
            let land = |before: &str| {
                let after = tooltip(&format!("{before}{lands}"), false);
                classed(&after, &parse(before), step)
            };
            let read = changed(land(&full));
            assert_eq!(key(&read), key(&parse(&format!("{full}{lands}"))));
            assert!(has(&key(&read), twin, 1), "{step:?}");
            // The control: with a place free on it, both sides are possible.
            let refused = ReadKind::Unreadable(Unreadable::Ambiguous);
            assert_eq!(land(one_free), refused, "{twin}, {step:?}");
        }
    }
    // An orb that may have made the place itself does not tell it.
    let full = format!("{two_suffixes}{FIRE_SUFFIX}");
    let after = format!("{full}{RARITY_PREFIX}").replace(COLD_SUFFIX, "");
    assert_eq!(
        classed(&tooltip(&after, false), &parse(&full), at_most(1, 1)),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );

    // A magic item holds one of each.
    let magic = |mods: &str| {
        let head = "Item Class: Helmets\nRarity: Magic\nHunter Hood\n--------\nItem Level: 79\n--------\n";
        format!("{head}{mods}")
    };
    for (held, lands) in [(CRAFTED, RARITY_PREFIX), (LIFE, RARITY_SUFFIX)] {
        let after = magic(&format!("{held}{lands}"));
        let read = classed(&tooltip(&after, false), &parse(&magic(held)), at_most(1, 0));
        assert_eq!(key(&changed(read)), key(&parse(&after)), "{lands}");
    }

    // How many a jewel holds of a side is not established: two of one side and
    // a third of its words are not told from the other side's.
    let jewels = class("Jewels");
    let twin = |id: &str| jewels.find_mod(id).unwrap();
    let ours =
        twin("suffix-notable-passive-skills-in-radius-also-grant-of-damage-taken-recouped-as-life");
    let theirs = twin("desecrated-prefix-notable-passive-skills-in-radius-also-grant-of-damage-taken-recouped-as-life");
    assert!(same_words(ours, theirs) && ours.kind != theirs.kind);
    let variant = a_variant(jewels, ours);
    let mut suffixes = jewels.mods.iter().filter(|m| {
        m.section == Section::Normal
            && m.kind == Kind::Suffix
            && m.lines.len() == 1
            && !m.shares_family(&ours.family)
            && m.tiers_on(variant).len() == 1
    });
    let held: String = (0..2)
        .map(|_| suffixes.next().expect("a suffix"))
        .map(|m| written(m, &m.tiers_on(variant)[0], 0))
        .collect();
    let (before, new) = (
        made_up(jewels, variant, "Rare", &held),
        &ours.tiers_on(variant)[0],
    );
    let value = theirs.tiers_on(variant)[0].values[0];
    let shared = (0..2).find(|end| {
        let (low, high) = ch_data::low_high(value);
        (low..=high).contains(&new.values[0][*end])
    });
    let after = format!(
        "{before}{}",
        written(ours, new, shared.expect("a value of both"))
    );
    assert_eq!(
        classed(
            &tooltip(&after, false),
            &parse(&before),
            StepChange::default()
        ),
        ReadKind::Unreadable(Unreadable::Ambiguous)
    );
}

#[test]
fn an_exalt_never_lands_a_twin_only_a_desecration_adds() {
    fn check(data: &'static ClassData) -> Vec<String> {
        let mut found = Vec::new();
        for theirs in data
            .mods
            .iter()
            .filter(|m| m.section == Section::Desecrated)
        {
            let same = |m: &&DataMod| m.section == Section::Normal && same_words(m, theirs);
            let Some(ours) = data.mods.iter().find(same) else {
                continue;
            };
            let variant = a_variant(data, theirs);
            let other = ordinary(data, variant, ours.kind.other(), ours);
            let before = made_up(data, variant, "Rare", &other);
            let item = parse(&before);
            for (tier, end) in ours.tiers_on(variant).iter().flat_map(|t| [(t, 0), (t, 1)]) {
                let after = format!("{before}{}", written(ours, tier, end));
                let tip = tooltip(&after, false);
                for step in [
                    at_most(1, 0),
                    at_most(1, 1),
                    by_an_essence(1, 1),
                    at_most(2, 0),
                ] {
                    let read = classed(&tip, &item, step);
                    let theirs = |i: &Item| key(i).mods.iter().any(|(id, _)| *id == theirs.id);
                    let right = match &read {
                        ReadKind::Changed(i) => !theirs(i) && key(i) == key(&parse(&after)),
                        // Its values are of two of its own tiers.
                        ReadKind::Unreadable(why) => *why == Unreadable::AmbiguousTier,
                        _ => false,
                    };
                    let kind = if !right {
                        "wrong"
                    } else if matches!(read, ReadKind::Changed(_)) {
                        "read"
                    } else {
                        "open"
                    };
                    let what = format!("{} {} T{} {step:?}", data.class, ours.id, tier.tier);
                    found.push(format!("{kind} {what}: {}", said(&read)));
                }
            }
        }
        found
    }
    let found = over_every_class(check);
    let of = |kind: &str| found.iter().filter(|f| f.starts_with(kind)).count();
    let wrong: Vec<&String> = found.iter().filter(|f| f.starts_with("wrong")).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(
        of("read") > 5 * of("open").max(1),
        "{} {}",
        of("read"),
        of("open")
    );

    // The controls: where nothing is known of the step, and at the reveal of an
    // item that waits on both twins' side, it may be either.
    let traps = class("Traps");
    let ours = traps.find_mod("suffix-to-trap-limit").unwrap();
    let variant = a_variant(traps, ours);
    let before = made_up(
        traps,
        variant,
        "Rare",
        &ordinary(traps, variant, Kind::Prefix, ours),
    );
    let after = format!("{before}{}", written(ours, &ours.tiers_on(variant)[1], 0));
    let refused = ReadKind::Unreadable(Unreadable::Ambiguous);
    let tip = tooltip(&after, false);
    assert_eq!(
        classed(&tip, &parse(&before), StepChange::default()),
        refused
    );
    let waiting = parse(&unrevealed(&before, Kind::Suffix));
    assert_eq!(classed(&tip, &waiting, REVEALS), refused);
}

/// The Celestial Alloy of a wand: two lines, each also an ordinary modifier's.
const CELESTIAL: &str = "essence-prefix-celestial-alloy";

/// A made-up wand with `mods`, and Celestial Alloy's modifier as a copy.
fn wand(mods: &str) -> String {
    made_up(class("Wands"), "all", "Rare", mods)
}

fn celestial() -> String {
    let alloy = class("Wands")
        .find_mod(CELESTIAL)
        .expect("the alloy's modifier");
    assert_eq!((alloy.lines.len(), alloy.section), (2, Section::Essence));
    written(alloy, &alloy.tiers_on("all")[0], 0)
}

const CAST_SPEED: &str =
    "{ Suffix Modifier \"of Expertise\" (Tier: 5) — Caster, Speed }\n17(16-18)% increased Cast Speed\n";

#[test]
fn a_held_line_without_its_number_is_refused_at_every_step() {
    let alloyed = wand(&format!("{}{CAST_SPEED}", celestial()));
    for (text, line) in [
        (RARE_HELMET, "17% increased Rarity of Items found"),
        (RARE_HELMET, "+163 to Evasion Rating"),
        (HELMET, "42% increased Armour and Evasion"),
        (HELMET, "+42 to maximum Life"),
        (&alloyed, "+142 to maximum Mana"),
        (&alloyed, "17% increased Cast Speed"),
    ] {
        let item = parse(text);
        let lost: String = line.chars().filter(|c| !c.is_ascii_digit()).collect();
        assert!(lost.len() < line.len());
        for step in steps() {
            let read = classed(&tooltip(text, false).replace(line, &lost), &item, step);
            assert_eq!(read, UNACCOUNTED, "{line}, {step:?}");
        }
        for side in [Kind::Prefix, Kind::Suffix] {
            let waiting = parse(&unrevealed(text, side));
            let tip = noted(text).replace(line, &lost);
            assert_eq!(
                classed(&tip, &item, leaves(Some(side))),
                UNACCOUNTED,
                "{line}"
            );
            assert_eq!(classed(&tip, &waiting, REVEALS), UNACCOUNTED, "{line}");
            let mut tip = tooltip(text, false).replace(line, &lost);
            tip.lines.push("+25% to Fire Resistance".to_string());
            assert_eq!(classed(&tip, &waiting, REVEALS), UNACCOUNTED, "{line}");
        }
    }
}

#[test]
fn a_modifier_that_starts_with_the_class_name_is_read() {
    for (class_name, one, id) in [
        (
            "Bows",
            "Bow",
            "suffix-bow-attacks-have-surpassing-chance-to-fire-an-additional-projectile",
        ),
        (
            "Daggers",
            "Dagger",
            "desecrated-prefix-dagger-skills-have-chance-to-double-number-of-projectiles-fired",
        ),
        (
            "Traps",
            "Trap",
            "desecrated-prefix-traps-have-surpassing-chance-to-rearm",
        ),
    ] {
        let data = class(class_name);
        let m = data.find_mod(id).expect("the modifier");
        let variant = a_variant(data, m);
        let news = [Kind::Prefix, Kind::Suffix].map(|side| ordinary(data, variant, side, m));
        let theirs = written(m, &m.tiers_on(variant)[0], 0);
        let bare = made_up(
            data,
            variant,
            "Rare",
            &news[(m.kind == Kind::Prefix) as usize],
        );
        let text = format!("{bare}{theirs}");
        let alone = made_up(data, variant, "Rare", &theirs);
        assert_eq!(not_as_held(&alone, [&news[0], &news[1]]), [""; 0], "{one}");
        let (item, before) = (parse(&text), parse(&bare));
        let number = |line: &str| line.chars().any(|c| c.is_ascii_digit());
        for alt in [false, true] {
            let tip = as_drawn(&text, one, alt);
            for step in steps() {
                assert_eq!(
                    classed(&tip, &item, step),
                    ReadKind::Unchanged,
                    "{one} {step:?}"
                );
            }
            // It lands, and it goes.
            let any = StepChange::default();
            assert_eq!(
                key(&changed(classed(&tip, &before, any))),
                key(&item),
                "{one}"
            );
            let gone = as_drawn(&bare, one, alt);
            assert_eq!(
                key(&changed(classed(&gone, &item, any))),
                key(&before),
                "{one}"
            );

            // With its number lost it is refused, also where the class line
            // should stand: it is not taken for that one.
            let mut lost = tip.clone();
            let line = lost.lines.iter_mut().rfind(|l| l.starts_with(one)).unwrap();
            assert!(number(line));
            line.retain(|c| !c.is_ascii_digit());
            assert_eq!(classed(&lost, &item, any), UNACCOUNTED, "{one}");
            lost.lines.remove(0);
            lost.lines.rotate_right(1);
            assert!(lost.lines[0].starts_with(one) && !number(&lost.lines[0]));
            assert_eq!(classed(&lost, &item, any), UNACCOUNTED, "{one}");
            // With its number it is read there.
            let mut first = tip.clone();
            first.lines.remove(0);
            first.lines.rotate_right(1);
            assert_eq!(classed(&first, &item, any), ReadKind::Unchanged, "{one}");
        }
        // The first line may hold more than the class; another line may not.
        let mut more = as_drawn(&text, one, false);
        more.lines[0].push_str(" Equipped");
        assert_eq!(
            classed(&more, &item, StepChange::default()),
            ReadKind::Unchanged
        );
        more.lines.rotate_left(1);
        assert_eq!(classed(&more, &item, StepChange::default()), UNACCOUNTED);
    }
}

#[test]
fn an_alloys_modifier_reads_when_held_and_when_it_lands() {
    let mana_wand =
        wand(&format!("{MANA}{CAST_SPEED}").replace("(Tier: 5) — Mana", "(Tier: 4) — Mana"));
    let after = wand(&format!("{}{CAST_SPEED}", celestial()));
    let held = parse(&after);
    let news = [Kind::Prefix, Kind::Suffix].map(ordinary_of_a_wand);
    assert_eq!(not_as_held(&after, [&news[0], &news[1]]), [""; 0]);
    let new = &news[1];
    assert_eq!(
        classed(&as_drawn(&after, "Wand", true), &held, at_most(1, 1)),
        ReadKind::Unchanged
    );

    // It lands by an alloy, which takes one off: a prefix, and the suffix beside
    // the held ones.
    let tip = tooltip(&after, false);
    let before = parse(&mana_wand);
    let swap = by_an_essence(1, 1);
    let read = changed(classed(&tip, &before, swap));
    assert!(has(&key(&read), CELESTIAL, 1));
    assert_as_grabbed(read, &after);
    // At any other step nothing adds it: its lines are never it.
    for step in steps().into_iter().filter(|s| *s != swap) {
        if let ReadKind::Changed(read) = classed(&tip, &before, step) {
            assert!(!has(&key(&read), CELESTIAL, 1), "{step:?}");
        }
    }
    let waiting = parse(&unrevealed(&mana_wand, Kind::Prefix));
    let read = classed(
        &tooltip(&format!("{mana_wand}{}", celestial()), false),
        &waiting,
        REVEALS,
    );
    assert!(matches!(read, ReadKind::Unreadable(_)), "{}", said(&read));

    // An item that holds it goes on: its craft's next steps change others.
    for (step, text) in [
        (at_most(1, 0), format!("{after}{new}")),
        (
            at_most(1, 1),
            format!("{after}{new}").replace(CAST_SPEED, ""),
        ),
        (at_most(0, 1), after.replace(CAST_SPEED, "")),
        (at_most(0, 1), after.replace(&celestial(), "")),
    ] {
        let read = changed(classed(&tooltip(&text, false), &held, step));
        assert_eq!(key(&read), key(&parse(&text)), "{step:?}");
        assert_as_grabbed(read, &text);
    }

    // Two ordinary modifiers with its two lines: beside a swap by an alloy, or
    // on an item that holds it, they may be it summed into one of them. An orb
    // on an item without it cannot bring it.
    let level =
        "{ Prefix Modifier \"Mage's\" (Tier: 3) — Caster }\n+1 to Level of all Spell Skills\n";
    let plain = parse(&wand(&format!("{level}{CAST_SPEED}")));
    let mana = "{ Prefix Modifier \"Blue\" (Tier: 1) — Mana }\n+155(150-164) to maximum Mana\n";
    let pair = tooltip(&wand(&format!("{level}{mana}")), false);
    let hidden = |step| {
        let read = one(pair.boxed());
        classify_step_detailed(&read, &plain, step)
    };
    let (read, detail) = hidden(swap);
    assert_eq!(read, ReadKind::Unreadable(Unreadable::Ambiguous));
    let Some(RefusalDetail::Hybrid { hybrid, .. }) = detail else {
        panic!("{detail:?}");
    };
    assert_eq!(hybrid, CELESTIAL);
    changed(hidden(at_most(1, 1)).0);
}

/// An ordinary modifier of a wand to stand beside Celestial Alloy's.
fn ordinary_of_a_wand(side: Kind) -> String {
    let wands = class("Wands");
    ordinary(wands, "all", side, wands.find_mod(CELESTIAL).unwrap())
}

#[test]
fn a_line_only_an_essence_adds_is_not_read_as_another() {
    fn check(data: &'static ClassData) -> Vec<String> {
        let mut found = Vec::new();
        for m in data.mods.iter().filter(|m| m.section == Section::Essence) {
            // With the words of an ordinary one, or in each of its lines with
            // those of one, it is that where nothing adds it.
            let alike = |line: &String| {
                let one = |o: &DataMod| o.lines.len() == 1 && o.lines[0].eq_ignore_ascii_case(line);
                data.mods.iter().any(|o| o.id != m.id && one(o))
            };
            let twin = m.lines.iter().all(alike);
            let variant = a_variant(data, m);
            let other = ordinary(data, variant, m.kind.other(), m);
            let before = made_up(data, variant, "Rare", &other);
            let item = parse(&before);
            let after = format!("{before}{}", written(m, &m.tiers_on(variant)[0], 0));
            let tip = tooltip(&after, false);
            for step in steps() {
                let read = classed(&tip, &item, step);
                let right = match &read {
                    ReadKind::Changed(i) if step == by_an_essence(1, 1) => {
                        key(i) == key(&parse(&after))
                    }
                    ReadKind::Unreadable(_) => {
                        step != by_an_essence(1, 1) || (twin && m.lines.len() == 1)
                    }
                    ReadKind::Changed(_) => twin,
                    _ => false,
                };
                let kind = if right { "right" } else { "wrong" };
                let what = format!("{} {} {step:?}", data.class, m.id);
                found.push(format!("{kind} {twin} {what}: {}", said(&read)));
            }
        }
        found
    }
    let found = over_every_class(check);
    let wrong: Vec<&String> = found.iter().filter(|f| f.starts_with("wrong")).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(found.len(), 215 * steps().len());
    // Adaptive Alloy on Sceptres and the alloys of two lines, few of the 215.
    let twins = found.iter().filter(|f| f.starts_with("right true")).count();
    assert!(
        twins > 0 && twins < found.len() / 10,
        "{twins} of {}",
        found.len()
    );

    // The one the owner may meet: "Magnitude of Ailments" of a Prismatic Alloy
    // beside the ordinary "Magnitude of Damaging Ailments".
    let bows = class("Bows");
    let ordinary_one = bows
        .find_mod("suffix-increased-magnitude-of-damaging-ailments-you-inflict")
        .unwrap();
    let theirs = ordinary_one
        .tiers_on("all")
        .iter()
        .find(|t| t.values == [[20.0, 30.0]]);
    let before = made_up(bows, "all", "Rare", "");
    let after = format!("{before}{}", written(ordinary_one, theirs.unwrap(), 0));
    let read = changed(classed(
        &tooltip(&after, false),
        &parse(&before),
        at_most(1, 0),
    ));
    assert_eq!(key(&read), key(&parse(&after)), "the control");
}

#[test]
fn the_item_read_after_an_essence_equals_the_grab() {
    /// What each essence, alloy or liquid emotion of the class leaves on an
    /// item, on the first variant it gives a modifier of the data.
    fn check(data: &'static ClassData) -> Vec<String> {
        let mut found = Vec::new();
        for e in data.essences.iter().chain(&data.liquid) {
            let known = |b: &&ch_data::Base| e.matches.get(&b.variant).is_some_and(Option::is_some);
            let Some(variant) = data.bases.iter().find(known).map(|b| b.variant.as_str()) else {
                continue;
            };
            let matched = e.matches[variant].as_ref().unwrap();
            let m = data.find_mod(&matched.mod_id).expect("its modifier");
            let tier = m
                .tiers_on(variant)
                .iter()
                .find(|t| t.tier == matched.tier)
                .unwrap();
            // Words of two modifiers are refused with neither held.
            if data.mods.iter().any(|o| same_words(m, o)) {
                continue;
            }
            let removes = e.removes == Some(true) || !data.liquid.is_empty();
            let beside = ordinary(data, variant, m.kind.other(), m);
            let taken = ordinary(data, variant, m.kind, m);
            let new = written(m, tier, 0)
                .replace("Crafted ", "")
                .replacen("{ ", "{ Crafted ", 1);
            let after = made_up(data, variant, "Rare", &format!("{beside}{new}"));
            // One that only adds makes a magic item rare.
            let (before, step) = if removes {
                let before = made_up(data, variant, "Rare", &format!("{beside}{taken}"));
                (before, by_an_essence(1, 1))
            } else {
                (
                    made_up(data, variant, "Magic", &beside),
                    by_an_essence(1, 0),
                )
            };
            let read = classed(&tooltip(&after, false), &parse(&before), step);
            let grabbed = parse(&after);
            assert!(grabbed.modifiers.iter().any(|m| m.crafted), "{after}");
            let what = format!("{} {}", data.class, e.name);
            found.push(match read {
                ReadKind::Changed(read) => {
                    assert_eq!(ch_data::join(&read), ch_data::join(&grabbed), "{what}");
                    let read = as_read(*read);
                    assert_eq!(read.modifiers, as_read(grabbed.clone()).modifiers, "{what}");
                    // The name of an item that became rare is not read.
                    assert!(!removes || read == as_read(grabbed), "{what}");
                    "read".to_string()
                }
                // Values of two tiers: refused, as after any step.
                ReadKind::Unreadable(Unreadable::AmbiguousTier) => "open".to_string(),
                other => format!("{what}: {}", said(&other)),
            });
        }
        found
    }
    let found = over_every_class(check);
    let of = |kind: &str| found.iter().filter(|f| *f == kind).count();
    let mut rest: Vec<&String> = found
        .iter()
        .filter(|f| !["read", "open"].contains(&f.as_str()))
        .collect();
    rest.sort();
    // Long lines all but a word alike, refused after any step: `Chaos Damage`
    // and `Cold Damage`, and `Armour` and `Break Armour`.
    let near = ["Greed", "Guilt", "Ire"]
        .map(|l| format!("Jewels Ancient Diluted Liquid {l}: the lines read more than one way"));
    assert_eq!(rest, near.iter().collect::<Vec<_>>(), "of {}", found.len());
    assert!(
        of("read") > 400 && of("open") * 10 < of("read"),
        "{} {}",
        of("read"),
        of("open")
    );

    // An essence's modifier in the place of a revealed one of the same words is
    // a new one: crafted, no longer desecrated.
    let life = |mark: &str, name: &str, tier: u32, value: u32| {
        format!("{{ {mark}Prefix Modifier \"{name}\" (Tier: {tier}) }}\n+{value} to maximum Life\n")
    };
    let bare = RARE_HELMET.replace("Crafted ", "");
    let before = parse(&format!("{bare}{}", life("Desecrated ", "Stout", 6, 75)));
    assert!(before.has_desecrated());
    let after = format!("{bare}{}", life("Crafted ", "Rotund", 4, 104));
    let tip = tooltip(&after, false);
    assert_as_grabbed(changed(classed(&tip, &before, by_an_essence(1, 1))), &after);
    // The controls: an orb's is not crafted, and at an essence's step neither
    // is one of a tier no essence gives, nor one the item held.
    let read = changed(classed(&tip, &before, at_most(1, 1)));
    assert!(!read.modifiers.iter().any(|m| m.crafted));
    let tip = tooltip(&format!("{bare}{}", life("", "Fecund", 1, 165)), false);
    let read = changed(classed(&tip, &parse(&bare), by_an_essence(1, 1)));
    assert!(!read.modifiers.iter().any(|m| m.crafted));
}

#[test]
fn a_held_pair_that_shares_a_line_is_named() {
    let pair =
        "prefix-increased-physical-damage and prefix-increased-physical-damage-2 share a line";
    let calamity = "\n{ Suffix Modifier \"of Calamity\" (Tier: 3) — Attack, Critical }\n40(37-46)% increased Critical Hit Chance";
    let after = hybrid_crossbow_text();
    let before = after.replace(calamity, "");
    let waiting = parse(&unrevealed(&before, Kind::Suffix));
    // At a step that removes one, and after a reveal.
    for (tip, item, step) in [
        (tooltip(&before, false), &parse(&after), at_most(0, 1)),
        (tooltip(&after, false), &waiting, REVEALS),
    ] {
        let detail = refusal(tip.boxed(), item, step, Unreadable::Ambiguous).unwrap();
        assert_eq!(detail.to_string(), pair, "{step:?}");
    }
}

#[test]
fn a_refusals_detail_names_the_last_header_a_held_modifier_and_the_alt_form() {
    let item = parse(HELMET);
    let any = StepChange::default();
    let detail = |read: TooltipBox| {
        let detail = refusal(read, &item, any, Unreadable::UnaccountedLine);
        detail.expect("a line").to_string()
    };
    // A header with nothing under it at the tooltip's end is the line named.
    let mut tip = tooltip(HELMET, true);
    tip.lines
        .push("Prefix Modifier \"Beryl\" (Tier: 10)".to_string());
    let n = tip.lines.len();
    let said = detail(over_a_scene(&tip, 1440, &[]));
    assert!(
        said.starts_with(&format!("line {n} of {n}, 24 px")),
        "{said}"
    );

    // Several of the helmet's modifiers have the words of the hybrid's line;
    // the one named is the one it holds.
    let line = "42% increased Armour and Evasion";
    let lost = |tip: Tip| {
        let mut tip = tip;
        let at = tip.lines.iter().position(|l| l.starts_with("42")).unwrap();
        tip.lines[at] = "% increased Armour and Evasion".to_string();
        tip
    };
    let same: Vec<&str> = class("Helmets")
        .mods
        .iter()
        .filter(|m| !m.tiers_on("str_dex").is_empty())
        .filter(|m| m.lines.iter().any(|l| l.replace('#', "42") == line))
        .map(|m| m.id.as_str())
        .collect();
    assert!(same.len() > 2 && same.contains(&HYBRID), "{same:?}");
    let nearest = format!(", words 4, numbers 0, nearest {HYBRID} at 100 of 100");
    let plain = detail(over_a_scene(
        &lost(as_drawn(HELMET, "Helmet", false)),
        1440,
        &[],
    ));
    assert!(plain.ends_with(&nearest), "{plain}");
    let alt = detail(over_a_scene(
        &lost(as_drawn(HELMET, "Helmet", true)),
        1440,
        &[],
    ));
    assert!(alt.ends_with(&format!("{nearest}, Alt form")), "{alt}");

    // No word and no number of the tooltip is in any of it.
    let mut odd = as_drawn(HELMET, "Helmet", true);
    odd.lines.push("Qworvex 7731 zintle 88".to_string());
    let said = detail(over_a_scene(&odd, 1440, &[]));
    for private in [
        "Qworvex", "7731", "zintle", "88", "Grim", "Visor", "Cryptic", "267",
    ] {
        assert!(!said.contains(private), "{private}: {said}");
    }
}

#[test]
fn a_read_says_when_it_left_out_the_scenes_text() {
    let item = parse(HELMET);
    let any = StepChange::default();
    let left_out = |tip: &Tip, scene: &[(i32, &str)], step: StepChange| {
        let read = one(over_a_scene(tip, 1440, scene));
        let judged = judge_step(&read, &item, step);
        let detailed = classify_step_detailed(&read, &item, step);
        assert_eq!((judged.kind, judged.detail), detailed);
        judged.left_out
    };
    let tip = tooltip(HELMET, false);
    for (scene, want) in [
        (&[][..], false),
        (&[GOLD], true),
        (&[ICON], true),
        // Refused with it: nothing was left out.
        (&[(24, GOLD.1)], false),
        // An interface string is no text of the scene.
        (&[(24, "Alt Inspect")], false),
    ] {
        assert_eq!(left_out(&tip, scene, any), want, "{scene:?}");
    }
    // The near text beside a held modifier too few is kept, and refused; the
    // far one is left out of a refused read too.
    let less = tooltip(&HELMET.replace(DEXTERITY, ""), false);
    assert!(!left_out(&less, &[ICON], any));
    let mut odd = tip.clone();
    odd.lines.push("zorb".to_string());
    assert!(left_out(&odd, &[GOLD], any));
    // No tooltip of the item, no text of its scene.
    assert!(!judge_step(&TooltipRead::NoTooltip, &item, any).left_out);
}

// ---------------------------------------------------------------------------
// The reveal window's options (`tests/reveal.rs` holds the rest).

/// The first reveal seen in the game (2026-12-26): three options, on the
/// owner's Vaal Mitts by the owner's word. Each option's text is the data's
/// own with the value the window showed, and each settles on one tier, the
/// exclusive modifier among them.
#[test]
fn the_first_seen_options_get_their_tiers() {
    let gloves = ch_data::class_data(&ItemClass::Gloves).unwrap();
    let mitts = parse(
        "Item Class: Gloves\nRarity: Rare\nGale Snare\nVaal Mitts\n--------\n\
         Item Level: 81\n--------\n{ Unrevealed Desecrated Suffix Modifier }\n",
    );
    let pool = RevealPool::of(&mitts).expect("gloves that wait for their reveal");
    for (id, value, tier, of) in [
        ("desecrated-suffix-to-strength-and-intelligence", 12, 1, 1),
        ("suffix-to-dexterity", 30, 3, 9),
        ("suffix-increased-attack-speed", 10, 3, 4),
    ] {
        let words = &gloves.find_mod(id).expect("the modifier").lines;
        let shown: Vec<String> = words
            .iter()
            .map(|l| l.replace('#', &value.to_string()))
            .collect();
        let read = pool.read(&OptionBox::from_text(&shown));
        let OptionRead::Settled(offer) = &read else {
            panic!("{id}: {read:?}");
        };
        assert_eq!((offer.mod_id.as_str(), offer.tier, offer.of), (id, tier, of));
        assert_eq!(offer.values, [f64::from(value)]);
    }
}
