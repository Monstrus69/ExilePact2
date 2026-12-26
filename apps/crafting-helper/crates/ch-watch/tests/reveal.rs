//! The reveal window's options, from plain text: each option matched to the
//! modifier and tier it offers on the item that waits for its reveal, and
//! the item revealing it would leave. No image and no transcribed game text:
//! the option texts are built from the data's own templates and ranges.

mod common;

use std::collections::BTreeSet;

use ch_engine::ch_data::{self, ClassData, DataMod, JoinResult, Kind, Section, Tier};
use ch_engine::ch_item::{Item, ItemClass, ModKind};
use ch_watch::{
    Offer, OptionBox, OptionRead, OptionSet, RevealPool, RevealRead, RevealWindow, UnreadOption,
};
use common::{parse, ring, ring_text, strip_ranges};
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

/// The item without what only the copied text shows and neither the join nor
/// the engine reads of a revealed modifier: its tags, its roll ranges (in
/// the values and in the line's text) and the text's line numbers.
fn as_read(mut item: Item) -> Item {
    for m in &mut item.modifiers {
        m.tags.clear();
        m.header_line = None;
        for l in &mut m.lines {
            l.index = 0;
            l.text = strip_ranges(&l.text);
            for v in &mut l.values {
                v.range = None;
            }
        }
    }
    item
}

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
