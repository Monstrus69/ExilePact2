//! The reveal window's options, from plain text: each option matched to the
//! modifier and tier it offers on the item that waits for its reveal, and
//! the item revealing it would leave; and, with no item known, the tiers the
//! options' own text allows. No image and no transcribed game text: the
//! option texts are built from the data's own templates and ranges.

mod common;

use std::collections::BTreeSet;
use std::slice::from_ref;

use ch_engine::ch_data::{self, ClassData, DataMod, JoinResult, Kind, Section, Tier};
use ch_engine::ch_item::{Item, ItemClass, ModKind};
use ch_watch::{
    read_without_item, tiers_without_item, why_unread_without_item, Fit, Home, LooseRead, Offer,
    OptionBox, OptionRead, OptionSet, RevealPool, RevealRead, RevealWindow, SetTiers, TierOf,
    UnreadOption,
};
use common::{as_read, parse, ring, ring_text};
use qt_screen::PixelRect;

// ---------------------------------------------------------------------------
// Items and texts.

fn side_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Prefix => "Prefix",
        Kind::Suffix => "Suffix",
    }
}

fn unrevealed_header(kind: Kind) -> String {
    format!("{{ Unrevealed Desecrated {} Modifier }}\n", side_word(kind))
}

/// A rare `base` at `item_level` whose one modifier is `modifier`.
fn item_text(class: &str, base: &str, item_level: u32, modifier: &str) -> String {
    format!(
        "Item Class: {class}\nRarity: Rare\nGale Snare\n{base}\n--------\n\
         Item Level: {item_level}\n--------\n{modifier}"
    )
}

/// The same with an unrevealed modifier on `kind`'s side.
fn waiting(class: &str, base: &str, item_level: u32, kind: Kind) -> Item {
    let item = parse(&item_text(
        class,
        base,
        item_level,
        &unrevealed_header(kind),
    ));
    assert!(item.has_unrevealed(), "{class} {base}");
    item
}

fn pool(item: &Item) -> RevealPool {
    RevealPool::of(item).expect("an item that waits for its reveal")
}

fn read(pool: &RevealPool, lines: &[&str]) -> OptionRead {
    pool.read(&OptionBox::from_text(lines))
}

fn number(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// The modifier's lines with `values` in place of its `#`s, each followed by
/// its tier's range when `ranges` gives them.
fn lines_with(m: &DataMod, values: &[f64], ranges: Option<&[[f64; 2]]>) -> Vec<String> {
    let mut n = 0;
    m.lines
        .iter()
        .map(|template| {
            let mut out = String::new();
            for (k, part) in template.split('#').enumerate() {
                if k > 0 {
                    out.push_str(&number(values[n]));
                    if let Some([a, b]) = ranges.map(|r| r[n]).filter(|[a, b]| a != b) {
                        out.push_str(&format!("({}-{})", number(a), number(b)));
                    }
                    n += 1;
                }
                out.push_str(part);
            }
            out
        })
        .collect()
}

/// How the copy of a revealed modifier writes it: the word `Desecrated` in
/// the header whichever section it is from.
fn revealed_text(m: &DataMod, t: &Tier, values: &[f64]) -> String {
    format!(
        "{{ Desecrated {} Modifier \"{}\" (Tier: {}) }}\n{}\n",
        side_word(m.kind),
        t.name,
        t.tier,
        lines_with(m, values, Some(&t.values)).join("\n")
    )
}

/// The worst and the best roll of a tier.
fn ends(t: &Tier) -> [Vec<f64>; 2] {
    [0, 1].map(|end| t.values.iter().map(|r| r[end]).collect())
}

fn settled(read: OptionRead) -> Offer {
    match read {
        OptionRead::Settled(offer) => offer,
        other => panic!("not settled: {other:?}"),
    }
}

fn tiers(read: &OptionRead) -> Vec<(&str, u32, u32)> {
    read.offers()
        .iter()
        .map(|o| (o.mod_id.as_str(), o.tier, o.of))
        .collect()
}

/// Every class with each of its variants' first base.
fn bases() -> Vec<(&'static ClassData, ItemClass, String, String)> {
    let mut out = Vec::new();
    for class in ItemClass::ALL {
        let data = ch_data::class_data(&class).expect("the class's data");
        let variants: BTreeSet<&str> = data.bases.iter().map(|b| b.variant.as_str()).collect();
        for variant in variants {
            let base = data.bases.iter().find(|b| b.variant == variant).unwrap();
            out.push((data, class.clone(), variant.to_string(), base.name.clone()));
        }
    }
    out
}

/// The modifiers a reveal on `kind`'s side of the variant may offer.
fn offered<'a>(
    data: &'a ClassData,
    variant: &'a str,
    kind: Kind,
) -> impl Iterator<Item = &'a DataMod> {
    data.mods.iter().filter(move |m| {
        m.kind == kind && m.section != Section::Essence && !m.tiers_on(variant).is_empty()
    })
}

// ---------------------------------------------------------------------------
// The read types.

#[test]
fn an_option_keeps_its_place_and_prints_no_text() {
    let mut option = OptionBox::from_text(&["+33% to Lightning Resistance"]);
    option.rect = PixelRect::new(10, 20, 300, 60);
    let shown = RevealRead::Options(RevealWindow {
        set: OptionSet {
            options: vec![option.clone()],
            complete: false,
        },
        rows: vec![None],
        panel: PixelRect::new(0, 0, 400, 80),
        keep_clear: Vec::new(),
    });
    assert!(!format!("{shown:?}").contains("Lightning"));
    let RevealRead::Options(window) = &shown else {
        unreachable!()
    };
    assert_eq!(window.set.options, [option]);
    assert_ne!(shown, RevealRead::There);
}

#[test]
fn only_an_item_that_waits_for_one_reveal_has_a_pool() {
    let one = ring("04-desecrated");
    assert!(RevealPool::of(&one).is_some());
    // Nothing to reveal, before the desecration and after the reveal.
    assert!(RevealPool::of(&ring("03-whittle-cold")).is_none());
    assert!(RevealPool::of(&ring("05-revealed-lightning")).is_none());
    // Two to reveal: which one the window is about cannot be told.
    let mut two = one.clone();
    let unrevealed = two.modifiers.iter().find(|m| m.unrevealed).cloned();
    two.modifiers.push(unrevealed.unwrap());
    assert!(RevealPool::of(&two).is_none());
    // A side the text does not give, and a base the data does not hold.
    let mut sideless = one.clone();
    for m in sideless.modifiers.iter_mut().filter(|m| m.unrevealed) {
        m.kind = ModKind::Unknown;
    }
    assert!(RevealPool::of(&sideless).is_none());
    let mut baseless = one;
    baseless.base_type = Some("No Such Ring".to_string());
    assert!(RevealPool::of(&baseless).is_none());
}

// ---------------------------------------------------------------------------
// An option's text to its modifier and tier.

#[test]
fn an_option_names_its_modifier_and_tier() {
    let pool = pool(&ring("04-desecrated"));
    let rings = ch_data::class_data(&ItemClass::Rings).unwrap();
    let count = |id: &str| rings.mod_tiers(id, "all").unwrap().len() as u32;

    let lightning = settled(read(&pool, &["+33% to Lightning Resistance"]));
    assert_eq!(lightning.mod_id, "suffix-to-lightning-resistance");
    assert_eq!(lightning.tier, 3);
    assert_eq!(lightning.of, count("suffix-to-lightning-resistance"));
    assert!(lightning.of > 3);
    assert_eq!(lightning.values, [33.0]);

    // An exclusive modifier has one tier, and says so.
    let both = settled(read(&pool, &["+14% to Lightning and Chaos Resistances"]));
    assert_eq!(
        both.mod_id,
        "desecrated-suffix-to-lightning-and-chaos-resistances"
    );
    assert_eq!((both.tier, both.of), (1, 1));
}

/// Every modifier a reveal can offer, on every variant of every class, at
/// both ends of every tier: the read holds that modifier at that tier, and
/// nothing but modifiers with the same words whose tiers hold the values.
#[test]
fn every_offer_of_every_pool_reads_as_itself() {
    let mut texts = 0;
    let mut spans = 0;
    for (data, class, variant, base) in bases() {
        for kind in [Kind::Prefix, Kind::Suffix] {
            let pool = pool(&waiting(class.as_str(), &base, 82, kind));
            for m in offered(data, &variant, kind) {
                let all = m.tiers_on(&variant);
                for t in all {
                    for values in ends(t) {
                        let text = lines_with(m, &values, None);
                        let lines: Vec<&str> = text.iter().map(String::as_str).collect();
                        let got = read(&pool, &lines);
                        let own = Offer {
                            mod_id: m.id.clone(),
                            tier: t.tier,
                            of: all.len() as u32,
                            values: values.clone(),
                        };
                        assert!(
                            got.offers().contains(&own),
                            "{class:?} {variant} {own:?}: {got:?}"
                        );
                        for o in got.offers() {
                            let other = data.find_mod(&o.mod_id).unwrap();
                            assert!(ch_data::same_lines(&other.lines, &m.lines), "{o:?} {own:?}");
                        }
                        texts += 1;
                        spans += usize::from(matches!(got, OptionRead::Span(_)));
                    }
                }
            }
        }
    }
    // The sweep did look at something, and most of it settles.
    assert!(texts > 5000, "{texts}");
    assert!(spans > 0 && spans * 10 < texts, "{spans} of {texts}");
}

/// The body armour hybrid `#% increased Evasion Rating` with `+# to maximum
/// Life`, whose two lines are also two plain prefixes.
#[test]
fn a_two_line_option_is_one_modifier() {
    let armours = ch_data::class_data(&ItemClass::BodyArmours).unwrap();
    let base = armours.bases.iter().find(|b| b.variant == "dex").unwrap();
    let hybrid = offered(armours, "dex", Kind::Prefix)
        .find(|m| m.lines == ["#% increased Evasion Rating", "+# to maximum Life"])
        .expect("the hybrid");
    let t = &hybrid.tiers_on("dex")[0];
    let values = ends(t)[1].clone();
    assert_ne!(values[0], values[1]);
    let text = lines_with(hybrid, &values, None);
    let pool = pool(&waiting("Body Armours", &base.name, 82, Kind::Prefix));

    let shown = settled(read(&pool, &[&text[0], &text[1]]));
    assert_eq!((shown.mod_id.as_str(), shown.tier), (hybrid.id.as_str(), 1));
    assert_eq!(shown.values, values);
    // The other way round: the same modifier, each value still its line's.
    assert_eq!(settled(read(&pool, &[&text[1], &text[0]])), shown);
    // Control: a line alone is not the hybrid.
    for line in &text {
        let alone = read(&pool, &[line]);
        assert!(
            alone.offers().iter().all(|o| o.mod_id != hybrid.id),
            "{alone:?}"
        );
    }
}

#[test]
fn a_wrapped_option_reads_as_one_line() {
    let rings = pool(&ring("04-desecrated"));
    let long = "+14% to Lightning and Chaos Resistances";
    let whole = read(&rings, &[long]);
    settled(whole.clone());
    let words: Vec<&str> = long.split(' ').collect();
    for at in 1..words.len() {
        let (head, tail) = (words[..at].join(" "), words[at..].join(" "));
        assert_eq!(read(&rings, &[&head, &tail]), whole, "{at}");
    }
    // A two-line modifier whose first line wraps shows as three lines.
    let armours = ch_data::class_data(&ItemClass::BodyArmours).unwrap();
    let base = armours.bases.iter().find(|b| b.variant == "dex").unwrap();
    let armour = pool(&waiting("Body Armours", &base.name, 82, Kind::Prefix));
    let hybrid = offered(armours, "dex", Kind::Prefix)
        .find(|m| m.lines == ["#% increased Evasion Rating", "+# to maximum Life"])
        .unwrap();
    let text = lines_with(hybrid, &ends(&hybrid.tiers_on("dex")[0])[0], None);
    let (head, tail) = text[0].rsplit_once(' ').unwrap();
    assert_eq!(
        settled(read(&armour, &[head, tail, &text[1]])),
        settled(read(&armour, &[&text[0], &text[1]]))
    );
}

/// Small caps come back from OCR in upper case (measured on tooltips).
#[test]
fn an_option_reads_in_either_letter_case() {
    let pool = pool(&ring("04-desecrated"));
    for text in [
        "+33% to Lightning Resistance",
        "+14% to Lightning and Chaos Resistances",
        "+12 to Strength and Intelligence",
        "Recover 3% of maximum Life on Kill",
    ] {
        let shown = read(&pool, &[text]);
        settled(shown.clone());
        assert_eq!(read(&pool, &[&text.to_uppercase()]), shown, "{text}");
        assert_eq!(read(&pool, &[&text.to_lowercase()]), shown, "{text}");
    }
    // The confusions the tooltip's lines are read through count here too.
    assert_eq!(
        read(&pool, &["+3l% TO L1GHTNING RESISTANCE."]),
        read(&pool, &["+31% to Lightning Resistance"])
    );
}

#[test]
fn an_ordinary_modifier_offered_is_read() {
    let pool = pool(&ring("04-desecrated"));
    let rings = ch_data::class_data(&ItemClass::Rings).unwrap();
    for (text, id) in [
        ("+30 to Dexterity", "suffix-to-dexterity"),
        ("+33% to Fire Resistance", "suffix-to-fire-resistance"),
    ] {
        let offer = settled(read(&pool, &[text]));
        assert_eq!(offer.mod_id, id);
        assert_eq!(rings.find_mod(id).unwrap().section, Section::Normal);
        assert!(offer.of > 1, "{offer:?}");
    }
}

/// An offer's tier is counted among all the modifier's tiers on the variant,
/// and one above the item's level is read like any other.
#[test]
fn a_tier_above_the_item_level_is_read() {
    const ID: &str = "suffix-to-lightning-resistance";
    let rings = ch_data::class_data(&ItemClass::Rings).unwrap();
    let all = rings.mod_tiers(ID, "all").unwrap();
    let best = &all[0];
    let low = pool(&waiting("Rings", "Amethyst Ring", 20, Kind::Suffix));
    assert!(best.ilvl > 20);
    let text = lines_with(rings.find_mod(ID).unwrap(), &ends(best)[1], None);
    let offer = settled(read(&low, &[&text[0]]));
    assert_eq!((offer.mod_id.as_str(), offer.tier), (ID, 1));
    assert_eq!(offer.of, all.len() as u32);
    // An exclusive modifier too: its one tier is above the item's level.
    let own = settled(read(&low, &["+14% to Lightning and Chaos Resistances"]));
    assert_eq!((own.tier, own.of), (1, 1));
}

#[test]
fn overlapping_tiers_give_a_span() {
    const ID: &str = "prefix-adds-to-physical-damage-to-attacks";
    let pool = pool(&waiting("Gloves", "Vaal Mitts", 81, Kind::Prefix));
    // 12 to 22 lies in tier 1 (12-19, 22-32) and in tier 2 (10-15, 18-26).
    let span = read(&pool, &["Adds 12 to 22 Physical Damage to Attacks"]);
    assert!(matches!(span, OptionRead::Span(_)), "{span:?}");
    assert_eq!(tiers(&span), [(ID, 1, 9), (ID, 2, 9)]);
    // Control: 19 to 32 is tier 1's alone.
    let one = settled(read(&pool, &["Adds 19 to 32 Physical Damage to Attacks"]));
    assert_eq!((one.tier, one.of), (1, 9));
}

#[test]
fn a_garbled_option_is_unread() {
    let pool = pool(&ring("04-desecrated"));
    for text in [
        "",
        " ",
        "~ ;: --",
        "x7 Qv zzr lkm",
        // Every other letter lost.
        "+33% t Lgtnn Rssac",
        // The number lost, doubled, or outside every tier the game has.
        "% to Lightning Resistance",
        "+33 33% to Lightning Resistance",
        "+933% to Lightning Resistance",
        // A line of another option read into this one.
        "+33% to Lightning Resistance +30 to Dexterity",
        // Words of no modifier in the data.
        "+33% to Moonlight Resistance and Glory",
    ] {
        assert_eq!(read(&pool, &[text]), OptionRead::Unread, "{text:?}");
    }
    // Control: one wrong letter is still that modifier.
    let near = settled(read(&pool, &["+33% to Lightnjng Resistance"]));
    assert_eq!(near.mod_id, "suffix-to-lightning-resistance");
}

/// An unread option says why, so a log can tell a text that could not be read
/// from one the data does not hold, and an option that is read says nothing.
#[test]
fn an_unread_option_says_why() {
    let pool = pool(&ring("04-desecrated"));
    let why = |lines: &[&str]| pool.why_unread(&OptionBox::from_text(lines));
    let none: &[&str] = &[];
    for (lines, reason) in [
        (none, UnreadOption::NoText),
        (&["~ ;: --"], UnreadOption::NoText),
        (&["x7 Qv zzr lkm"], UnreadOption::Garbled),
        // Words the data uses, in a text of no modifier.
        (
            &["+33% to Strength while Life Regeneration"],
            UnreadOption::NotInData,
        ),
        // The `Lightning` in it lost.
        (
            &["+13% to Fire and Resistances"],
            UnreadOption::NotWordForWord,
        ),
        (
            &["+933% to Lightning Resistance"],
            UnreadOption::RollNotInData,
        ),
    ] {
        assert_eq!(why(lines), Some(reason), "{lines:?}");
        assert_eq!(read(&pool, lines), OptionRead::Unread, "{lines:?}");
    }
    assert_eq!(why(&["+33% to Lightning Resistance"]), None);
    // Clear, but not this item's.
    assert_eq!(read(&pool, &["+95 to maximum Mana"]), OptionRead::NoFit);
    assert_eq!(why(&["+95 to maximum Mana"]), None);
}

/// Two modifiers whose words differ in one, and an OCR text as near the one
/// as the other: neither is taken, whatever the values say.
#[test]
fn an_option_between_two_modifiers_is_unread() {
    let rings = ch_data::class_data(&ItemClass::Rings).unwrap();
    let cold = "Adds 5 to 9 Cold Damage to Attacks";
    let fire = "Adds 5 to 9 Fire Damage to Attacks";
    let pool = pool(&waiting("Rings", "Amethyst Ring", 82, Kind::Prefix));
    let ids: BTreeSet<String> = [cold, fire]
        .iter()
        .flat_map(|t| read(&pool, &[t]).offers().to_vec())
        .map(|o| o.mod_id)
        .collect();
    assert_eq!(ids.len(), 2, "{ids:?}");
    assert!(ids.iter().all(|id| rings.find_mod(id).is_some()));
    let between = OptionBox::from_text(&["Adds 5 to 9 xxxx Damage to Attacks"]);
    assert_eq!(pool.read(&between), OptionRead::Unread);
    assert_eq!(
        pool.why_unread(&between),
        Some(UnreadOption::NotWordForWord)
    );
}

/// A word OCR loses must not turn one modifier into another: `to Fire and
/// Resistances` is not Fire Resistance. The one loss the text cannot show is
/// one that leaves another modifier's exact words; the option's picture shows
/// it (`tests/reveal_window.rs`). A wrong letter in a word never does so
/// either, and seldom costs the read.
#[test]
fn a_lost_word_never_makes_another_modifier() {
    let rings = ch_data::class_data(&ItemClass::Rings).unwrap();
    let pool = pool(&waiting("Rings", "Amethyst Ring", 82, Kind::Suffix));
    let texts: BTreeSet<String> = ItemClass::ALL
        .iter()
        .flat_map(|class| &ch_data::class_data(class).unwrap().mods)
        .map(|m| m.lines.join(" "))
        .collect();
    let (mut lost, mut misread) = (0, 0);
    let mut unread = Vec::new();
    for m in offered(rings, "all", Kind::Suffix) {
        let values = ends(&m.tiers_on("all")[0])[0].clone();
        let shown = lines_with(m, &values, None).join(" ");
        let words: Vec<&str> = shown.split(' ').collect();
        let template = m.lines.join(" ");
        for at in 0..words.len() {
            let mut rest = words.clone();
            let mut rest_of_template: Vec<&str> = template.split(' ').collect();
            rest.remove(at);
            rest_of_template.remove(at);
            let got = read(&pool, &[&rest.join(" ")]);
            let others = got.offers().iter().filter(|o| o.mod_id != m.id).count();
            assert!(
                others == 0 || texts.contains(&rest_of_template.join(" ")),
                "{rest:?}: {got:?}"
            );
            lost += 1;

            let mut letters: Vec<char> = words[at].chars().collect();
            if letters.len() < 4 || letters.iter().any(char::is_ascii_digit) {
                continue;
            }
            let middle = letters.len() / 2;
            letters[middle] = 'x';
            let wrong: String = letters.into_iter().collect();
            let mut near = words.clone();
            near[at] = &wrong;
            let got = read(&pool, &[&near.join(" ")]);
            assert!(
                got.offers().iter().all(|o| o.mod_id == m.id),
                "{near:?}: {got:?}"
            );
            misread += 1;
            if got.offers().is_empty() {
                unread.push(near.join(" "));
            }
        }
    }
    assert!(lost > 100 && misread > 100, "{lost} {misread}");
    assert!(unread.len() * 50 <= misread, "{unread:?}");
    // The example above, by name.
    assert_eq!(
        read(&pool, &["+13% to Fire and Resistances"]),
        OptionRead::Unread
    );
}

#[test]
fn an_option_outside_the_pool_is_no_fit() {
    let data = ch_data::class_data(&ItemClass::Gloves).unwrap();
    let words = |text: &str| data.mods.iter().any(|m| m.lines == [text]);
    let suffixes = pool(&waiting("Gloves", "Vaal Mitts", 81, Kind::Suffix));
    // The gloves' other side.
    assert!(words("+# to maximum Life") && words("#% increased Armour"));
    // Another class's modifiers: a ring's exclusive one, an amulet's.
    assert!(!words("Recover #% of maximum Life on Kill"));
    assert!(!words("+# to Level of all Minion Skills"));
    for text in [
        "+107 to maximum Life",
        "95% increased Armour",
        "Recover 3% of maximum Life on Kill",
        "+2 to Level of all Minion Skills",
        // One wrong letter leaves it clear.
        "Recover 3% of maximum Lifc on Kill",
    ] {
        assert_eq!(read(&suffixes, &[text]), OptionRead::NoFit, "{text:?}");
    }
    // Another variant's: Vaal Mitts take Armour, not Evasion.
    let prefixes = pool(&waiting("Gloves", "Vaal Mitts", 81, Kind::Prefix));
    settled(read(&prefixes, &["95% increased Armour"]));
    assert_eq!(
        read(&prefixes, &["95% increased Evasion Rating"]),
        OptionRead::NoFit
    );
    // The right words at a roll only another class has.
    let life = settled(read(&prefixes, &["+107 to maximum Life"]));
    assert_eq!(life.mod_id, "prefix-to-maximum-life");
    assert_eq!(
        read(&prefixes, &["+200 to maximum Life"]),
        OptionRead::NoFit
    );
    // Control: the same side and class.
    settled(read(&suffixes, &["+30 to Dexterity"]));
}

/// Eight texts are an ordinary modifier's and an exclusive one's of the same
/// side. The option shows neither name nor section, so it reads as the one
/// `ch_data::join` takes for a revealed modifier with those lines, and as a
/// span where the join needs the name the grab will show.
#[test]
fn a_text_in_both_sections_reads_as_the_grab_joins_it() {
    let mut shared = BTreeSet::new();
    let (mut one, mut both) = (0, 0);
    for (data, class, variant, base) in bases() {
        for kind in [Kind::Prefix, Kind::Suffix] {
            let item = waiting(class.as_str(), &base, 82, kind);
            let pool = pool(&item);
            let mods: Vec<&DataMod> = offered(data, &variant, kind).collect();
            for m in &mods {
                let twin = mods
                    .iter()
                    .any(|o| o.id != m.id && ch_data::same_lines(&o.lines, &m.lines));
                if !twin {
                    continue;
                }
                shared.insert((
                    class.as_str().to_string(),
                    m.lines.join("\n").to_lowercase(),
                ));
                for t in m.tiers_on(&variant) {
                    let [low, high] = ends(t);
                    let middle: Vec<f64> = low
                        .iter()
                        .zip(&high)
                        .map(|(a, b)| ((a + b) / 2.0).floor())
                        .collect();
                    for values in [low, middle, high] {
                        let text = lines_with(m, &values, None);
                        let lines: Vec<&str> = text.iter().map(String::as_str).collect();
                        let got = read(&pool, &lines);

                        // What the grab after the reveal joins, by its name.
                        let grabbed = parse(&item_text(
                            class.as_str(),
                            &base,
                            82,
                            &revealed_text(m, t, &values),
                        ));
                        let joined = ch_data::join(&grabbed);
                        let named = joined.mods[0].matched().expect("the grab joins");
                        assert_eq!((&named.mod_id, named.tier), (&m.id, t.tier));
                        assert!(
                            got.offers()
                                .iter()
                                .any(|o| (&o.mod_id, o.tier) == (&named.mod_id, named.tier)),
                            "{class:?} {named:?}: {got:?}"
                        );

                        // What the join takes with no name to go by.
                        let mut nameless = grabbed.modifiers[0].clone();
                        nameless.affix_name = None;
                        match ch_data::join_one(data, &variant, kind, &nameless) {
                            JoinResult::Matched(found) => {
                                let offer = settled(got);
                                assert_eq!((offer.mod_id, offer.tier), (found.mod_id, found.tier));
                                one += 1;
                            }
                            _ => {
                                assert!(matches!(got, OptionRead::Span(_)), "{got:?}");
                                both += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(shared.len(), 8, "{shared:?}");
    assert!(one > 0 && both > 0, "{one} {both}");
}

// ---------------------------------------------------------------------------
// The item a reveal would leave.

fn assert_built_as_grabbed(pool: &RevealPool, offer: &Offer, grabbed: &Item) {
    let built = pool.revealed(offer).expect("an offer of this pool");
    assert_eq!(ch_data::join(&built), ch_data::join(grabbed));
    assert_eq!(as_read(built), as_read(grabbed.clone()));
}

#[test]
fn the_built_item_equals_the_grabbed_one() {
    // The whittled ring: grabbed with its suffix unrevealed, and after the
    // reveal of an ordinary modifier, which its copy marks desecrated.
    let before = ring("04-desecrated");
    let rings = pool(&before);
    let grabbed = ring("05-revealed-lightning");
    let offer = settled(read(&rings, &["+33% to Lightning Resistance"]));
    assert_built_as_grabbed(&rings, &offer, &grabbed);
    let built = rings.revealed(&offer).unwrap();
    let revealed = built.modifiers.last().unwrap();
    assert!(revealed.desecrated && !revealed.unrevealed);
    assert!(!built.has_unrevealed());
    // The other modifiers are the grab's own, their ranges included.
    let others = before.modifiers.len() - 1;
    assert_eq!(built.modifiers[..others], before.modifiers[..others]);

    // An exclusive one on the same ring.
    let text = ring_text("04-desecrated");
    let data = ch_data::class_data(&ItemClass::Rings).unwrap();
    let both = data
        .find_mod("desecrated-suffix-to-lightning-and-chaos-resistances")
        .unwrap();
    let grabbed = parse(&text.replace(
        unrevealed_header(Kind::Suffix).trim_end(),
        revealed_text(both, &both.tiers_on("all")[0], &[14.0]).trim_end(),
    ));
    assert!(!grabbed.has_unrevealed());
    let offer = settled(read(&rings, &["+14% to Lightning and Chaos Resistances"]));
    assert_built_as_grabbed(&rings, &offer, &grabbed);

    // An offer that is not this item's builds nothing.
    let foreign = Offer {
        mod_id: "prefix-to-maximum-life".to_string(),
        ..offer
    };
    assert!(rings.revealed(&foreign).is_none());
}

/// The same for every modifier a reveal can offer at the best and worst roll
/// of its best and worst tier, on every variant.
#[test]
fn every_built_item_equals_its_grab() {
    let mut built = 0;
    for (data, class, variant, base) in bases() {
        for kind in [Kind::Prefix, Kind::Suffix] {
            let pool = pool(&waiting(class.as_str(), &base, 82, kind));
            for m in offered(data, &variant, kind) {
                let all = m.tiers_on(&variant);
                for (t, values) in [
                    (&all[0], ends(&all[0])[1].clone()),
                    (&all[all.len() - 1], ends(&all[all.len() - 1])[0].clone()),
                ] {
                    let grabbed = parse(&item_text(
                        class.as_str(),
                        &base,
                        82,
                        &revealed_text(m, t, &values),
                    ));
                    let text = lines_with(m, &values, None);
                    let lines: Vec<&str> = text.iter().map(String::as_str).collect();
                    let got = read(&pool, &lines);
                    let offer = got
                        .offers()
                        .iter()
                        .find(|o| (&o.mod_id, o.tier) == (&m.id, t.tier))
                        .unwrap_or_else(|| panic!("{class:?} {}: {got:?}", m.id));
                    assert_built_as_grabbed(&pool, offer, &grabbed);
                    built += 1;
                }
            }
        }
    }
    assert!(built > 1000, "{built}");
}

// ---------------------------------------------------------------------------
// The tiers an option's own text allows, with no item known.

fn home(data: &'static ClassData, variant: &str, side: Kind) -> Home {
    let base = data.bases.iter().find(|b| b.variant == variant);
    Home {
        class: &data.class,
        variant: &base.expect("a base of the variant").variant,
        side,
    }
}

/// Every home with its pool of an item: the item's own, for comparison.
fn homes() -> Vec<(&'static ClassData, Home, RevealPool)> {
    bases()
        .into_iter()
        .flat_map(|(data, class, variant, base)| {
            [Kind::Prefix, Kind::Suffix].map(|side| {
                let pool = pool(&waiting(class.as_str(), &base, 82, side));
                (data, home(data, &variant, side), pool)
            })
        })
        .collect()
}

fn shown<S: AsRef<str>>(lines: &[S]) -> OptionBox {
    OptionBox::from_text(lines)
}

/// The option that shows `m` with `values`.
fn showing(m: &DataMod, values: &[f64]) -> OptionBox {
    shown(&lines_with(m, values, None))
}

/// What the read says the option may be in one home: modifier, tier and how
/// many tiers.
fn at_home<'a>(read: &'a LooseRead, home: &Home) -> Vec<(&'a str, u32, u32)> {
    let mut at: Vec<_> = read
        .fits()
        .iter()
        .filter(|f| f.home == *home)
        .map(|f| (f.mod_id, f.tier, f.of))
        .collect();
    at.sort_unstable();
    at
}

/// The same of a read on an item.
fn on_item(read: &OptionRead) -> Vec<(&str, u32, u32)> {
    let mut on = tiers(read);
    on.sort_unstable();
    on
}

fn tier_of((tier, of): (u32, u32)) -> TierOf {
    TierOf { tier, of }
}

/// Random numbers from a fixed seed, the same ones at every run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    /// One of `weights`, as often as it weighs.
    fn weighted(&mut self, weights: &[u32]) -> usize {
        let all: u32 = weights.iter().sum();
        let mut at = self.below(all as usize) as u32;
        weights
            .iter()
            .position(|w| {
                let here = at < *w;
                at = at.saturating_sub(*w);
                here
            })
            .expect("a weight above 0")
    }

    /// A roll of the tier, each value on a step as fine as its range's ends.
    fn roll(&mut self, t: &Tier) -> Vec<f64> {
        let whole = |v: f64| (v - v.round()).abs() < 1e-6;
        t.values
            .iter()
            .map(|range| {
                let (low, high) = ch_data::low_high(*range);
                let scale = [1.0, 10.0]
                    .into_iter()
                    .find(|s| whole(low * s) && whole(high * s))
                    .unwrap_or(100.0);
                let steps = ((high - low) * scale).round() as usize;
                ((low * scale).round() + self.below(steps + 1) as f64) / scale
            })
            .collect()
    }
}

/// Every modifier the data lets a reveal offer, in every home, at both ends of
/// every tier and in both line orders: the read holds that modifier at that tier in
/// that home, and there nothing but what the item's own pool says.
#[test]
fn every_offer_of_every_pool_is_among_its_texts_tiers() {
    let mut texts = 0;
    let mut elsewhere = 0;
    let homes = homes();
    assert_eq!(homes.len(), 112);
    for (data, home, pool) in &homes {
        for m in offered(data, home.variant, home.side) {
            let all = m.tiers_on(home.variant);
            for t in all {
                for values in ends(t) {
                    let mut lines = lines_with(m, &values, None);
                    let read = read_without_item(&shown(&lines));
                    lines.reverse();
                    let reversed = shown(&lines);
                    for (read, option) in [
                        (&read, showing(m, &values)),
                        (&read_without_item(&reversed), reversed),
                    ] {
                        let own = Fit {
                            home: *home,
                            mod_id: &m.id,
                            tier: t.tier,
                            of: all.len() as u32,
                        };
                        assert!(read.fits().contains(&own), "{own:?}: {read:?}");
                        let on = pool.read(&option);
                        assert_eq!(at_home(read, home), on_item(&on), "{own:?}");
                    }
                    // Alone it says no less: its own tier is among the answers.
                    let SetTiers::Tiers(alone) = tiers_without_item(from_ref(&read)) else {
                        panic!("{} {home:?}: no tier", m.id);
                    };
                    assert!(alone[0].contains(&tier_of((t.tier, all.len() as u32))));
                    texts += 1;
                    elsewhere += usize::from(read.fits().iter().any(|f| f.home != *home));
                }
            }
        }
    }
    // The sweep did look at something, and an item would have told more.
    assert!(texts > 5000, "{texts}");
    assert!(elsewhere > 1000, "{elsewhere} of {texts}");
}

/// Sets of three drawn from one home: the item's own home fits all of them,
/// whatever else does, so the tier each has is among its answers.
#[test]
fn the_items_own_tiers_are_always_among_the_answers() {
    let mut dice = Dice(20_261_229);
    let mut sets = 0;
    for (data, home, _) in homes() {
        let mods: Vec<&DataMod> = offered(data, home.variant, home.side).collect();
        assert!(mods.len() >= 3, "{home:?}");
        for _ in 0..40 {
            let mut left = mods.clone();
            let mut own = Vec::new();
            let mut reads = Vec::new();
            for _ in 0..3 {
                let m = left.swap_remove(dice.below(left.len()));
                let all = m.tiers_on(home.variant);
                let t = &all[dice.below(all.len())];
                own.push(tier_of((t.tier, all.len() as u32)));
                reads.push(read_without_item(&showing(m, &dice.roll(t))));
            }
            let SetTiers::Tiers(answers) = tiers_without_item(&reads) else {
                panic!("{home:?}: no tiers for {reads:?}");
            };
            assert_eq!(answers.len(), 3);
            for (own, answers) in own.iter().zip(&answers) {
                assert!(
                    answers.contains(own),
                    "{home:?}: {own:?} not in {answers:?}"
                );
                assert!(answers.windows(2).all(|two| two[0] < two[1]), "{answers:?}");
            }
            sets += 1;
        }
    }
    assert_eq!(sets, 112 * 40);
}

/// The reveals recorded on the owner's screenshots and in the live sessions,
/// by the data's ids and texts: every option has its one tier, but for the
/// belt, where boots could offer the same three.
#[test]
fn the_recorded_reveals_give_their_tiers() {
    type Set = [(&'static str, u32, &'static [(u32, u32)]); 3];
    let sets: [(ItemClass, &str, Set); 5] = [
        (
            ItemClass::Gloves,
            "str",
            [
                (
                    "desecrated-suffix-to-strength-and-intelligence",
                    1,
                    &[(1, 1)],
                ),
                ("suffix-to-dexterity", 3, &[(3, 9)]),
                ("suffix-increased-attack-speed", 3, &[(3, 4)]),
            ],
        ),
        (
            ItemClass::Gloves,
            "str_dex",
            [
                ("prefix-increased-armour-and-evasion-2", 6, &[(6, 6)]),
                ("prefix-to-maximum-mana", 6, &[(6, 9)]),
                ("prefix-adds-to-lightning-damage-to-attacks", 3, &[(3, 9)]),
            ],
        ),
        (
            ItemClass::Helmets,
            "str_dex",
            [
                ("prefix-increased-armour-and-evasion-3", 4, &[(4, 6)]),
                ("prefix-increased-armour-and-evasion-2", 3, &[(3, 6)]),
                ("prefix-increased-armour-and-evasion", 3, &[(3, 7)]),
            ],
        ),
        (
            ItemClass::Belts,
            "all",
            [
                (
                    "desecrated-suffix-reduced-ignite-duration-on-you",
                    1,
                    &[(1, 1)],
                ),
                ("suffix-life-regeneration-per-second", 3, &[(2, 8), (3, 9)]),
                ("suffix-to-strength", 8, &[(7, 8), (8, 9)]),
            ],
        ),
        (
            ItemClass::BodyArmours,
            "dex",
            [
                ("prefix-to-physical-thorns-damage", 7, &[(7, 7)]),
                ("prefix-increased-evasion-rating", 8, &[(8, 8)]),
                ("prefix-increased-evasion-rating-2", 2, &[(2, 6)]),
            ],
        ),
    ];
    let mut dice = Dice(7);
    for (class, variant, options) in sets {
        let data = ch_data::class_data(&class).unwrap();
        for _ in 0..20 {
            let mut reads = Vec::new();
            for (id, tier, _) in &options {
                let m = data.find_mod(id).unwrap_or_else(|| panic!("no {id}"));
                let all = m.tiers_on(variant);
                let t = all.iter().find(|t| t.tier == *tier).expect("the tier");
                reads.push(read_without_item(&showing(m, &dice.roll(t))));
            }
            let want: Vec<Vec<TierOf>> = options
                .iter()
                .map(|(_, _, answers)| answers.iter().copied().map(tier_of).collect())
                .collect();
            assert_eq!(
                tiers_without_item(&reads),
                SetTiers::Tiers(want),
                "{class:?} {variant}"
            );
        }
    }
}

/// `words` with a wrong letter in the middle of the word at `at`; `None` for
/// a word too short to know again, or a number.
fn misread(words: &[&str], at: usize) -> Option<String> {
    let mut letters: Vec<char> = words[at].chars().collect();
    if letters.len() < 4 || letters.iter().any(char::is_ascii_digit) {
        return None;
    }
    let middle = letters.len() / 2;
    letters[middle] = 'x';
    let wrong: String = letters.into_iter().collect();
    let mut near = words.to_vec();
    near[at] = &wrong;
    Some(near.join(" "))
}

/// Whether two modifiers show the same text, in either line order.
fn same_text(a: &DataMod, b: &DataMod) -> bool {
    let reversed: Vec<String> = b.lines.iter().rev().cloned().collect();
    ch_data::same_lines(&a.lines, &b.lines) || ch_data::same_lines(&a.lines, &reversed)
}

/// A word lost or misread never gives an option another text's tier, over
/// several classes: it is unread, or still the text it was, unless the words
/// left are exactly another modifier's, which only the option's picture shows
/// (`tests/reveal_window.rs`). In the item's own home the read then says what
/// the item's own pool does.
#[test]
fn a_lost_word_never_gives_another_texts_tier() {
    let texts: BTreeSet<String> = ItemClass::ALL
        .iter()
        .flat_map(|class| &ch_data::class_data(class).unwrap().mods)
        .map(|m| m.lines.join(" "))
        .collect();
    let (mut lost, mut wrong, mut unread) = (0, 0, 0);
    for (class, variant, side) in [
        (ItemClass::Rings, "all", Kind::Suffix),
        (ItemClass::Belts, "all", Kind::Suffix),
        (ItemClass::Gloves, "str_dex", Kind::Prefix),
        (ItemClass::BodyArmours, "dex", Kind::Prefix),
        (ItemClass::TwoHandMaces, "all", Kind::Suffix),
        (ItemClass::Wands, "all", Kind::Prefix),
    ] {
        let data = ch_data::class_data(&class).unwrap();
        let base = data.bases.iter().find(|b| b.variant == variant).unwrap();
        let pool = pool(&waiting(class.as_str(), &base.name, 82, side));
        let home = home(data, variant, side);
        for m in offered(data, variant, side) {
            let values = ends(&m.tiers_on(variant)[0])[0].clone();
            let text = lines_with(m, &values, None).join(" ");
            let words: Vec<&str> = text.split(' ').collect();
            let template = m.lines.join(" ");
            // Whether it is unread.
            let check = |garbled: &str, another: bool| -> bool {
                let option = shown(&[garbled]);
                let read = read_without_item(&option);
                for f in read.fits() {
                    let class = ch_data::class_data_by_name(f.home.class).unwrap();
                    let named = class.find_mod(f.mod_id).unwrap();
                    assert!(another || same_text(named, m), "{garbled:?}: {f:?}");
                }
                if read == LooseRead::Unread {
                    return true;
                }
                let on = pool.read(&option);
                assert_eq!(at_home(&read, &home), on_item(&on), "{garbled:?}");
                false
            };
            for at in 0..words.len() {
                let without = |text: &str| -> String {
                    let mut rest: Vec<&str> = text.split(' ').collect();
                    rest.remove(at);
                    rest.join(" ")
                };
                check(&without(&text), texts.contains(&without(&template)));
                lost += 1;
                if let Some(near) = misread(&words, at) {
                    unread += usize::from(check(&near, false));
                    wrong += 1;
                }
            }
        }
    }
    assert!(lost > 500 && wrong > 300, "{lost} {wrong}");
    // A wrong letter seldom costs the read.
    println!("{unread} of {wrong} options with a wrong letter are unread");
    assert!(unread * 10 <= wrong, "{unread} of {wrong}");
    // By name: the item's own pool's example, and one that lost `Attack` and
    // is then a letter or two from another class's text.
    for lost in [
        "+13% to Fire and Resistances",
        "Leech 9% of Physical Damage as Life",
    ] {
        let option = shown(&[lost]);
        assert_eq!(
            why_unread_without_item(&option),
            Some(UnreadOption::NotWordForWord),
            "{lost}"
        );
    }
}

/// Whatever item waits for the reveal: an option its own pool cannot read is
/// unread without the item too, and one that is read is, in every home, what
/// that home's pool says.
#[test]
fn a_read_is_never_less_strict_than_an_items_own_pool() {
    let homes = homes();
    // Between two texts, the nearer of them at a roll the other never has:
    // armour and evasion with mana, on helmets alone, and with life, on gloves
    // too. The gloves' pool cannot tell, so neither may this.
    let helmets = ch_data::class_data(&ItemClass::Helmets).unwrap();
    let mana = helmets
        .find_mod("prefix-increased-armour-and-evasion-3")
        .unwrap();
    let exact = lines_with(mana, &ends(&mana.tiers_on("str_dex")[0])[0], None).join(" ");
    let near = shown(&[exact.replace("Armour", "Armxur")]);
    assert_ne!(near, shown(&[&exact]));
    let cannot_tell = |home: &Home| {
        let (_, _, pool) = homes.iter().find(|(_, h, _)| h == home).unwrap();
        pool.read(&near) == OptionRead::Unread
    };
    let gloves = ch_data::class_data(&ItemClass::Gloves).unwrap();
    assert!(cannot_tell(&home(gloves, "str_dex", Kind::Prefix)));
    assert!(!cannot_tell(&home(helmets, "str_dex", Kind::Prefix)));
    assert_eq!(
        why_unread_without_item(&near),
        Some(UnreadOption::TwoModifiers)
    );
    // Control: without the wrong letter it is read.
    assert_eq!(why_unread_without_item(&shown(&[&exact])), None);

    // One wrong letter in a text of every so many homes.
    let (mut read_ones, mut named) = (0, 0);
    for (data, from, _) in homes.iter().step_by(19) {
        let m = offered(data, from.variant, from.side).next().unwrap();
        let text = lines_with(m, &ends(&m.tiers_on(from.variant)[0])[0], None).join(" ");
        let words: Vec<&str> = text.split(' ').collect();
        let near = (0..words.len()).find_map(|at| misread(&words, at));
        let option = shown(&[near.expect("a word of four letters")]);
        let read = read_without_item(&option);
        if read == LooseRead::Unread {
            continue;
        }
        read_ones += 1;
        for (_, home, pool) in &homes {
            let on = pool.read(&option);
            assert_ne!(on, OptionRead::Unread, "{} in {home:?}", m.id);
            assert_eq!(at_home(&read, home), on_item(&on), "{} in {home:?}", m.id);
            named += usize::from(!on.offers().is_empty());
        }
    }
    assert!(read_ones >= 4 && named > read_ones, "{read_ones} {named}");
}

/// One option's read is its own text's alone: equal for an equal text in
/// either letter case and however it wraps, and its values tell two offers of
/// one tier apart.
#[test]
fn an_equal_text_gives_an_equal_read() {
    let text = "+14% to Lightning and Chaos Resistances";
    let read = read_without_item(&shown(&[text]));
    assert_eq!(read, read_without_item(&shown(&[text])));
    assert_eq!(read, read_without_item(&shown(&[&text.to_uppercase()])));
    let (head, tail) = text.split_at(text.find(" Chaos").unwrap());
    assert_eq!(read, read_without_item(&shown(&[head, tail.trim_start()])));
    assert!(matches!(&read, LooseRead::Fits { values, .. } if values == &[14.0]));

    let [one, other] = [33, 34].map(|n| {
        let read = read_without_item(&shown(&[format!("+{n}% to Lightning Resistance")]));
        assert!(!read.fits().is_empty());
        read
    });
    assert_eq!(one.fits(), other.fits());
    assert_ne!(one, other);
}

#[test]
fn an_option_no_reveal_offers_is_unread() {
    let none: &[&str] = &[];
    for (lines, reason) in [
        (none, UnreadOption::NoText),
        (&["~ ;: --"], UnreadOption::NoText),
        (&["x7 Qv zzr lkm"], UnreadOption::Garbled),
        (
            &["+33% to Strength while Life Regeneration"],
            UnreadOption::NotInData,
        ),
        (
            &["+13% to Fire and Resistances"],
            UnreadOption::NotWordForWord,
        ),
        // A roll of no tier anywhere, and one number too many.
        (
            &["+933% to Lightning Resistance"],
            UnreadOption::RollNotInData,
        ),
        (
            &["+33 33% to Lightning Resistance"],
            UnreadOption::RollNotInData,
        ),
    ] {
        let option = shown(lines);
        assert_eq!(why_unread_without_item(&option), Some(reason), "{lines:?}");
        assert_eq!(read_without_item(&option), LooseRead::Unread, "{lines:?}");
    }
    // Clear on the ring too, but not its reveal's: read here, with no item to
    // hold it against.
    let mana = shown(&["+95 to maximum Mana"]);
    assert_eq!(pool(&ring("04-desecrated")).read(&mana), OptionRead::NoFit);
    assert_eq!(why_unread_without_item(&mana), None);

    // What only an essence adds, unless a reveal offers the same text at the
    // same roll somewhere.
    let mut alone = 0;
    for data in ItemClass::ALL.iter().filter_map(ch_data::class_data) {
        for m in data.mods.iter().filter(|m| m.section == Section::Essence) {
            for t in m.tiers.values().flatten() {
                let option = showing(m, &ends(t)[0]);
                let read = read_without_item(&option);
                for f in read.fits() {
                    let class = ch_data::class_data_by_name(f.home.class).unwrap();
                    let named = class.find_mod(f.mod_id).unwrap();
                    assert_ne!(named.section, Section::Essence, "{f:?}");
                    assert!(same_text(named, m), "{f:?}");
                }
                if read == LooseRead::Unread {
                    let why = why_unread_without_item(&option);
                    assert_eq!(why, Some(UnreadOption::EssenceOnly), "{}", m.id);
                    alone += 1;
                }
            }
        }
    }
    assert!(alone > 10, "{alone}");
}

/// The belt of the recorded reveals, whose texts boots share.
fn belt_reads() -> [LooseRead; 3] {
    let belts = ch_data::class_data(&ItemClass::Belts).unwrap();
    [
        ("desecrated-suffix-reduced-ignite-duration-on-you", 1),
        ("suffix-life-regeneration-per-second", 3),
        ("suffix-to-strength", 8),
    ]
    .map(|(id, tier)| {
        let m = belts.find_mod(id).unwrap();
        let t = m.tiers_on("all").iter().find(|t| t.tier == tier).unwrap();
        read_without_item(&showing(m, &ends(t)[1]))
    })
}

#[test]
fn options_of_no_common_item_have_no_tier() {
    let [life, dexterity] =
        ["+107 to maximum Life", "+30 to Dexterity"].map(|t| read_without_item(&shown(&[t])));
    let given = |reads: &[LooseRead]| match tiers_without_item(reads) {
        SetTiers::Tiers(tiers) => tiers.iter().map(Vec::len).collect::<Vec<_>>(),
        other => panic!("no tiers: {other:?}"),
    };
    // Each is offered in many homes, one as a prefix and the other as a
    // suffix.
    assert!(given(from_ref(&life))[0] > 0 && given(from_ref(&dexterity))[0] > 0);
    let both = [life.clone(), dexterity];
    assert_eq!(tiers_without_item(&both), SetTiers::NoCommonItem);
    // Nor with an unread one beside them, or two that go together.
    let beside = [&both[..], &[LooseRead::Unread]].concat();
    assert_eq!(tiers_without_item(&beside), SetTiers::NoCommonItem);
    let belt = belt_reads();
    assert_eq!(given(&belt), [1, 2, 2]);
    let one_wrong = [belt[1].clone(), belt[2].clone(), life];
    assert_eq!(tiers_without_item(&one_wrong), SetTiers::NoCommonItem);

    // No option read is another case.
    for reads in [&[][..], &[LooseRead::Unread, LooseRead::Unread]] {
        assert_eq!(tiers_without_item(reads), SetTiers::NoneRead);
    }
}

#[test]
fn an_unread_option_narrows_nothing() {
    let reads = belt_reads();
    let tiers = |reads: &[LooseRead]| match tiers_without_item(reads) {
        SetTiers::Tiers(tiers) => tiers,
        other => panic!("no tiers: {other:?}"),
    };
    for k in 0..reads.len() {
        let mut with = reads.to_vec();
        with[k] = LooseRead::Unread;
        let mut without = reads.to_vec();
        without.remove(k);
        let mut want = tiers(&without);
        want.insert(k, Vec::new());
        assert_eq!(tiers(&with), want, "{k}");
    }
    let alone = [LooseRead::Unread, LooseRead::Unread, reads[2].clone()];
    assert_eq!(tiers(&alone)[2], tiers(&reads[2..])[0]);
    // Control: the options read do narrow each other. Alone the second could be
    // any of more tiers.
    assert!(tiers(&reads[1..2])[0].len() > tiers(&reads)[1].len());
}

/// How often the options alone leave one tier: over sets of three different
/// modifiers of every home, each drawn by its weight and its tier by the
/// tier's, 40 sets a home, once with ordinary ones alone and once with one
/// desecrated modifier among them. A tier with no weight in the data counts 1,
/// so a page without weights is drawn evenly. That a reveal draws its options
/// so is an assumption: the shares say how the texts overlap, not how often a
/// player will see two tiers.
#[test]
fn most_options_of_a_set_have_one_tier() {
    let mut dice = Dice(20_261_229);
    let weigh = |t: &Tier| t.weight.unwrap_or(1).max(1);
    let homes = homes();
    for (desecrated, floor) in [(0, 0.70), (1, 0.80)] {
        // How many options have one answer, two, and more.
        let mut answers = [0_usize; 3];
        let mut without = 0;
        for (data, home, _) in &homes {
            let of = |section: Section| -> Vec<&DataMod> {
                offered(data, home.variant, home.side)
                    .filter(|m| m.section == section)
                    .collect()
            };
            let (ordinary, exclusive) = (of(Section::Normal), of(Section::Desecrated));
            if exclusive.len() < desecrated || ordinary.len() < 3 - desecrated {
                without += 1;
                continue;
            }
            for _ in 0..40 {
                let mut left = [ordinary.clone(), exclusive.clone()];
                let mut reads = Vec::new();
                for k in 0..3 {
                    let from = &mut left[usize::from(k < desecrated)];
                    let weights: Vec<u32> = from
                        .iter()
                        .map(|m| m.tiers_on(home.variant).iter().map(weigh).sum())
                        .collect();
                    let m = from.swap_remove(dice.weighted(&weights));
                    let all = m.tiers_on(home.variant);
                    let weights: Vec<u32> = all.iter().map(weigh).collect();
                    let t = &all[dice.weighted(&weights)];
                    reads.push(read_without_item(&showing(m, &dice.roll(t))));
                }
                let SetTiers::Tiers(set) = tiers_without_item(&reads) else {
                    panic!("{home:?}: no tiers for {reads:?}");
                };
                for tiers in set {
                    answers[tiers.len().min(3) - 1] += 1;
                }
            }
        }
        let all: usize = answers.iter().sum();
        let share = |n: usize| n as f64 / all as f64;
        println!(
            "{desecrated} desecrated of 3: one tier {:.1}%, two {:.1}%, more {:.1}% \
             of {all} options, {without} homes without such a set",
            100.0 * share(answers[0]),
            100.0 * share(answers[1]),
            100.0 * share(answers[2]),
        );
        assert!(all > 5000, "{all}");
        assert!(share(answers[0]) >= floor, "{answers:?}");
    }
}
