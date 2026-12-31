//! The data built into the executable (`data/waystone-mods.json`): it loads,
//! and each family's token, searched alone, lights that family's own item
//! and no other waystone, with and without the reward lines, through the
//! search model.

mod common;

use common::*;
use serde_json::{json, Value};
use wr_app::EMBEDDED_DATA;
use wr_regex::model::Search;
use wr_regex::{quote, Builder, ModData};

#[test]
fn shipped_data_every_family_token_matches_only_its_own_item() {
    let data = ModData::parse(EMBEDDED_DATA).expect("the shipped data loads");
    assert!(
        data.families.len() >= 40,
        "only {} families: is the shipped data the real page's?",
        data.families.len()
    );
    let builder = Builder::new(data.clone());

    // One rare item per family with every line, one magic corrupted item
    // per family without its reward lines, and two waystones with no mods.
    let mut items: Vec<(Option<usize>, String)> = Vec::new();
    for (i, f) in data.families.iter().enumerate() {
        let own: Vec<String> = f.own_lines().map(str::to_string).collect();
        items.push((
            Some(i),
            waystone(&f.lines, "Rare", 1 + (i % 16) as u8, false),
        ));
        items.push((Some(i), waystone(&own, "Magic", 16 - (i % 16) as u8, true)));
    }
    items.push((None, waystone(&[], "Normal", 7, false)));
    items.push((None, waystone(&[], "Rare", 12, true)));

    let mut tokened = 0;
    for (i, (f, t)) in data.families.iter().zip(builder.tokens().all()).enumerate() {
        assert_eq!(f.id, t.id);
        let Some(token) = &t.token else {
            let why = t.why_not.as_deref().unwrap_or("");
            assert!(!why.is_empty(), "{} has neither a token nor a reason", f.id);
            continue;
        };
        tokened += 1;
        let search = Search::parse(&quote(token)).unwrap();
        for (owner, text) in &items {
            let lit = search.highlights(text);
            let own = *owner == Some(i);
            assert_eq!(
                lit,
                own,
                "token {token:?} of {} {} an item of {:?}:\n{text}",
                f.id,
                if lit { "lights" } else { "misses" },
                owner.map(|o| data.families[o].id.as_str())
            );
        }
    }
    // Most families are told apart; the few that are not have a reason.
    assert!(
        tokened * 10 >= data.families.len() * 8,
        "only {tokened} of {} families have a token",
        data.families.len()
    );
}

/// Saved choices are ids: every id a release shipped still loads, so an
/// update never drops one. The list is the Python data test's.
#[test]
fn choices_saved_by_an_earlier_release_are_kept() {
    let released: Value = serde_json::from_str(include_str!(
        "../../../../../tests/fixtures/waystone_roller/released-ids.json"
    ))
    .unwrap();
    let ids = released["1.0.0"].as_array().expect("the 1.0.0 ids").clone();
    assert!(ids.len() >= 40);
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("settings.json"),
        json!({"schema": 1, "selection": {
            "want": [], "want_mode": "any", "avoid": ids,
            "tier_min": 1, "tier_max": 16,
            "rarity": {"normal": true, "magic": true, "rare": true},
            "corruption": "any",
        }})
        .to_string(),
    )
    .unwrap();
    let data = ModData::parse(EMBEDDED_DATA).unwrap();
    let shell = FakeShell::default();
    let app = start_with(data, dir.path(), &shell);
    let mut kept = app.get_view().selection.avoid;
    let mut want: Vec<String> = ids
        .iter()
        .map(|i| i.as_str().unwrap().to_string())
        .collect();
    kept.sort();
    want.sort();
    assert_eq!(kept, want);
}

/// "Rare Monsters have # additional Modifiers" had one second line on
/// poe2db before Path of Exile 2 1.0 and has another since; which one the
/// game shows is not checked. Wanted or avoided with any one or two other
/// mods, it is found under both, and nothing else is.
#[test]
fn the_rare_monsters_mod_is_found_under_both_wordings() {
    const ID: &str = "rare-monsters-have-additional-modifiers";
    const WORDINGS: [&str; 2] = [
        "#% increased Rare Monsters",
        "#% increased number of Rare Monsters",
    ];
    let data = ModData::parse(EMBEDDED_DATA).unwrap();
    let rare = data.position(ID).expect("the mod is in the shipped data");
    // Per wording, every family's own lines as the game searches them.
    let texts: Vec<Vec<String>> = WORDINGS
        .iter()
        .map(|wording| {
            data.families
                .iter()
                .map(|f| {
                    f.own_lines()
                        .map(|l| if WORDINGS.contains(&l) { wording } else { l })
                        .collect::<Vec<_>>()
                        .join("\n")
                        .to_lowercase()
                })
                .collect()
        })
        .collect();
    // Control: the shipped data holds the line, so the two texts differ.
    assert_ne!(texts[0][rare], texts[1][rare]);

    let builder = Builder::new(data.clone());
    let n = data.families.len();
    let mut built = 0;
    for x in 0..n {
        for y in x..n {
            let set = [rare, x, y];
            let ids: Vec<String> = set.iter().map(|&i| data.families[i].id.clone()).collect();
            let Ok(alts) = builder.tokens().alternation(&ids) else {
                continue;
            };
            built += 1;
            for (wording, families) in WORDINGS.iter().zip(&texts) {
                for (i, text) in families.iter().enumerate() {
                    assert_eq!(
                        alts.iter().any(|a| text.contains(a.as_str())),
                        set.contains(&i),
                        "{alts:?} for {ids:?} on {} with {wording:?}",
                        data.families[i].id
                    );
                }
            }
        }
    }
    assert!(built > 1000, "only {built} selections could be built");
}
