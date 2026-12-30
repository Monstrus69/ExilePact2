# Crafting Helper: research note

What the crafting helper's modifier data rests on: which poe2db.tw pages it
reads and what they carry, the developer tool that turns them into the
shipped data, the shape of those files, and what is not established. The
crafting mechanics themselves (currencies, omens, essences, desecration and
the rest) are described in [`crafting-mechanics.md`](crafting-mechanics.md).

The data is poe2db's reference data about item classes, not a structure of
the game client, so none of it goes into `docs/RUNTIME_DATA_MODELS.md`, and no
decompiler was used for it; what this note read in the game's exe is in
§ "Reveal window (Well of Souls)" alone. The sources are
poe2db.tw's item-class pages and five of its item lists, fetched 2026-12-24 by the tool below (61 pages and
robots.txt, one request at a time, 3 s apart), after the game's patch 1.0.1
([`patch-1-0-1.md`](patch-1-0-1.md)); before that on 2026-12-17, when they
showed Path of Exile 2 1.0 ([`patch-1-0.md`](patch-1-0.md) § "Is each poe2db
page 1.0" has the evidence per page), and first on 2026-10-28, before 1.0.
poe2wiki is not read, and the tool reads nothing of Craft of Exile. Craft of
Exile 2's weights for the 1,330 ordinary tiers outside the jewels where
poe2db shows only its placeholder, and for 41 where the patch notes show
poe2db's weight to be out of date, come from a snapshot of the site's data of
2026-12-24 kept outside the repository, and are imported
row by row (§ "Data files", `weight-overrides.json`). What the
refreshes changed is in § "The 1.0 refresh" and § "The 1.0.1 refresh". The trade search's
stat ids come from the trade site's public stat list, fetched 2026-12-17
(§ "Trade stat ids"); the trade site's ids and query format are a
website's interface, not a fact about the game client either.

## poe2db ModsView pages

Counted on the pages of 2026-12-17; the pages of 2026-12-24 have the same
shape, and the counts that moved are in § "The 1.0.1 refresh". Its robots.txt disallowed only
`/*/marked` and `/*/markdown_history` when it was read on 2026-10-28; `fetch`
reads it again on every run.

- **Which pages.** The class pages (`/us/Gloves`, `/us/Boots`, `/us/Helmets`,
  `/us/Body_Armours`, `/us/Jewels`) carry text only: no
  ModsView, no weights, no levels, and no link to the attribute pages (read
  2026-10-28). The
  data lives on one page per attribute variant for four armour classes
  (`/us/Gloves_str` … `/us/Gloves_dex_int`; Body Armours add
  `Body_Armours_str_dex_int`), one
  page per class for weapons, shields, offhands and jewellery
  (`/us/Tower_Shields`, `/us/Daggers`, `/us/Rings`, …), and one page per
  jewel base (`/us/Ruby`, `/us/Time-Lost_Diamond`, …). The tool's class table
  names all 56; every one answered 200 and carried a ModsView on 2026-12-17.
  The three `Shields_*` pages of before 1.0 answer 404 since.
- **The ModsView object.** Each page calls `new ModsView({...})` exactly once;
  the argument is a JSON object, read with `json.JSONDecoder().raw_decode`
  from its opening brace. Top-level keys seen across the 56 pages: `opt`,
  `baseitem`, `config`, `gen`, `ids` (jewel pages: a list of integers, not a
  row group) and 43 row groups. `opt.ItemClassesCode` is the class's code
  (`Gloves`, `Helmet`, `Body Armour`, `Warstaff` for Quarterstaves,
  `TrapTool` for Traps, `Jewel`, …); `baseitem.opts` lists the attribute
  variants on armour pages and is absent or empty elsewhere; on a jewel page
  `baseitem.Code` is the jewel's own base name.
- **Row groups kept.** Totals over the 56 pages: `normal` 7921 rows,
  `essence` 1864, `desecrated` 870, `perfect_essence` 487, `bloodmark` 173
  (on 41 of the 56 pages), `liquid` 96 (jewel pages only; empty on every
  equipment page). `bloodmark` is new with 1.0 and kept since 1.0.5: the
  Bloodforged modifiers a forged Bloodmark can become, written to the class
  file's `bloodforged` list. A route can aim at one.
- **Row groups counted and dropped.** Non-empty on some page, with their
  totals: `socketable` 4710, `bonded` 3675, `corrupted` 553,
  `corruption_upgrade` 521, `berserking` 180, `marksman`
  168, `soul` 147, `decay` 138, `destruction` 126, `chronomancy` 102,
  `breach_caster` 89, `breach_minion` 74, `breach_otherworldly` 36.
  Empty on every page: `bestiary`, `crusader`,
  `delve`, `eater`, `elder`, `enchant`, `graft_corrupted`, `haunted`,
  `hunter`, `incursion`, `infamous`, `master`, `redeemer`, `rotmother`,
  `scourgedown`, `scourgeup`, `searing`, `sentinel`, `shaper`, `synthesis`,
  `synthesis_corrupted`, `veiled`, `warbands`, `warlord`.
- **Modifier rows** (`normal`, `desecrated`): `Name` (affix name, plain
  text), `Level` (the modifier's item level, as a string),
  `ModGenerationTypeID` (`"1"` prefix, `"2"` suffix), `ModFamilyList` (list
  of family names), `DropChance` (string or integer) and `str` (the displayed
  text as HTML). `DropChance` is absent on 48 desecrated rows, all on jewel
  pages.
- **Essence rows** (`essence`, `perfect_essence`) add `Code` (the modifier's
  id), `IsPerfect`, `IsAlloy`, `Removes`, and a `Name` that is a link to the
  essence's page (slug from the link, name from its text). `perfect_essence`
  holds the perfect essences, the corrupted ones (Hysteria, Horror, the
  Abyss) and the alloys. One essence can appear as several rows with
  different `Code` but the same display.
- **Liquid rows** (`liquid`) have the essence row's shape without
  `IsPerfect`/`IsAlloy`/`Removes`, and a `Name` linking to a liquid emotion
  (`Diluted_Liquid_Ire` and the like).
- **The text.** Values are `span.mod-value`; a range is two numbers joined by
  an em dash (U+2014) in a `span.ndash`, possibly negative or decimal; lone
  numbers occur too. Since 1.0 a range may be printed high end first: 138 value
  pairs of the shipped modifier tiers are, on "reduced" and "faster" lines
  (none before). The files keep the page's order, and `ch-data` reads a pair
  lower end first. Keyword links keep their text. `<br>` separates lines:
  681 kept rows have more than one. 16 kept rows carry a `span.secondary` (a
  hidden internal stat, not item text); the tool drops it, as the waystone
  tool does.
- **Weights.** On 40 of the 56 pages the `normal` rows carry real spawn
  weights (1000, 800, 500, 250, 125 …). Every `desecrated` row has 1 or
  nothing, and every `normal` row is 1 on 16 pages: the eight jewels,
  `Body_Armours_str_dex_int` and the seven classes new in 1.0. A 1 is the
  site's placeholder, not a weight. It also stands on 265 of the 5,999
  `normal` tiers of the 40 other pages, in 24 of them (§ "The 1.0 refresh",
  "The weight trap").
- **Base types.** Armour variant pages hold them in a tab `#<X>BaseItem`
  whose header reads like "Gloves BaseItem /35", single-class pages in
  `#<Class>Item` ("Rings Item /29"). Each base is a card whose name link has
  class `whiteitem` (the image link has it too), with an optional
  "Requires: Level …" block and implicit lines. The header's `/N` equalled
  the card count on every page. No drop level is on these pages.
- **Families with several templates.** One family can hold modifiers with
  different text in one class (the socketed-skill levels for melee, spell,
  minion and projectile skills share one family). Shipped counts of families
  with more than one template: 147 on jewels, 0 to 8 per other class.
- **Item lists.** Five more pages list items by name in tabs whose header
  carries a count, checked like the base tabs: `/us/Stackable_Currency`,
  `/us/Omen`, `/us/Catalysts`, `/us/Essence` and `/us/Liquid_Emotions`, 326
  names in all. Listed is not obtainable: poe2db still lists items GGG made
  unobtainable ([`patch-1-0.md`](patch-1-0.md) says which).

Counts from this run, after grouping (`extract`'s summary): 1775 base
entries (one per base and variant page), 1056 normal and 480 desecrated
modifiers holding 8789 tiers, 1016 essence entries and 71 liquid-emotion
entries. Sceptres have no desecrated rows; jewels have no essences.

## The 1.0 refresh

The pages of 2026-12-17 against those of 2026-10-28. The tier-by-tier
difference is [`patch-1-0-data-diff.md`](patch-1-0-data-diff.md), as `diff`
printed it; what GGG announced, against what poe2db shows, is
[`patch-1-0.md`](patch-1-0.md). What follows was counted on the cached pages
and the shipped files, offline.

- **What stopped the old tool**, and what it does now:
  - the `Shields_*` pages answer 404. The class table names `Tower_Shields`,
    `Crest_Shields` and `Targes` in their place, and the four new weapon
    pages;
  - the new row group `bloodmark` (173 rows on 41 pages) was neither kept nor
    known. It was put on the ignored list and counted, and is kept since
    1.0.5 (the class file's `bloodforged` list);
  - two bases marked `[DNT-UNUSED]`, one on Staves and one on Targes, broke
    the rule that a name holds no bracket. They are not in the game, so they
    are dropped and counted in the page's `unused_bases`.
- **A reworded modifier is a new id.** An id comes from the modifier's text,
  so a changed word or capital is one modifier removed and one added. That
  is by design: the trade text changes with it. `diff` is how to see it.
- **The weight trap.** Of the 5,947
  `normal` equipment tiers that kept their text, name and item level, 5,943
  show the weight they had before 1.0. That count fits poe2db not having
  refreshed its spawn weights, and it fits weights the game did not change;
  which of the two it is is not established. The other four, physical leech's best
  tiers on bows and crossbows, went from the placeholder to 1000. The
  modifiers that are new, reworded or moved to the other side show the
  placeholder 1 on 245 of their 254 tiers on those pages; the other nine are
  two reworded ones (a quiver's chance to pierce, a bow's chance of one more
  projectile) that have real weights. A page like that still tests as
  `spawn`, and counting its 1 as a weight made the pool's total too small,
  so every surviving modifier's chance read too high. Each page now records
  its placeholder rows (`placeholders`), and `ch-data` calls a pool with one
  in it unknown. `normal` placeholder rows on the pages that carry weights:

  | Page | Placeholder rows | Side |
  |---|---|---|
  | Wands | 51 of 152 | both |
  | Staves | 57 of 158 | both |
  | One Hand Maces, Two Hand Maces | 17 of 155 each | suffix |
  | Talismans | 15 of 161 | suffix |
  | Crossbows | 11 of 151 | suffix |
  | Spears | 10 of 160 | suffix |
  | Bows | 10 of 144 | suffix |
  | Amulets | 9 of 212 | suffix |
  | Quarterstaves | 7 of 153 | suffix |
  | Foci | 6 of 108 | prefix |
  | Gloves | 5 on each of the 6 pages | suffix |
  | Belts | 5 of 140 | prefix |
  | Rings | 5 of 203 | suffix |
  | Sceptres | 4 of 150 | prefix |
  | Body Armours `int`, `str_int`, `dex_int` | 3 each | suffix |
  | Quivers | 2 of 97 | suffix |

  None on Boots, Helmets, Bucklers and Body Armours `str`, `dex` and
  `str_dex`. Whether the numbers from before 1.0 still hold is not
  established; every known chance says where they come from. Since the
  routes workorder every one of these 265 rows, and the 1,220 ordinary
  tiers of `Body_Armours_str_dex_int` and the seven new classes, carries
  Craft of Exile 2's weight instead (§ "Data files",
  `weight-overrides.json`), so these pools are known again; the jewels'
  702 placeholder tiers are not, since the site gives every jewel
  modifier 1 too.
- **The `family` check.** `family` is copied from each row's `ModFamilyList`,
  so it cannot differ from poe2db's by construction: all 8,791 `normal` and
  `desecrated` rows of the pages were looked up in the built files, and none
  has a family that is missing there. No modifier that kept its text and side
  changed family in 1.0. One modifier has no family name at all, the
  desecrated Dagger suffix on maximum Impales, so nothing can conflict with
  it. Against Craft of Exile 2, looked at by hand on 2026-12-17, one family
  differed on the old data: Ancient Concentrated Liquid Fear on the Time-Lost
  Sapphire. Re-read on the refreshed data it agrees: poe2db now gives it the
  critical damage bonus and the family `CriticalStrikeMultiplier` on the
  Time-Lost Ruby, Emerald and Sapphire, so the difference was 1.0's change,
  not the sources'. That the game's own rule is "two modifiers that share a
  family name exclude each other" is how both sites model it, not
  established.

## The 1.0.1 refresh

The pages of 2026-12-24, after the game's patch 1.0.1 of 2026-12-23, against
those of 2026-12-17. The tier-by-tier difference is
[`patch-1-0-1-data-diff.md`](patch-1-0-1-data-diff.md), as `diff` printed it;
what the notes announce is [`patch-1-0-1.md`](patch-1-0-1.md). What follows
was counted on the cached pages and the shipped files, offline.

- **Two things stopped the tool**, and what it does now:
  - poe2db split the row group `socketable` into six: `Rune` (2655 rows),
    `SoulCore` (792), `UniqueRune` (1199), `Idol` (322), `AbyssalEye` (75) and
    `CongealedMist` (6), so the pages have 48 groups. They are augments for
    sockets, as `socketable` was, and are ignored and counted as it was;
  - one `normal` row on the Time-Lost Emerald page, "of Reloading", came with
    no displayed text. A row without text still stops the run. `BLANK_ROWS`
    names this one row, and its text is taken from the one row on another
    jewel page that agrees with it in every other field (the Time-Lost
    Diamond's). None, or two with different text, stops the run. The command
    prints that it borrowed a line, and says when the page shows it again.
- **Rows.** `normal` 7923 (two more: the sceptres' new suffix),
  `perfect_essence` 500 (13 more, the two new essences), `bloodmark` 194 on 47
  pages (173 on 41), `bonded` 3859. `essence`, `desecrated`, `liquid` and the
  other dropped groups did not change.
- **`extract`'s summary**: 1800 base entries, 1057 normal and 480 desecrated
  modifiers holding 8791 tiers, 1029 essence entries and 71 liquid-emotion
  entries. The five item lists hold 327 names: the two new essences came, and
  Bloodstone of Sevira went.
- **Weights.** The Daggers page has real weights for the first time, on all
  157 ordinary tiers, so 41 of the 56 pages have spawn weights and 15 do not:
  the eight jewels, `Body_Armours_str_dex_int` and the other six classes new
  in 1.0. No weight moved on any other page, although the notes say that some
  on rings and amulets did: poe2db took over the patch's values and not its
  weights. The placeholder stands on 267 of the 6,158 `normal` tiers of the 41
  pages, in the same 24 of them. The two more are the sceptres' suffix, so
  neither side of a sceptre is fully weighted by poe2db now.
- **The daggers' weights against Craft of Exile 2's**: 124 of 157 agree. The
  33 others are added cold damage (10 tiers, poe2db 0.8 times the site's),
  added fire damage (9, 1.125 times), added lightning damage (10, 1.1 times)
  and the level of all Melee Skills (4, half). Which is right is not
  established; poe2db's are used.
- **A Bloodforged line is no proof of the kind any more.** Until this refresh
  no Bloodforged modifier shared its line with another modifier of its class.
  Now `+#% to maximum Block chance` on the three shield classes and Bucklers
  is also a desecrated modifier's (2-4 against 1-2), and the reduced Critical
  Damage Bonus on Targes an ordinary one's (75-100 against 21-54). `ch-data`
  tells them apart by the fracture, the name `of Blood` and the ranges.
- **Letter case.** poe2db now writes "uses" in the trap cooldown lines where
  it wrote "Uses". Which the game prints is not established, so `ch-data`
  compares lines without regard to letter case.

## Data extractor

`tools/crafting_helper/poe2db.py`, standard library only, developer-only.
Four commands:

```
py -3 -m tools.crafting_helper.poe2db fetch [--cache DIR] [--delay S] [--max-age DAYS]
py -3 -m tools.crafting_helper.poe2db extract [--cache DIR] [--out DIR]
py -3 -m tools.crafting_helper.poe2db check [--data DIR]
py -3 -m tools.crafting_helper.poe2db diff OLD NEW [--out FILE]
```

- **`fetch`** reads robots.txt, then every page of the class table and the
  five item lists not fresh
  in the cache, one request at a time, `--delay` seconds apart (default 3,
  minimum 2, raised to robots.txt's `Crawl-delay` when that is longer), with
  a User-Agent naming the tool and this repository, and only to poe2db.tw.
  A page fetched within `--max-age` days (default 7) is not asked again; when
  every page is fresh nothing is asked, robots.txt included. The cache
  defaults to `%LOCALAPPDATA%\ExilePact2\crafting-helper\poe2db-cache\` and
  holds the raw pages plus `index.json` (URL, fetch date, HTTP status, file
  per page). It refuses: a `--delay` under the minimum (exit 2), a cache
  folder inside a git checkout (raw pages are never tracked), a run with a
  page robots.txt disallows (nothing is fetched), and any answer other than HTTP 200 (the run stops
  and that page's cache entry is left as it was). A full run is 61
  requests plus robots.txt.
- **`extract`** works offline from the cache and writes `index.json`,
  `classes/<class>.json` and `catalogue-seen.json` under `--out` (default
  `apps/crafting-helper/data`). It builds every class, checks each with
  `check_data`, and writes nothing unless all pass. It refuses, naming the
  page, when: a page of the table is not in the cache; a page has no `new
  ModsView(` call, more than one, or an argument that is not JSON;
  `opt.ItemClassesCode` is not the table's code; `baseitem.opts` is present
  and differs from the table's variants; `normal` is missing or empty; a
  kept row lacks a required key (`DropChance` is optional); a kept row's
  generation type is not 1 or 2; a value does not parse; the base tab's card
  count differs from its header's `/N`; or a non-empty row group is neither
  kept nor on the known-ignored list; or a kept row has no displayed text and
  is not the one named in `BLANK_ROWS` (§ "The 1.0.1 refresh"). Run again on the cached pages of
  2026-12-24, it wrote the shipped files again.
- **`check`** loads `index.json`, every class file it names and
  `catalogue-seen.json`, and `weight-overrides.json` when it is there (that
  its `rows` are objects, and since 1.0.7 that every row with a `patch` is
  proved by the reviewed table; `ch-data` checks what the rest say), prints each
  problem and exits 1 on any, 0 when the files keep the schema below and are
  byte for byte what `extract` would write. `tests/test_crafting_helper_data.py`
  holds the shipped files to the same rules plus the facts pinned below.
- **`diff`** compares two data folders and prints, as Markdown, what changed
  per class: modifiers added, removed and moved to the other side, tier
  values, bases, and placeholder rows. The older folder may lack a class or a
  field. Essences, liquid emotions, Bloodforged modifiers and a base's level
  and implicits are not compared.

The tool's fixture tests (`tests/test_crafting_helper_poe2db.py`) run on
synthetic pages in the site's shape with invented modifier lines, an
injected fetcher and clock, and no network.

## Data files

As shipped under `apps/crafting-helper/data/`. Every file is UTF-8 with LF
line endings, written by one fixed JSON dump (two-space indent, a trailing
newline), with keys in a fixed order and lists sorted by content rather than
page order, so a refresh diffs cleanly.

**`index.json`**: `schema` (1), `source_note` (names poe2db, its CC BY-NC-SA
3.0 licence and GGG's game text quoted under the owner's 2026-10-24
decision), and `classes`, one `{class, file, variants}` per item class in
the class table's order: Gloves, Boots, Helmets, Body Armours
(6, 6, 6 and 7 variants), Tower Shields, Crest Shields, Targes, Quivers,
Bucklers, Foci, Wands, One Hand Maces, One Hand Swords, Daggers,
Sceptres, Spears, Bows, Staves, Two Hand Maces, Two Hand Swords,
Quarterstaves, Crossbows,
Talismans, Traps, Belts, Amulets, Rings (variant `all`), and Jewels (8
variants, one per jewel base, the slug in kebab case: `ruby` …
`time-lost-diamond`).
`class` is the game's "Item Class:" text, the key the item parser and the
blueprints join on; for the seven classes new in 1.0 it is poe2db's plural
name. What the game prints is measured for one of them, `Two Hand Swords`
(the owner's copied sword, 2026-12-22), and not established for the other six.

**`classes/<class>.json`**: `schema`, `class`, `code` (poe2db's class code),
`source_note`, then:

- `pages`: one `{variant, url, fetched, weights, ignored, unused_bases,
  placeholders}` per page.
  `weights` has `normal` and `desecrated`, each `spawn` (some row has an
  integer weight above 1), `not-established` (rows present, none above 1) or
  `none` (no rows). `ignored` counts the dropped row groups by name,
  `unused_bases` the bases dropped for poe2db's `[DNT-UNUSED]` mark, and
  `placeholders` the `normal` and `desecrated` tiers whose weight is 1.
- `bases`: `{name, variant, req_level, implicits}`; `req_level` is an
  integer or null (no requirement shown), `implicits` a list of
  `{lines, values}`.
- `mods`: `{id, section, kind, family, lines, tiers}`, and on the `normal`
  modifiers of Amulets, Rings and Jewels `tags` (below). `section` is `normal`
  or `desecrated`, `kind` `prefix` or `suffix`, `family` the family list.
  `tiers` maps each variant the modifier appears on to its tiers,
  `{tier, name, ilvl, weight, values}`, numbered 1..n without gaps from the
  highest item level down (equal levels: higher values first). `weight` is
  the page's number, the placeholder 1 included (`ch-data` reads a 1 as no
  weight), or null when the row has none.
  `tags` (since 1.0.7) says which of the thirteen catalyst tags the page's own
  mod tags (`fossil_no`) give the modifier, sorted: `attack`, `attribute`,
  `caster`, `chaos`, `cold`, `defences`, `fire`, `life`, `lightning`, `mana`,
  `minion`, `physical`, `speed`; `[]` for none. They are read, never worked
  out from the wording. `extract` stops when the rows of one modifier
  disagree, `check` refuses any other tag, and no other class or section has
  the key. 34 modifiers of Amulets (7 with no tag), 31 of Rings (2) and 316 of
  Jewels (134).
- `essences`: `{name, slug, group, perfect, alloy, removes, kind, ilvl,
  family, lines, values, variants, matches}`; `group` is `essence` or
  `perfect_essence`; `variants` lists the pages it appeared on; `matches`
  maps each of those variants to `{mod, tier}` (the modifier tier it adds)
  or null.
- `liquid`: the essence shape without `group`, `perfect`, `alloy` and
  `removes`.
- `bloodforged` (since 1.0.5): `{id, kind, name, ilvl, family, lines, values,
  tags, variants}`, from the page's `bloodmark` rows; 111 modifiers on 26
  classes, an empty list on Jewels and Quivers. `kind` is always `suffix` and
  `ilvl` 65; `extract` stops on a row that is anything else. `tags` are the
  faction tags (`conquerors_..._mod`) of the row, at least one, and
  `variants` the pages it appeared on. There are no tiers and no weight:
  every row read shows poe2db's placeholder.

**`catalogue-seen.json`**: `schema`, `source_note`, `fetched` (an ISO date),
`pages` (each item list's URL and fetch date) and `names`, the item names the
five lists showed. `tests/test_crafting_helper_data.py` holds every name of
the app's catalogue to it.

**`weight-overrides.json`**: `schema`, `source_note`, `patches` and `rows`,
spawn weights from a source other than poe2db for tiers poe2db has none for
or, since 1.0.7, shows one for that a game patch changed, one
row per tier: `class`, `variant`, `mod`, `tier`, `weight` (the value used),
`poe2db` (what poe2db shows), `source`, `url`, `read` and, where it is
flagged, `estimate`, or, where a patch note backs it, `patch`. `patches` is
the reviewed table such a row must fit: per patch its source, URL and read
date, and per change the class, the modifiers and the percent of the old
weight
([`crates/ch-data/README.md`](../../apps/crafting-helper/crates/ch-data/README.md),
"Overrides"). It is never edited by hand: `py -3 -m
tools.crafting_helper.weight_overrides import <research file>...` writes it
from research files and the shipped class data, and `check` holds the
shipped file to the same rules. A row without a `patch` is imported only where the class
file's ordinary pool has that tier at the placeholder, the research row's
poe2db value is 1, the research file names a 1.0 data patch, and the other
source's value is a whole number above 1 with no reason given; a row that
does not fit the data stops the import, and nothing is written. `ch-data`
applies each row when it loads the class file and refuses one aimed at a
tier with a real poe2db weight, as it refuses every other misfit. A row with
a `patch` is the one exception: it must aim at a real weight, and its own
must be exactly the percent `patches` gives for that class and modifier.

It holds 1,371 rows, all from Craft of Exile 2 (beta.craftofexile.com,
data patch 1.0.1.1, read 2026-12-24), imported from the research file that
`coe2_weights compare` writes outside the repository: 267 in the 24 pages
with gaps, 1,063 on `Body_Armours_str_dex_int` and the six new classes poe2db
does not weigh, and 41 that replace a real weight on the word of the notes of
the game's patch 1.0.1 (increased Fire, Cold, Lightning and Chaos Damage on
rings, 24 tiers, 500 to 750; Life Regeneration on rings, 7, and amulets, 10,
1000 to 800). 85 rows, in 52 (class, variant, modifier) entries, are flagged
`estimate`, by the rule below.

The first import, of 2026-12-17 (data patch 1.0.0.5.2), held 1,485 rows from two research files
of the same day kept outside the repository: 265 rows in 24 pools of 17
classes (the placeholder rows of § "The weight trap") and 1,220 in the
eight pools of `Body_Armours_str_dex_int` and the seven new classes. No
row was left out and none aimed at a tier with a real weight. Only names,
ids and numbers are imported, never a modifier's text. What backs the
values, counted when they were read: where poe2db does weigh a tier in
the first file's 24 pools, the site's value equals poe2db's (342 of 342);
on the three shield classes 375 of 389 rows equal the pre-1.0 Shields
weights the 1.0 data replaced; on the three-attribute body armours,
Daggers, both Swords and Traps there is no control, and where the site
has them from is not established (it credits community-gathered data).
98 rows read 500 on every looked-up tier of a modifier that poe2db
weighs 500 in no other pool, possibly the site's flat default: they were
imported and flagged `estimate`, and a chance that counts one says so.
The daggers' 157 rows left the file on 2026-12-24, when poe2db gave the class
its own weights. The
policy is [ADR 0002](../adr/0002-crafting-helper-weight-sources.md).

**The whole comparison** (since 1.0.2). `py -3 -m
tools.crafting_helper.coe2_weights compare` matches every ordinary tier of
every shipped pool, jewels included, with Craft of Exile 2's data, read
from a snapshot of the site's `data.json` and English labels saved once by
hand on 2026-12-24 (data patch 1.0.1.1) into a `coe2-cache-1.0.1.1` folder
outside the repository, and writes the tracked report
[`weight-comparison.md`](weight-comparison.md): ids, class names and
counts, no modifier text. Of the shipped data's ordinary tiers, 5,817 are
weighed alike by both sites, 33 differ (all on Daggers), 41 differ as the
patch notes say, none are weighed by poe2db
alone, 1,330 by Craft of Exile 2 alone (with the 41, exactly the rows above, key and
weight), and 702 by neither; none was left unmatched or ambiguous (13
were settled by their value ranges), and 868 desecrated tiers are
counted, not compared. On the snapshot of 2026-12-18 it was 5,734 alike, none
that differ and 1,485 by Craft of Exile 2 alone. `coe2_weights check` holds the
shipped weights to the report's digests; the rerun is the report's § "How
to rerun". That the site's values are community-gathered rather than
measured in the game is unchanged.

`lines` are templates: every number or range is `#`, so no digit, `<`, `>`
or `[` is left; `values` holds one `[min, max]` per `#` across the lines, in
order (a lone number is `[n, n]`). Ids are kebab case, unique per file and
derived from the content. A modifier is one group per (section, kind,
family list, lines); two templates in one family are two modifiers sharing
`family`, which M4 needs for the one-modifier-per-family rule. An essence or
liquid emotion is matched, per variant, to the modifier tier with the same
kind, family and item level whose value ranges equal its own, when exactly
one tier is such; it is null otherwise. Line text is not compared: on 330
matched (entry, variant) pairs an essence carries a generic line beside a
tier that names one attribute (counted in
`docs/models/crafting-slots-spec.md` § "Safe swaps"). Until 1.0.1 a lone candidate was matched without comparing
values, which paired the Celestial Alloy's hybrid modifier with tier 2 of
the maximum Mana prefix on Staves and Wands.

Facts the tests pin from this run: 28 classes with variant counts 6, 6,
6, 7 and 8 for the multi-page ones; no `Shields` class; Gloves pages all
`spawn` for normal and `not-established` for desecrated; the Gloves `+# to
maximum Life` prefix has 9 tiers on the int page, tier 1 at item level 60,
and Lesser Essence of the Body matches its tier 7; every page of the jewels
and of six of the seven new classes is `not-established` for normal weights,
the Daggers' is `spawn` since 2026-12-24, and each
page's `placeholders` is its rows' own count; jewels have liquid emotions
and no essences; Sceptres have no desecrated rows.

## Trade stat ids

The *Find a base on trade* panel searches the trade site by its own stat
ids, which poe2db does not carry. They come from the trade site's public
stat list, mapped to the class files' modifiers by a developer tool and
shipped as `apps/crafting-helper/data/trade-stats.json`. The app never
asks the site for them.

**Source.** `https://www.pathofexile.com/api/trade2/data/stats`, public, no
login. `py -3 -m tools.crafting_helper.trade_stats fetch` sends one `GET`
with a User-Agent naming the tool and this repository and keeps the raw
answer outside every checkout
(`%LOCALAPPDATA%\ExilePact2\crafting-helper\trade-cache\`, `stats.json` and
`index.json`); it is never committed. The shipped file was mapped from the
fetch of 2026-12-17 (HTTP 200). The answer's `result` is a list of groups
(`pseudo`, `explicit`, `implicit`, `fractured`, `crafted`, `enchant`,
`rune`, `desecrated`, `sanctum`, `skill`), each with `entries` of `{id,
text, type}`. Only `explicit` and, since 1.0.1, `fractured` are read
(below, "Fractured stat ids"). `explicit`: 3752 entries, ids of the form
`explicit.stat_<number>`, texts written as templates like ours but without
a leading `+` (`# to maximum Life` where the class files have `+# to
maximum Life`). `trade-stats.json` keeps the source URL, the fetch date, a
source note (the texts are game text by Grinding Gear Games, quoted under
the owner's 2026-10-24 decision) and, per class and per ordinary-pool
modifier id, either the matched `{text, ids}` or `{searchable: false,
reason}`, a matched one with `fractured` beside `ids` where the site lists
one (below); nothing else of the list. `trade_stats check` refuses a file
whose ids do not start `explicit.stat_`, whose `fractured` list is not one
`fractured.stat_` id per id with the same stat number, whose modifier ids
are not the class file's normal modifiers, or that lacks the source or the
date.

**Fractured stat ids** (since 1.0.1, for the trade panel's search for a
rare base with a fractured modifier). A static reading of the site's list
of 2026-12-17: its `fractured` group holds 1,390 entries, 1,388 distinct
ids, each with the number and the text of an `explicit.` entry. `map`
records, for a matched modifier, `fractured`, a list parallel to `ids`:
for each id, the id of the `fractured` entry with the same stat number and
the same text, read from the list, never made by renaming the prefix. When
one id has no such entry the key is left out, and the panel does not offer
that modifier for a fractured search (`no fractured stat for this modifier
on the trade site`). Of the 924 searchable modifiers, 923 have one; the
one without is the Jewels' `Recover #% of maximum Mana on Kill`. The
search itself asks for a rare, uncorrupted item of the base with the
misc filter `fractured_item` and the pick's fractured ids, as the site's
own filter lists name them (read 2026-12-17). The site's bot check
stopped the research browser before a result was read, so 1.0.1 tagged
the mode as unchecked. The owner then ran a built fractured search on the
trade site on 2026-12-18 and reported that it works ("it does work, just
tested it"): its results honour the search, and 1.0.2 drops the tag.
Still not established: whether a fractured modifier also matches its
`explicit.` id in the ordinary search.

**Matching.** Only `normal` (ordinary-pool) modifiers are mapped; a magic
base is bought for those, so desecrated modifiers are left out.

- A modifier matches by its first line with one leading `+` removed,
  against the `explicit` texts, exactly.
- A modifier with more than one line is a hybrid and is not searchable
  (reason `hybrid`). The site lists each line as a stat of its own, and a
  hybrid's first line is often a plain modifier's text (`#% increased
  Armour` with `+# to maximum Life`), so a search by one line would find
  the plain modifier too. A hybrid is never mapped by a line.
- A line the list does not carry is not searchable (reason `no trade
  stat`). Nothing is rewritten to make it match (a `reduced` read as a
  negative `increased`, say): a guess is a wrong search.
- A text listed under several ids keeps every id, and the search lists
  each in the same group. The list held 32 such texts; the shipped mapping
  uses five of them (`#% increased Critical Hit Chance`, `#% more Spell
  Damage`, `# to Spirit`, `# to all Attributes`, `#% increased Spirit`), in
  22 class entries.
- **Local stats**, a static reading of the site's list and the game's
  local-modifier convention, not measured: the `explicit` group carries
  eight texts ending ` (Local)` (such as `# to Armour (Local)` and `# to
  Accuracy Rating (Local)`) beside their plain twins. An armour class
  (Gloves, Boots, Helmets, Body Armours, Tower Shields, Crest Shields,
  Targes, Bucklers, Foci) takes the
  `(Local)` id where the site lists one, except for Accuracy Rating, which
  is global on armour; a martial weapon (Bows, Crossbows, One Hand Maces,
  Two Hand Maces, One Hand Swords, Two Hand Swords, Daggers, Quarterstaves,
  Spears, Talismans, Traps) takes it too. `map` refuses a class that is in
  none of its three sets. Every
  other class (Rings, Amulets, Belts, Quivers, Jewels, Wands, Sceptres,
  Staves) takes the plain id. The live checks `gloves-local` and
  `gloves-global` test the rule on Gloves.

**Coverage**, as `trade_stats map` printed it for the 2026-12-17 list and the
data of 2026-12-24: 1057
normal modifiers over the 28 classes, 924 searchable (52 of them by a
`(Local)` id), 86 hybrid and 47 with no trade stat. The one more than on the
data of 2026-12-17 is the sceptres' Puppet Master suffix
(`explicit.stat_2840930496`), and no other id moved (900, 791, 42, 77 and 32
on the data and list of October). Belts and
Amulets are fully searchable; Rings lose one hybrid, Jewels one hybrid and 9
modifiers with no trade stat; Helmets (16 hybrids) and Body Armours (15
hybrids, 3 with no trade stat) lose the most.

**Modifiers whose stat ids changed with 1.0.** `map` prints each modifier
that was in the replaced file under other ids. Against the file of
2026-10-30 it printed three, and each is right by the rules above:

- `#% increased Critical Hit Chance` on Helmets and on Amulets: the site now
  lists this text under a second id (`explicit.stat_2375316951`) beside the
  one it had (`explicit.stat_587431675`). Both are searched. Right: 1.0 made
  the martial weapons' critical hit chance an increase with the same words,
  and the list does not say which id is which, so one id alone could miss
  the item. The Gloves' and the martial weapons' new modifiers take both too.
- The jewel modifier that upgrades the radius to Large: from
  `explicit.stat_3891355829|2` to not searchable (hybrid). Right: 1.0 gave it
  a second line, the penalty to small passives, and a hybrid is never mapped
  by one line. The plain text is still on the site's list.

The change to fear is silent: the site can give one stat's old text to
another stat, and the same modifier then matches the wrong one. The list of
2026-12-17 did that to the jewels' chance to inflict Bleeding on hit, seen by
mapping the class files of before 1.0 against it. The 1.0 data no longer has
that modifier, so nothing shipped rests on it. This is why `map` prints every
changed id, and why a refresh is read line by line.

**Not matched, and why.** The 47 with no trade stat have 19 wordings:

- `#% reduced Attribute Requirements`, on all 23 weapon and armour classes
  that roll it. The site lists `#% increased Attribute Requirements` only.
- `#% reduced Duration of Bleeding on You` and `#% reduced Poison Duration
  on you` (Body Armours): the site lists the `increased` forms.
- `#% reduced Movement Speed Penalty from using Skills while moving` (Spears,
  Bows, Crossbows), new in 1.0.
- `Loads # additional bolts` and `Grenade Skills have +# Cooldown Uses`
  (Crossbows).
- `Bow Attacks have +#% Surpassing chance to fire an additional Projectile`
  (Quivers, Bows).
- `#% chance for Spell Skills to fire # additional Projectiles` (Wands,
  Staves) and `Warcries Empower # additional Attacks` (One Hand Maces, Two
  Hand Maces, Talismans).
- `Allies in your Presence have +#% to all Elemental Resistances`
  (Sceptres).
- 9 jewel modifiers: `#% reduced Slowing Potency of Debuffs on You`, the
  minions' elemental and chaos resistances, `You can apply +# Maximum Impales
  on targets`, and five "Notable/Small Passive Skills in Radius also grant
  ..." lines (of the first three, of `+# to Maximum Rage` and of the
  Surpassing chance to Pierce).

Each would need a rewrite of the text, or of its sign, that the site's list
does not confirm, so each stays not searchable, and the panel lists it as
such, until a refreshed list carries its text. A refresh is `fetch` then
`map` (README § "Maintenance triggers").

**The search for a base to finish a craft.** What the query builder rests on
for the search [ADR 0007](../adr/0007-crafting-helper-imaginary-base-search.md)
decides on. "Measured" means the owner opened a link of ours that carries the
part and the record of it says that part was looked at on the page: the magic
search on 2026-10-30, the fractured one on 2026-12-18, and two links of the
new search on 2026-12-23, any ring and any gloves with Energy Shield. The
owner was asked whether on those two the category was set, the weighted sum
had its minimum with every result at or above it, results came cheapest
first, instant buyout listings appeared and every pair of gloves had Energy
Shield, and answered "Both look right". A third and a fourth link that
day asked one question each: how the weighted sum counts a modifier of two
numbers, and how a `count` group's least value reads one. Their rows below say
what they held. A part that was in a link but was not
asked about stays a static reading: a name or shape read in a list or in
another tool's source. The filter list is
`https://www.pathofexile.com/api/trade2/data/filters`, fetched 2026-12-17.
Path of Building PoE2 is read at commit
[`253ac8a`](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2/blob/253ac8a/src/Classes/TradeQueryGenerator.lua)
(2026-12-23), a third party's tool, not a statement by GGG.

| Part of the query | What we know | Label, source, date |
|---|---|---|
| `query.type` | One base type's name, as one string. No source we read shows a list of names. | Measured for one base, 2026-10-30 |
| `type_filters.category.option` | A whole class, by the ids below. | `accessory.ring` and `armour.gloves` measured, 2026-12-23; the other 26 static reading: the site's public filter list, 2026-12-17 |
| `type_filters.rarity.option` | `magic` and `rare`, and `nonunique` for anything but a unique. | `magic` measured, 2026-10-30, and `rare`, 2026-12-18; `nonunique` static reading: the filter list, 2026-12-17, and Path of Building PoE2 sends it (in both links of 2026-12-23, not asked about) |
| `status.option` | `online`, and `available`, which the site words "Instant Buyout and In Person". | `online` measured, 2026-10-30; `available`: instant buyout listings appeared on both links, 2026-12-23; whether the page would show them without the option was not checked |
| `type_filters.ilvl.min` | The least item level. | Measured, 2026-10-30 |
| `misc_filters` | `corrupted`, `mirrored`, `fractured_item`, `crafted` and `desecrated`, each `false` to leave such items out. | `corrupted` measured, 2026-10-30; `fractured_item` measured as `true` only, 2026-12-18; the rest, and `fractured_item` as `false`, static reading: the filter list, 2026-12-17 (in both links of 2026-12-23, not asked about one by one) |
| `equipment_filters` | `ar`, `ev` and `es`, each with a `min`: the item's Armour, Evasion and Energy Shield. | `es` measured, 2026-12-23; `ar` and `ev` static reading: the filter list, 2026-12-17 |
| A `count` group | Its `value.min` is how many of its stats an item must have, each with its own least value. | Measured, 2026-10-30 |
| A `weight` group | Each stat's `value.weight`. | Measured, 2026-10-30 |
| `value.min` on the `weight` group | The least weighted sum. | Measured, 2026-12-23; first read in Path of Building PoE2 at `253ac8a`, which sends it |
| A modifier of two numbers in the weighted sum | The sum counts the average of the two. The link: rings, a `weight` group with only `explicit.stat_1754445556` (Adds # to # Lightning damage to Attacks) at weight 1, `value.min` 15. The owner's answer: "weighted sum starts at 15 (1 to 29 lightning damage)". (1 + 29) / 2 is 15; the two added would be 30, the first alone 1, the second alone 29. | Measured for that one stat at weight 1, 2026-12-23; other two-number stats not checked one by one |
| A modifier of two numbers under its own `value.min` in a `count` group | The least value is compared with the average of the two, as in the sum. The link: rings, one `count` group (at least 1) with only `explicit.stat_1754445556` (Adds # to # Lightning damage to Attacks), its `value.min` 15. Asked for the lowest pair listed, the owner answered: "1 to 29". (1 + 29) / 2 is 15. Compared with the two added, or with the second alone, lower pairs would pass, from about 1 to 14 or 1 to 15; compared with the first alone, nothing would pass, as our data has it no higher than 4 on a ring. | Measured for that one stat on rings, 2026-12-23; other two-number stats not checked one by one, and an `and` group not checked |
| Complexity limit | The site is said to refuse a query above a complexity of 200. By that tool's accounting, eight picks come to about 150; what a `count` group costs in that sum is our assumption. | Static reading: a comment in Path of Building PoE2 at `253ac8a`, 2026-12-23; the `count` group's cost not established |
| Order | Not sent by the new search. The two links with no sort opened cheapest first; the one link that asked for the weighted sum opened sorted by price. What the site does with any other sort was not measured, a sort by price included. Our fractured search sends one by price (what our code does, not a measurement). | Measured: the two links, 2026-12-23; the one, 2026-10-30. The rest not established |

Category ids, from `https://www.pathofexile.com/api/trade2/data/filters`,
fetched 2026-12-17 (static reading, but for the two measured above). All 28
classes have one:

| Classes | Ids |
|---|---|
| Weapons | Daggers `weapon.dagger`, One Hand Swords `weapon.onesword`, One Hand Maces `weapon.onemace`, Spears `weapon.spear`, Wands `weapon.wand`, Sceptres `weapon.sceptre`, Two Hand Swords `weapon.twosword`, Two Hand Maces `weapon.twomace`, Quarterstaves `weapon.warstaff`, Talismans `weapon.talisman`, Bows `weapon.bow`, Crossbows `weapon.crossbow`, Staves `weapon.staff`, Traps `weapon.trap` |
| Armour | Helmets `armour.helmet`, Body Armours `armour.chest`, Gloves `armour.gloves`, Boots `armour.boots` |
| Off-hand | Quivers `armour.quiver`, Tower Shields `armour.towershield`, Targes `armour.targe`, Crest Shields `armour.crestshield`, Foci `armour.focus`, Bucklers `armour.buckler` |
| Accessories and jewels | Amulets `accessory.amulet`, Belts `accessory.belt`, Rings `accessory.ring`, Jewels `jewel` |

What our own data adds, each a static reading of data of 2026-12-17:

- Only Gloves, Boots, Helmets, Body Armours and Jewels have more than one
  variant, that is, bases with different modifier pools. The 508 modifiers
  that have tiers on more than one variant of their class, 408 ordinary and
  100 desecrated, have the same tiers on each; only the weight can differ.
- An armour variant's name gives its defences: `str` Armour, `dex` Evasion,
  `int` Energy Shield, and a combination each of its parts. The names were
  compared with the defences on poe2db's cards for the 1,004 `bases` entries
  of Gloves, Boots, Helmets and Body Armours, with no exception found; no
  command was kept for that comparison. A minimum of one defence therefore
  finds every base that has it, the hybrids too, and cannot leave a hybrid
  out.
- 32 of our base names, counted once per class, are not in the site's item
  list (`Golden Hoop` and `Dark Staff`, for example): the `bases` of
  `data/classes/*.json` whose name is no `type` in
  `https://www.pathofexile.com/api/trade2/data/items`, fetched 2026-12-17.
  They are 31 distinct names, as one is a base of two classes. A search by
  such a name may find nothing.

Not established:

- whether the site honours, from our `?q=` link, the category ids other than
  `accessory.ring` and `armour.gloves`, the `ar` and `ev` minimums,
  `nonunique`, and the misc filters above that are not marked measured;
- whether an `and` group's `value.min` also reads a modifier of two numbers as
  their average, as the weighted sum and a `count` group do, and whether every
  other two-number stat is read that way;
- whether the site honours any order a link asks for;
- the complexity limit itself, and how the site counts it, the `count` group
  included;
- whether `type` takes more than one name, and whether a `weight2` group
  exists for this game;
- how the site's pseudo stats for empty prefixes and suffixes count, so the
  search does not ask for open slots.

`docs/RUNTIME_DATA_MODELS.md` gets nothing from this: these are facts about
the trade website and our own data, and nothing about the game client was
learned.

## Not established and negatives

Measured since (M4, the owner's five real item texts of 2026-10-28, against
the data of that day; on the 1.0 data 16 of the 18 modifiers below still
join, at the same tiers, and the other two are lines 1.0 reworded or
removed):

- **The derived tier number equals the game's `Tier:`.** The tier number
  the data files carry (derived by the extractor from poe2db's levels, tier
  1 the best on the variant), on the tier `ch-data` joins each modifier to
  by its affix name or its values, matched the `Tier:` in the header
  on all 18 explicit modifiers the five real items carry (2, 6, 6, 4 and 0
  per item), `ch-data`'s `real_fixture_tiers_equal_game_tiers`. Five items
  of five classes; a class none of them is has not been compared.
- **Revealed desecrated modifiers join to the normal section.** The
  crossbow's `Incinerating` and the gloves' `of Exile`, both marked
  `Desecrated` in their headers, are normal-pool modifiers at tiers 4 and 2
  (`desecrated_mods_join_to_normal_section`), so a reveal may offer
  normal-pool modifiers as well as the desecrated pool's. The engine counts
  both: since 0.3.0 a reveal's chance is an estimate that names the
  not-established facts it rests on (one option from the desecrated pool,
  the others drawn like an Exalted Orb over the side's ordinary modifiers;
  the guide's Known limitations), and it stays unknown where an Exalted
  Orb's chance on that side would.

Not established:

- **Desecrated and jewel weights.** The pages show 1 or nothing; shipped as
  `not-established`, with a null `weight` where the row had none (48
  desecrated jewel tiers). Craft of Exile 2 has none either (every jewel
  modifier 1, its desecrated weights flagged unknown), so these pools stay
  unknown.
- **The normal weights of `Body_Armours_str_dex_int` and six of the seven new
  classes.** Every row shows 1 on 2026-12-24 (the Daggers' did on 2026-12-17
  and have weights now); the pages are labelled
  `not-established`. Whether the site lacks the numbers
  for them or the game rolls them evenly is not established. The class
  files keep poe2db's 1; the app counts Craft of Exile 2's weight for each
  tier instead (§ "Data files", `weight-overrides.json`), and where that
  site has these from is not established.
- **Weight 1 on a page that has spawn weights** (267 tiers, by page in
  § "The 1.0 refresh", with two more on Sceptres). Shipped as the number 1 and read as no weight, so a
  pool that holds one is unknown unless every such tier in it has another
  source's weight; Craft of Exile 2's covers all 267. That the 1 is a
  placeholder is a reading: nearly every modifier 1.0 added or moved got it
  at once.
- **Whether the weights from before 1.0 still hold.** poe2db shows them
  unchanged beside 1.0's values, and showed the old ones on 2026-12-24 for the
  ring and amulet modifiers the game's patch 1.0.1 changed.
- **How often Cast Speed rolls on rings since the game's patch 1.0.1**, and
  **which site's weight is right on 33 dagger tiers**
  ([`patch-1-0-1.md`](patch-1-0-1.md#not-established)).
- **The text after "Item Class:"** for six of the seven new classes; poe2db's
  plural names are used. The seventh, `Two Hand Swords`, is measured (the
  owner's copied sword, 2026-12-22).
- **Base drop level.** Not on these pages; it would take one request per
  base. Only the required level ships.
- **Unmatched essences.** Many essence entries match no modifier tier on
  some or every variant: the corrupted essences (Essence of the Abyss's
  "Mark of the Abyssal Lord", Essence of Horror), the alloys, and the
  Essence of the Infinite family, whose generic "Strength, Dexterity or
  Intelligence" line found no modifier of the same kind, family and item
  level. Each is
  `null` rather than a guess; 37 liquid-emotion matches on jewels are null
  likewise.

Negatives and rejected alternatives:

- **Scraping the class pages** (`/us/Gloves` and the like): they carry text
  only, no weights or levels, and no links to the variant pages, so the
  variants are fixed in the tool's class table and checked against each
  page's `baseitem.opts`.
- **One data file per page**: 56 files, while M4 looks modifiers up per
  class. Per-class files with per-variant tiers instead.
- **Refusing a page on `DropChance` 1**: it is the site's placeholder, so the
  page is labelled, not refused.
- **A warning, not a refusal, for an unknown row group**: rejected, because a
  new group may be a new crafting mechanic; the developer adds it to the kept
  or the ignored list. 1.0's `bloodmark` was one: ignored at first, kept
  since 1.0.5.
- **An upper bound for a pool with a placeholder** ("at most X%"): rejected,
  because it is a number made from an unknown.
- **Dropped groups.** Corruption outcomes (`corrupted`,
  `corruption_upgrade`) are outside the owner's scope; rune and soul-core
  augments (`bonded`, and `socketable`, since 2026-12-24 `Rune`, `SoulCore`,
  `UniqueRune`, `Idol`, `AbyssalEye` and `CongealedMist`) are socketing, not modifier crafting;
  the league pools (`breach_*`, `marksman`, `decay`, `soul`, `destruction`,
  `berserking`, `chronomancy`, `rotmother`) have no established crafting
  source. Their counts stay under each page's `ignored` so a refresh shows
  drift. Uniques are not read. (The crafting codex of 2026-10-30 names a
  source for four of them; see the review below.)
- **poe2wiki and craftofexile**: not fetched by any tool. poe2wiki sits
  behind an anti-bot wall and craftofexile serves no data in its HTML. Craft
  of Exile 2 was used by hand on 2026-12-17, for what its simulator does
  ([`crafting-mechanics.md`](crafting-mechanics.md), the facts labelled
  simulator) and to compare families; its data is not copied.

## Crafting Codex review (issue #40)

This review is of 2026-10-30, before 1.0, and is kept as it was written. 1.0
has settled some of what it left open ([`patch-1-0.md`](patch-1-0.md)): a
Fracturing Orb cannot be used on an item that has a fractured modifier, so
Trick I works once per item; the Crystallisation omens name alloys beside
Perfect and corrupted essences; spell skill levels on caster weapons are
prefixes; and a desecration always removes the Mark of the Abyssal Lord.

Source: the community *PoE2 Crafting Codex*,
`https://domistae.github.io/poe2-leveling/poe2_crafting_codex.html`, read
2026-10-30. One page in seventeen anchored sections; it says it covers patch
0.5.5 and calls itself a quick reference, not ground truth, so what it adds
is labelled **community guide** in
[`crafting-mechanics.md`](crafting-mechanics.md) (§ "Sources" there lists
what was taken). Only short facts in our own words were kept, each with the
URL, its section's anchor and the date; the page itself is not stored.

Each section got one or more verdicts: **already covered** (the helper's
docs or engine already say it), **adds a fact** (a labelled fact in
`crafting-mechanics.md`), **adds a rule** (a route-engine rule), **adds a
blueprint** (a shipped route) or **out of scope** (the helper's scope
leaves it out). The titles below are ours, not the page's. Where the codex
disagrees with the data, the data was kept and the disagreement written
beside the fact.

| # | Section (our title) | Anchor | Verdict | Where it landed |
|---|---|---|---|---|
| I | Item anatomy | `#anatomy` | adds a fact | `crafting-mechanics.md` Item basics, "Modifier groups": one modifier per group, and an essence of a group already on the item fails unspent (the route engine already refuses it). Its "skill levels are prefixes" rule of thumb disagrees with the data, noted there. Rarity, sides and implicits already covered; enchantments out of scope. |
| II | Item-level breakpoints | `#breakpoints` | adds a fact | Crafting principles, "Item-level breakpoints": five breakpoints agree with the data, movement speed's second tier (70 against the data's 65) does not; `ch-data/tests/codex_breakpoints.rs` pins all six. Campaign levelling pace out of scope. |
| III | Greater and Perfect floors | `#tiers` | adds a fact | Greater Orb of Transmutation and of Augmentation: 44 since 0.5, 55 before, which explains the recorded 44-against-55 disagreement. The other floors already covered. |
| IV | Currency list | `#currencies` | already covered | Every orb in the helper's scope has an entry; Vaal Orb is out of scope. |
| V | Essences | `#essences` | adds a fact | Essence of the Abyss (the next desecration replaces the mark; the higher-tier claim gains a second guide and stays not established) and Perfect Essence (Battle's 0.5 values agree, its side disagrees). Hysteria on Foci and Perfect Sorcery's classes agree with the data. Essence farming and the Remnant of Corruption out of scope. |
| VI | Omens | `#omens` | adds a fact; adds a rule | Omen of Sanctification's effect, Catalysing Exaltation's size, and the lord omens stacked on a Necromancy omen (the route engine's `lord-omen` rule). The waystone omens out of scope (the Waystone Roller's). |
| VII | Modifier tags | `#tags` | adds a blueprint | The catalyst-biased exalt for rings and amulets (`jewellery-catalyst-exalt`, with sections X and XIII). Since 1.0.7 the class files of Amulets, Rings and Jewels carry the catalyst tags of their ordinary modifiers, so a target is mapped to its catalyst. Catalysing Exaltation's quality after a miss disagrees with poe2db, noted at the omen; Craft of Exile 2's simulator spends it hit or miss. |
| VIII | Abyss and desecration | `#abyss` | adds a rule; adds a fact | The lord omens (`lord-omen`); Instant Leech desecrations gone since 0.5, which the data agrees with (Desecration intro). Bones already covered; Vertebrae out of scope. |
| IX | Fracturing | `#fracture` | already covered; adds a fact | Isolation and fracture-first already covered; a Divine Orb leaves a fractured modifier unchanged (Fracturing Orb, Gaps "Divine Orb"). Drop sources out of scope. |
| X | Quality and catalysts | `#quality` | adds a fact | Catalysts intro: the Genesis Tree as the only 0.5 source and the 20%, 50% and 65% caps; Uul-Netol's Catalyst's kind disagrees, noted at its entry. Whetstone, scrap and etcher already covered; Artificer's Orb out of scope. |
| XI | Sockets, runes and soul cores | `#sockets` | out of scope | Augments and sockets stay out of the helper's scope. |
| XII | Vaal and corruption | `#vaal` | out of scope | Documented only: the 0.5 split of the Vaal infuser into four is added to the corruption bullet under Out of scope. |
| XIII | Tricks | `#tricks` | adds a rule; adds a blueprint | Trick II gives `lord-omen`, Trick IV the catalyst route; Tricks I, V, VI and VII already covered; Trick III not adopted (below). |
| XIV | Crafting order | `#workflow` | already covered | The routes' state-ordered steps and "Gamble last"; its quality, divine, socket and corruption steps out of scope. |
| XV | Runes of Aldur league | `#aldur` | adds a fact; out of scope | Alloys already covered; Runic Ward enchants count as the crafted modifier (Alloys intro, not established); three fluxes against poe2db's five (Fluxes intro); a source for the dropped league pools (Out of scope). Runeforging, Remnants, Kalguuran gems, Ritual and the Atlas masters out of scope. No currency, omen or essence in the helper's scope is missing from the data. |
| XVI | Tools | `#tools` | already covered | poe2db is the data source; craftofexile is linked from the craft window and listed under Gaps. |
| XVII | Caveats | `#caveats` | adds a fact | Omen of Recombination removed in 0.5 (entry and Gaps); an omen cannot break the three-and-three cap (Perfect Essence), which the engine's essence-swap rule already holds. |

Not adopted, with why:

- **Trick III**, a Perfect essence with a Crystallisation omen: no Perfect
  essence's own modifier is a class modifier a route can target, and
  whether Crystallisation works on Essence of Hysteria is under Gaps.
- **Trick I with several fractures**: not established that an item can hold
  two fractured modifiers.
- **Trick VI's Essence of the Abyss clean-up**: the routes' annulment does
  the same without spending the crafted slot, and the tier claim behind it
  is not established.
- **Buying a base at the breakpoint or a level or two above**: the trade
  link sets no item-level maximum (owner question 5's default).
- **Choosing a catalyst per target**: not adopted then, as the data had no
  modifier tags. Done in 1.0.7, from poe2db's own tags on Amulets, Rings and
  Jewels.

Follow-up candidates (no issue opened; owner question 2's default):

- Read the dropped league pools (`chronomancy`, `decay`, `breach_caster`,
  `breach_minion`) now that the codex names their source (meta-crafting
  runes and the Genesis Tree's branches).
- Map a target modifier to its catalyst, once a source for modifier tags
  is read. Done in 1.0.7: the class files carry the tags (`tags`), and the
  engine picks the catalyst (the spec's "Catalysing Exaltation in state
  order").
- Settle Crystallisation on Essence of Hysteria, and Trick III with it.
  Done on 2026-12-23: Craft of Exile 2's simulator keeps the removal to the
  omen's side (200 of 200 each way; `crystallisation-special-essences` in
  the spec), and since 1.0.7 the safe swap uses the omens.
- Settle the disagreements the review recorded (movement speed's second
  tier, Battle's and lightning spell levels' side, Uul-Netol's kind, the
  flux count, the Gnawed bone limit) by a live check or a GGG source.
  Catalysing Exaltation after a miss was one of them: answered on 2026-12-23
  in Craft of Exile 2's simulator, not measured in game, where a miss spends
  the quality too (`catalysing-favour` in the spec).
- Whether an item can hold two fractured modifiers, and whether the Runic
  Ward enchantment takes the crafted slot.

## Item tooltip on screen

M6's screen watch reads the hovered item's tooltip from the game's window.
What it looks like was measured on the owner's screenshots of 2026-10-29,
static, before any live session; the game facts are folded into
[`docs/RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md) § "Item tooltip
(on screen)".

**Method.** The owner took fourteen PNGs of the game's window, each with
the hovered item's `Ctrl+Alt+C` copy beside it, in a folder outside every
repository (never committed): a rare amulet plain and with Alt held, rare
gloves with a rune in the stash plain and with Alt, a magic ring, a normal
belt, a rare quarterstaff, a rare jewel, rare gloves with an unrevealed
desecrated modifier plain and with Alt, the stash and inventory with
nothing hovered, an Exalted Orb, and the amulet and the gloves again at
1920 x 1080. A fifteenth, shot 13, came after Live 1's first run (below). Shots 01-11
and 13 are 2560 x 1440 fullscreen, HUD scale middle, UI text size medium; 12a and 12b are the game windowed at 1920 x 1080,
captured with the Windows title bar. They were decoded with `qt-capture`'s
decoder and read with Windows' OCR (en-US), the backend the app uses.
`crates/ch-watch/tests/shots.txt` lists each shot's kind, its client inside
the image and its hand-measured tooltip boxes; the tests in
`crates/ch-watch/tests/shots.rs` read the folder `CH_TOOLTIP_SHOTS` names
(`#[ignore]`d, so the default run needs no image):

```text
CH_TOOLTIP_SHOTS="$USERPROFILE/crafting-helper-shots" cargo test -p ch-watch --test shots -- --include-ignored
```

A box was measured against shot 10 (the same stash, nothing hovered) where
the scene matches: the body is where a pixel is about a fifth of the same
pixel without the tooltip. Elsewhere it was read off the pixel rows and
columns where the darkening stops. The header's top is its first frame row.

**Positive control first.** `whole_image_ocr_reads_the_copied_mod_lines`:
OCR of each whole equipment shot, no locator, against its copy's explicit
modifier lines: 4 of 4, 4 of 4, 3 of 3, 3 of 3, 2 of 2, 0 of 0 (the normal
belt), 6 of 6, 4 of 4, 4 of 5, 4 of 5 (the unrevealed modifier's line is
glyphs), 4 of 4 and 3 of 3, and 3 of 3 for shot 13. OCR reads this tooltip; the questions below
rest on it.

The questions:

1. **Where it draws.** Beside the hovered item, kept inside the window: in
   ten of the fifteen tooltips it lies flush against the client's left
   edge, in five within ten pixels of its top, whole each time (shot 13's
   is neither: its body starts 98 pixels in, its header at row 148). At
   2560 x 1440 the boxes were 663 to 877 pixels wide (0.26 to 0.34 of the
   client) and 194 to 631 high; at 1920 x 1080 the amulet's box is the same
   fraction of the client as at 1440 (0.108 to 0.336 of its height, both),
   so the tooltip scales with the client. Hovering the quarterstaff (07)
   drew the equipped weapon's tooltip beside it, higher and to the right,
   with its own name lines; no other shot shows one, and their key hints
   offer `Shift Compare`. When the game draws a comparison is not
   established. `shot_tooltip_boxes_match_the_measured_ones` holds the
   locator's boxes to the measured ones within a hundredth of the client.
2. **Pixel features.** The header is drawn opaque: a frame line along its
   top (a bright row, two darker ones, two more bright ones, each one
   colour along the line; gold for a rare, blue-grey for a magic item, grey
   for a normal one, pale brown for currency), a dark band with the name
   lines, and a second frame line along its bottom, about 42 pixels below
   the top for one name line and about 69 for two at 1440 (three quarters
   of that at 1080). Corner ornaments reach a quarter of that past the line.
   The body below darkens the scene behind it to about a fifth (median 0.19
   over 8,645 pixels of shot 01 against shot 10) and has no border, so over
   the stash's dark grid its bottom shows only faintly: the locator's box
   may run on below the tooltip (01: to row 838 against a measured 484), and
   the reader keeps only the lines that cross the box's middle. The
   no-tooltip shot finds none and the currency shot reads as another item
   (`shots_without_a_tooltip_find_none`); the stash's title plate, the same
   gold, is too short and its band too thin to pass.
3. **What OCR reads of a crop.** The plain form: the name lines, the item
   class in the singular (`Amulet`, `Gloves`, `Quarterstaff`, the equipped
   weapon's `Two Hand Mace`), the properties, the requirements (without
   `(unmet)`; OCR splits the line where its colour changes, `Requires: Level
   54,` then `225` then `Dex, 90 Int`, which the reader joins), the rune's
   line, the implicit, and each explicit modifier's line with its value and
   without a range; no item level and no `Item Class:` or `Rarity:` line.
   Confusions seen: `UARTERSTAFF`, `PHYSIcAL`, `OSMAXIMUM` for `of
   maximum`, `PUCE` for `Place`, `CLICKib`, `REQUIRE*`, and at 1080 `P R t C
   E CHEC K`; small capitals come back upper case. The fixed interface
   strings are the key hints the game draws in a small panel near the item,
   over the tooltip's box or below it: `Alt Inspect`, `Shift Compare`, `Ctrl
   Quick Move`, `Shift Alt Price Check`, and `Use` on currency. The matcher
   counts them (`INTERFACE_STRINGS` after `KEY_CAPS`, spaces ignored) and
   the class line. Whether the plain tooltip sums two modifiers' identical
   stat lines into one is not established: no shot's item has two.
4. **Name colours** (the most common bright pixel of the name lines, RGB):
   rare 254, 224, 85; magic 122, 151, 254; normal 200, 200, 200; currency
   170, 158, 130. Unique: not in the shots, so not established.
5. **Which form.** Plain. Held Alt adds the ranges, writes `Amulet: Item
   Level 12` for the class line and puts `Implicit`, `Prefix` and `Suffix`
   at the box's left edge and a tier (`T12`) at its right, but OCR lost the
   value of 2 of its 11 revealed modifier lines (`TO LIGHTNING RESISTANCE`)
   and of the amulet's implicit, against none in the plain shots; the reader
   drops the edge labels. Those three are all the lines that start with a
   percentage and its range ("What OCR loses in the Alt form" below). The guide
   does not ask for Alt.
6. **Times** (release build, this machine, `examples/shot_timings.rs`):
   locating on a whole 2560 x 1440 client takes 12 to 36 ms (median of 5),
   on 1920 x 1080 14 to 16 ms; OCR of one crop 34 to 215 ms, the most for
   the jewel's box, which runs on 1009 rows over the dark stash. OCR of a
   whole 2560 x 1440 shot took 694 to 847 ms. The copy of the window is not
   part of these times: Live 1 measured it together with the locating and
   the OCR, a minute at a time (§ "Live 1" below).
7. **Unrevealed and fractured modifiers.** An unrevealed desecrated
   modifier shows, plain and with Alt, as a row of green glyphs that OCR
   reads nothing of, then the line `Take this item to the Well of Souls to
   reveal the Desecrated Modifier`; the copy writes `{ Prefix Modifier
   "Veiled" }` then `Desecrated Prefix`. The matcher calls an item with one,
   or a tooltip with that line, unreadable, since 1.0.8 but at the reveal and
   after the bone ("Shot 28" below). A fractured modifier is in no
   shot: not established, and unreadable likewise.

**The reads** (`shots_read_the_copied_mods_or_say_unreadable`): 7 of the 9
plain-form equipment shots read as their copy (both amulets, both rune
gloves, the ring, the belt, the jewel), and the rest are unreadable, never a
different item: the quarterstaff's `of the Parasite` suffix (a suffix the
copy gives no tier) has no modifier in the quarterstaff data, so its line
is not accounted for; and the gloves with the unrevealed modifier. Of the
Alt shots, the amulet reads as its copy and the rune gloves are unreadable
(a lost value).

Two findings changed the matcher:

- **An item can carry a tier its item level does not allow in the data.**
  The rune gloves (item level 43) have `Gleaming`, tier 5 of `Adds # to #
  Physical Damage to Attacks`, whose data item level is 46; reading tiers
  from item-level-filtered data, the plain line `Adds 5 to 9` fit tier 6
  alone and the read came back as a different item. The matcher now counts
  every tier of the variant, and a modifier whose id and values are the
  item's keeps the item's tier (the modifier is unchanged); new values that
  fit two tiers stay unreadable.
- **A reducing modifier's range runs high to low** in the copy: the belt's
  `12(15-10)% reduced Charm Charges used`, best to worst (the owner,
  2026-10-29). `ch-item` reads it (the belt's copy parses and joins), the
  matcher drops it like any range, and a tier holds a value between its
  bounds in either order.

**Shot 13: the rare belt Live 1 could not read** (measured on the owner's
screenshot `13-belt-plain` and its copy, 2026-10-29). In Live 1's first run, hovering
a rare `Utility Belt` (item level 77: a charm slot line, a requirement, a
flask implicit, two prefixes and a suffix) logged the tooltip as
unreadable, a line not accounted for. The owner's screenshot of the same
hover, with the app's overlay drawn at the top centre, reproduced it on
this machine: the locator found one box (its header's top at row 148, the
body from column 98 to 791 and down to row 488 by hand; the locator's box
runs on to row 831 over the dark stash, as for shot 01), the overlay was
not in it, and OCR returned the two name lines and seven lines below. Each
line was measured by taking it out of the read in turn: only without the
requirement line did the read classify as unchanged. The class line
(`Belt`), the charm slot line (a property, by its name), the implicit and
the three modifier lines were all accounted for. OCR had read the
requirement line's first word as two broken pieces, six letters for eight,
while its colon, `Level` and the value came back intact; the key match on
the line's first words could not place it. Why OCR broke that word here and
not on the other shots is not established (the line lies over the stash
grid's slot numbers in this shot). The matcher now also accounts for a
requirement line by what follows its last colon, `Level` and its value,
then only attributes with their values, whatever came before it; without
the colon, or with any other word after it, the line stays unaccounted for.
That leaves one named case open: a requirement line that carries `(unmet)`,
the form the item's copy writes for an attribute the character does not
meet (`89 (unmet) Dex`, `docs/RUNTIME_DATA_MODELS.md` § "Item text
(Ctrl+Alt+C and Ctrl+C)"). If OCR breaks that line's first word and reads
an `(unmet)` after its colon, neither the key match nor the fallback places
it, and the item reads as unreadable, never as another item. No shot's
tooltip read the word (question 3: the requirement lines read without it),
so whether the game ever draws it there is not established.
`the_belt_shot_reads_unchanged` (in `tests/shots.rs`) failed on the code
before the fix and passes after it.
`a_belt_with_charm_slots_and_a_flask_implicit_reads_unchanged` (in
`tests/matcher.rs`, no screenshot) builds a belt of the same shape, its own
name and values, and was green before the fix: the belt's line content, as
the game writes it, was never the cause. It is kept as a pin, with the
measured form of the requirement line (the first word broken, the rest
intact) and its negatives added. With shot 13, 8 of the 10 plain-form
equipment shots read as their copy.

**Shots 08 and 13 after the 1.0 data** (measured on the same shots,
2026-12-23). The 1.0 data refresh moved tiers, so two of these pre-1.0
copies hold rolls outside the range their tier has now: the belt's
`Virile` life prefix (100 to 119 then, 120 to 139 now, so its value lies in
tier 4) and the jewel's energy shield prefix (10 to 20 then, 12 to 18 now).
The copy's affix name still gave the held tier, while the matcher let an
unchanged modifier keep its tier only when the value fitted it, so the belt
read as changed and the jewel as unreadable. A modifier with the held item's
id and values now keeps the held tier whatever the range says, and 8 of the
10 read as their copy again. The quarterstaff is still unreadable, now
because its critical hit suffix, a flat bonus in the copy, is not in the
data in that form. Whether the 1.0 game shows an item from before it with
its old rolls and tiers is not established: these copies were all taken
before 1.0.

**Shot 28: a revealed modifier, in a wide window** (measured on the owner's
screenshot `28-rare-helmet-revealed-plain.png` and the item's copy,
2026-12-27). It is the helmet of Live 2 after its reveal (§ "Live 2: the
reveal labels in the game" below), hovered without Alt over the inventory: the
first shot of a 1.0 tooltip, and the first of a revealed desecrated modifier.
The client is 3440 x 1417. The tooltip is 714 x 381, its corner at 2420, 600,
and whole, 306 pixels or more from every edge.

- **The revealed desecrated modifier** has its line among the others, in their
  blue (135, 135, 254). What marks it is a dark green bar behind it across the
  tooltip's whole width, 29 pixels high (y 915 to 943), clearest at the two
  ends and almost black behind the text. No other line has one. The line says
  neither prefix nor suffix, nor a tier, which the copy does (`{ Desecrated
  Prefix Modifier "…" (Tier: 3) }`). OCR read it right, bar and all.
- **The crafted suffix** beside it has no bar and a paler blue (184, 218, 241).
- **An unrevealed one**, for comparison, on the gloves of
  `09-rare-gloves-desecrated-plain.png` (2026-10-29, the only item seen with
  one, a prefix): the row of green glyphs stands last among the modifiers, 27
  pixels high, without a bar, and the line that names the Well of Souls comes
  last of all, under a divider, in the gray of the class line (127, 127, 127).
  OCR returns nothing for the glyphs and reads that line whole. It says that
  there is an unrevealed modifier, never on which side. An unrevealed suffix's
  tooltip is in no shot.
- **The gaps between lines** below the header. From the bottom of one line to
  the top of the next, on the boxes OCR gives them, the shots' tooltips have
  at most 24 pixels at 1440, and 66 where the unread glyphs lie. On the pixels
  of these two shots the widest are 22 and 67.

Live 2 could not read this tooltip. The reader and the matcher, run on the
shot, gave three causes, one behind the other:

1. **The box ran on to the copy's bottom.** The locator ends a box where the
   scene turns bright; under this tooltip lies the dark inventory, so the box
   went from row 600 to 1417 and was called cut, though the last line ends at
   about 970. The lines tell the two apart: a tooltip that goes on below the
   edge has a line close to it. So a box that reaches the bottom is cut only when its
   last line ends within 120 pixels of it at 1440 high (`CUT_MARGIN`), well
   over the widest gap above (since shot 29, below: and no line has a wider gap
   under it, whatever the scene shows further down). That the game always keeps a tooltip inside the
   window is not established, so the check stays.
2. **OCR read the class line short**, `HELM` for `HELMET`, also with the box
   ended in the right place. With the header left out of the crop it reads the
   line whole; why is not established. The line right under the name lines now
   also counts as the class line when it is a beginning of the class's name of
   four letters or more, without a number.
3. **The matcher refused every item with an unrevealed modifier**, by design,
   and that was the gloves' message in Live 2 too.

With all three changed the shot reads as its copy, and against the item before
the reveal as exactly the change the copy shows
(`the_revealed_helmet_shot_reads_as_its_copy`). The gloves of shot 09 read, in
the plain form, against the item before the bone as the change to their copy
(`the_unrevealed_gloves_shot_reads_after_the_bone`); with Alt held OCR loses a
value and they stay refused. With shot 28, 9 of the 11 plain-form equipment
shots read as their copy, and the control, OCR of the whole image, found 4 of 4
modifier lines on it. Live 3 then tried both hovers in the game, on another
helmet: the one after the bone was read, with a flicker, and the one after the
reveal was refused, for other causes than these three. They come next.

**Shots 29 to 32: why Live 3's hovers were refused** (2026-12-27). In Live 3 the
build of commit `93057ac` refused a rare helmet (a Cryptic Helm) at three points
of one craft. Four of the owner's screenshots of that session joined the set, all
of a client of 3440 x 1417, plain form: `29-rare-helmet-before-plain.png` before
any step, `30-rare-helmet-unrevealed-plain.png` after the bone,
`31-rare-helmet-revealed-well-plain.png` after the reveal with the item still in
the Well of Souls, and `32-rare-helmet-revealed-inventory-plain.png` after it in
the inventory. The copies beside 29, 31 and 32 are the item's own; 30's is
constructed, 29's with the unrevealed prefix added as the game copies one. The
app's own reader, Windows' OCR and the matcher were run on them against the
item as it was before each step.

1. **Before any step** (shot 29): **measured**. OCR reads every line of the
   tooltip right. But the tooltip has no lower border and lies over the dark
   inventory, so the located box runs on from its last line (its bottom at y 832
   of the client) to the bottom of the copy (1417), and in that stretch OCR reads
   the inventory's gold count, at y 1147. It crosses the box's middle column, so
   the reader hands it over as a line of the tooltip. No modifier has it, and the
   whole read is refused, at every step: `a line it does not know`.
2. **The flicker after the bone**: **reproduced in a simulation only**. Which
   line caused each refusal in the session is not established: no screenshot
   shows one, and the log of that build names no cause. Shot 30 itself reads
   right; the gold count is there too, and OCR did not return it in that frame.
   In a scratch run before the change, with slow waves of brightness added below
   the tooltip, as the panel's animated ground might give, 14 of 60 frames were
   refused with the session's reason, 11 for the gold count and 3 for the
   helmet's own icon read as a word, only about 50 pixels under the last line. So
   1 and 2 are most likely one cause, text of the scene now and then counted as
   the tooltip's. The log line of a refusal names its cause since; in Live 4 none
   named this one (below).
3. **After the reveal** (shots 31 and 32): **measured**. OCR reads every line
   right, and against the copy taken afterwards both read as unchanged. Against
   the item that waited for its reveal the matcher's guard for a summed hybrid
   refused them: `the lines read more than one way`. The base can roll a hybrid
   of Armour and Evasion with Mana. The helmet held another hybrid,
   `prefix-increased-armour-and-evasion-2`, whose first line has the same words
   and a value the first one could have, and the revealed plain Mana carries the
   second line. It cannot hide there: a reveal removes nothing, the held modifier
   was read with exactly its old values, and a hybrid under it would have changed
   them. That takes the tooltip to show a shared line as one sum, which is not
   established (question 3 above); if it shows both lines, the hybrid is read as
   itself unless OCR loses the one it shares.

**The gaps, measured on every equipment shot** (OCR's boxes, pixels at 1440;
`a_tooltips_lines_stand_as_close_as_measured` prints and holds them): two lines
of one tooltip are at most 24 apart, but for a line OCR does not read between
them: the row of glyphs of an unrevealed modifier. In the plain form it stands
over the note, and the gap is 66 (09 and 30); the Alt form of 09 draws it among
the prefixes, and the gap there is 52. (Corrected 2026-12-28: this note had taken
the 52 for a line of values that OCR dropped. None is missing at that place.) From
the last line to the scene's first: 92, 102, 127 and 201 to the key hints, 320 to
the gold count of 29.

**What changed.** The lines from one that stands clear of the line above it to
the last are the scene's when none of them could be the tooltip's own (a line of
a modifier the base can roll, a header, one of the item's own lines, or the
unrevealed note): with a gap over 120 always, with one from 40 to 120 only when
what is left holds every modifier the item held, with its tier and values. After
a step that can remove nothing, with every held modifier read as it was, the
hybrid's guard no longer refuses beside a held line that the hybrid could not
leave as it is. Each of the four shots then reads right at the steps it was
hovered at (`the_live_3_helmet_shots_read_at_their_steps`). In the committed form
of the simulation (`the_live_3_helmet_reads_whatever_shines_below_it`, 20 waves
on each of shots 29, 30 and 32) 21 of the 60 frames held text of the scene that
would have been refused before, 20 far below the tooltip and one near, and all 60
read right. With these shots 12 of the 15 plain-form equipment shots read as
their copy.

**In the game since** (Live 4, below; measured): none of that session's four
refusals names a line far below the tooltip, and one hover of about 37 seconds was
read without a refusal. That does not show that this rule kept the reads good. The
session's build did not log when it left text out, and the build of Live 3,
without the rule, also read for 30 seconds before its first refusal. The shots and
the simulation carry the rest.

What the rule can hide is in the guide ([`README.md`](README.md#known-limitations),
*What the watch cannot read*).

**Shot 33: why Live 4's hover before the bone was refused** (2026-12-28).
`33-rare-helmet-rarity-before-plain.png`, plain form, the same client of 3440 x
1417, is the rare helmet of Live 4 before any step. In the copy beside it the
modifiers are the item's own; the lines above them are written from the picture.
The app's own reader, Windows' OCR and the matcher were run on it against that
item.

1. **The cause: measured.** OCR reads every line right. One of them, `18%
   increased Rarity of Items found`, is worded the same as a prefix and as a
   suffix, and 18% lies in T1 of both. A plain tooltip names neither a side nor a
   tier, so it cannot tell the two apart: the lines have two readings, and the
   refusal is the log's of that session word for word.
2. **Not the cause: measured.** The helmet's crafted modifier, from an essence by
   the owner's word, reads the same in both readings.
3. **At which steps** (static reading of that build's matcher, then run on the shot
   at each kind of step): refused where the app knows no bound for the step (a bone
   before its note shows, a transmutation, an alchemy, a fracture, a manual step)
   and where the step can take one modifier and add one (a Chaos Orb, a Perfect or
   special essence, an alloy); read where it can only add or only remove, at the
   bone once its note shows, and at the reveal.

Words that belong to two modifiers of one class (static reading of the class
data): 18 cases. Rarity on helmets, amulets and rings is a prefix and a suffix,
both ordinary and of two families, so an item can hold both. The other 15, on
weapons, traps and jewels, are an ordinary modifier and one that only a
desecration gives.

*What changed.* Of several readings the one in which less happened to the item
wins, so the item exactly as the craft holds it beats every other, at every step.
Of several left, those that the step cannot leave go: more changes than it can
make, more modifiers on a side than the item can hold, a new modifier beside
another of its family, or one that the step cannot add. The shot now reads as
unchanged at every kind of step (`the_live_4_helmet_reads_before_the_bone`).
**Measured on the shot, not tried again in the game.** With it 13 of the 16
plain-form equipment shots read as their copy.

Three more things came up while that was changed, on **made-up tooltips over our
own data alone**; none was seen in the game (2026-12-28):

- *A modifier that only an essence or an alloy adds* (215 over 27 classes) was not
  known to the matcher. An item that held one was refused at every step (205 of
  them) or its line was taken for another modifier (10). Now each reads as held at
  every step (`every_modifier_only_an_essence_adds_or_worded_twice_reads_as_held`),
  and 214 read when a step that uses an essence, an alloy or a liquid emotion and
  takes a modifier off lands them. The one left is Adaptive Alloy's on sceptres,
  in the words and the family of an ordinary suffix.
- *The item read after such a step* lacked the mark that says its new modifier is
  crafted. It now equals the grab
  (`the_item_read_after_an_essence_equals_the_grab`).
- *A modifier that starts with the class's name* (one each on bows, daggers and
  traps) was taken for the line that names the class, so an item that held one
  read as having lost it (`a_modifier_that_starts_with_the_class_name_is_read`).

What stays refused, and what the first rule costs, is in the guide (*What the
watch cannot read*).

**The order of the modifiers** (measured). The plain form draws the ordinary
modifiers, then a revealed desecrated one, then the crafted one (28, 31 and 32);
the row of glyphs of an unrevealed one stands after them all (09 and 30). The Alt
form groups them by side (02, 04 and 09), the glyphs among the prefixes (09, whose
unrevealed modifier is a prefix).

**What OCR loses in the Alt form** (measured, 02, 04 and 09, the only shots of
it). Eleven of their lines have a value with its range. Three of them start with a
percentage and its range, and OCR gives no number for any of the three, though the
range is on the screen. It reads the numbers of all eight others. An implicit is
known by its words alone, so 02, whose such line is its implicit, still reads as
its copy. A prefix or a suffix is not: an item with such a one is refused with Alt
held (`the_alt_form_loses_its_percentages`, on 04). The refusal is right. The line
has a modifier's words and none of its value, and taking it for the held modifier
would hide the very change a Divine Orb or a Chaos Orb made.

**Tried and left** (negative results):

- *Finding the tooltip's lower edge in the pixels.* Tried on all shots: over the
  inventory the lines of its grid score as high as the edge does.
- *Keeping only lines centred in the box.* The item's icon is centred too.
- *Dropping every line nobody knows.* A modifier the data lacks would vanish, and
  the item would read as another one.
- *Dropping every far line in the reader.* The reader does not know the item, so
  it cannot tell the end of the tooltip from a line OCR lost in its middle.
- *Noise as the cause of the flicker.* Random noise in place of the waves changed
  no read, 40 of 40 frames.
- *A larger picture for OCR, to save the numbers the Alt form loses.* Enlarged 1.25
  to 2.5 times, the three Alt shots gave none of the three lost numbers back.

Not observed in the shots: a black copy, a tooltip cut by the window's
edge, a tooltip over a bright scene (every body ended over the dark stash
or a dark panel), and a unique item. The locator and the reader are also
tested on synthetic tooltips drawn the same way
(`locator_finds_a_synthetic_tooltip`).

### Live 1

Measured 2026-10-29, 14:28-14:53Z (times UTC), with the M6 workorder's
Live procedure 1 on its second run (capture
`.claude/workorders/crafting-helper-m6-ocr-overlay-live-1.md`; the session's
store kept outside the repository). The first run, capture
`crafting-helper-m6-ocr-overlay-live-1-attempt-1.md`, was ruled
instrument-blind and counts for nothing here but the belt of shot 13. The
build was the release exe of commit `0ca9d7f8` (the `round-3` fix, "the
pages wait for the app state at start"; SHA-256 `E00E2B8D…8EE8`), run as
its own process beside the game with a store folder of its own. An earlier
start of the same run, on the build before that fix, left the main window
blank (its pages asked for the app's state before it existed) and was
stopped; the rerun from the build is what follows. The app sent the game
nothing; the owner hovered, held Alt and used the orb by hand.

The game's client read as 2560 x 1440 (`watch: game window 2560x1440`,
each time it came in front), the physical resolution the owner gave for
the shots, so the app's copy sees physical pixels. The owner grabbed a rare
belt with `Ctrl+Alt+C` then `Ctrl+Alt+X` while in the game, picked four
targets and accepted the route `fill-desecrate-exalt`; its first step was a
plain Exalted Orb for the cold resistance suffix.

The checks, each against the capture's `## Checks`:

- **build**: pass. The exe was the one built at that commit, and its
  `start:` line named the session's store.
- **ocr-ready**: pass. `watch: on (OCR en-US)` when the game first came in
  front with the craft guiding.
- **control**: pass. `qt-capture`'s OCR self-test passed on this machine
  before the session, and, in the game, hovering the crafted belt with
  nothing used read `watch: tooltip unchanged`: the copy, the locator and
  the OCR saw this tooltip in this session, the positive control for every
  read below.
- **overlay-shown**: pass. `overlay: placed top-center` and `overlay:
  shown`; the owner saw the step over the game at the top middle.
- **overlay-hides**: pass. Leaving the game logged `overlay: hidden (game
  not in front)`, coming back `overlay: shown`; the log shows the same
  pair at each switch of window in the session.
- **other-item**: pass. Hovering an item of another kind read `watch:
  tooltip another item`, and no outcome was applied.
- **screen-outcome**: pass. After the Exalted Orb, the hovered belt read
  `watch: tooltip changed` and, about 1 s later, `craft: miss at fill (from
  the screen)`: a real miss, read from the screen with no grab, and the
  overlay showed the miss branch's next step. The last `unchanged` read
  before it was 6 s earlier; when within those 6 s the orb went on is not
  timestamped. A grab after it logged `craft: grab matches the screen` and
  applied nothing a second time.
- **watch-off**: pass, on the driver's ruling. Turning the watch off logged
  `watch: idle (screen watch off)`; the next minute line counted 2 copies
  and the one after 0. The driver ruled the first window began 5 s before
  the switch, so its 2 copies fell before it; the minute line gives no time
  per copy, so that placement is the driver's inference.
- **end-hides**: pass in substance, on the driver's ruling. Ending the
  craft logged `craft: ended` and `watch: idle (not guiding)`, but not
  `overlay: hidden (not guiding)`: the overlay was already hidden because
  the game was not in front, and the app logs a change only. No `overlay:
  shown` followed, and the owner confirmed the panel stayed hidden back in
  the game.
- **hotkey-in-game**: the `Ctrl+Alt+X` grab reached the app with the game
  in front (`grab from the shortcut: 20 lines`, and 22 lines later); the
  paste fallback was not needed.
- **busy-minute**: the `watch: minute:` lines from the start of guiding to
  the watch going off. With the game in front and no tooltip in view, a
  minute held 61 to 98 copies at 3.2 to 5.0 s busy, about 50 ms for a copy
  and its locating. With tooltips hovered, the busiest minutes were 82
  copies, 19 OCR reads and 7.9 s, and 73 copies, 13 OCR reads and 8.1 s:
  up to about 8 s of copy and OCR in a minute. A minute with the game out
  of front, or the watch off, counted 0 copies and 2 or 3 ms busy.
- **alt-held**: not observed. The tooltip states read in the seconds Alt
  may have been held were `unreadable`, `unchanged` and `none`, but neither
  the owner's reply nor the log gives a time for Alt, so no state is tied
  to it.
- **read-latency**: not observed as defined (from the owner's reply to the
  outcome line): the outcome was logged before the reply arrived, and the
  reply carries no time. What the log does give is the 1 s from `tooltip
  changed` to the outcome, above.

Not observed in this session: a black copy (`watch: black`), a `watch:
tooltip covered by the overlay` line, an unexpected change, and an
`error: watch:` line. Hovering between items also toggled `another item`
and `none` a second or two at a time, without any outcome. The owner's
remarks on the app from this session went to the post-Live fix batch and
are recorded with the app, not here.

## Reveal window (Well of Souls)

The window at the Well of Souls that offers the modifiers an unrevealed
desecrated modifier can become: first what the game's code says of it, a
**static reading**, most of it of an exe from before 1.0; then what the
owner's screenshots of the current game show, **measured** on their pixels
(§ "What the screenshots show" below), and which of the readings held; then
what the app's labels, and the hover that follows a reveal, did in the game (§
"Live 2: the reveal labels in the game" and the two sections after it); last,
**computed** from the app's data and not measured in the game, which tiers the
options have when nobody says which item they are for (§ "The tier without the
item"), and what the labels that rest on it did in the game (§ "Live 5: tiers
without a craft"). The facts alone are in
[`docs/RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md) § "Reveal window
(Well of Souls)".

**What was read.** Two copies of `PathOfExile.exe`, both on the owner's
machine only:

| Copy | File date | SHA-256 starts | Read |
|---|---|---|---|
| the older exe | 2026-10-19, before 1.0 | `984e7bb2` | names and code (it is the copy the local Ghidra project holds) |
| the installed exe | 2026-12-24 | `23fcca71` | names, and which code refers to them, on 2026-12-26 |

The names had first been looked for in an exe of 2026-12-18. The installed
file has been replaced since and no copy of that one was found, so nothing
below rests on it.

**The instrument and its control.** The Ghidra MCP's string search finds
nothing for the window's name, and that empty answer counts for nothing: the
control, the same search for `default_mouse_cursor`, which both copies hold,
is empty too, because the project's string table lists only the names of
imported libraries and functions. A scan of the file's bytes for the names
in UTF-16 did see the control, once in each copy, and nothing for a made-up
name; it found the window, `UnveilingWindow`, and its parts
`mod_selection_frame`, `mod_selection_layout`, `unveiling_description` and
`item_popup_frame` in both. The code that refers to those names was then read
by address in the older exe. For a re-run, with Ghidra's image base
`0x140000000`: one option is built at `0x140daa7e0`, the options are filled
in at `0x140db1e50`, one is selected at `0x140db1c30`, an option updates
itself at `0x140dabed0` and plays its reveal at `0x140dabfe0`, and the reroll
part is built at `0x140da9ac0`. These are findings for that one file, never
for code that ships.

**What the older exe does** (static reading, exe of 2026-10-19):

- **One text control per offered modifier.** The window is handed a list and
  makes one option for each entry. No number of options is written into that
  code, so three is not a limit it sets.
- **An option's text is the modifier's stat lines**, values filled in, one
  under the other in a small-caps style, and for some modifiers one extra
  line. Its width is limited to a little less than the option's own art, so a
  long line can be expected to wrap (inferred from the limit, not seen).
- **No tier, level or roll range is passed to that text.** Two things keep
  this from being "none is shown": the extra line's words, and a wording put
  around the whole text that depends on a two-way property of the modifier,
  come from the game's data files and were not read.
- **Selecting recolours the text; hovering was not seen to.** A left click
  selects an option. One is selected at a time, and it gets other art and the
  highlighted text colour, with a sound. Hovering changes a state of the
  option's art only. An earlier reading of the same exe had hovering recolour
  the text; read again on 2026-12-26, the highlighted colour was found in the
  selection and in the reveal's animation, not in the hover.
- **Holding Alt switches a display mode of the option's text.** What the mode
  shows was not read.
- **Each option plays a video of its own when it is revealed**, numbered by
  its place in the list, while its text blends between the two colours.
  Whether anything keeps moving behind the text afterwards was not read.
- **The reroll is a part of its own**, with a background, a button and a
  count.

**What the installed exe shows** (static reading of names, exe of
2026-12-24): the window, its parts, the option's art and the reroll's
background are still named. Gone are the names of the selected option's art
and of the per-option videos. The two text colours have new names,
`VeiledModAbyssNormal` and `VeiledModAbyssHighlighted`, and no reference to
either was found in the code that builds or selects an option (the first is
used by the reroll part, the second by another window). A data table,
`VeiledModArt`, is new. So the window was reworked, and none of the older
exe's behaviour may be assumed for the current game.

**The owner's first screenshot, 2026-12-26.** This is the owner's description
of a scaled image (2560 x 1440 shown at 2000 x 1125, compressed), and it is
evidence of layout only: no coordinate, colour or OCR behaviour is taken from
it.

- A centred window under its title, the item's picture below the title, three
  options stacked as rows in one panel, and a Confirm button under the panel.
- The top row was lit green, the other two were grey. Why it was lit is not
  established, so a lit row says neither "chosen" nor "best".
- Small caps, some words underlined. No tier and no reroll button in view.
  The app's guide overlay, at top-center, did not cover the window.
- The item was the owner's Vaal Mitts (the owner's word, the same day). The
  options, by their ids in `data/classes/gloves.json`, were
  `desecrated-suffix-to-strength-and-intelligence`, `suffix-to-dexterity` and
  `suffix-increased-attack-speed`. By their values and that data they are T1
  of 1, T3 of 9 and T3 of 4; the game printed none of this. One exclusive
  modifier beside two ordinary ones is one observation, not a rule.

The full-size original was found later that day and is kept with the tooltip
shots, outside the repository, as `19-reveal-first.png` (2559 x 1439, one
pixel short each way); it is measured below with the others.

### What the screenshots show

Seven screenshots of the installed game (English client), all of 2026-12-26,
kept with the tooltip shots outside the repository. Three
reveals: the owner's Vaal Mitts (19), a Plate Belt (20 to 22 and 24) and a
Slipstrike Vest (23 and 26). 19 to 24, without 23, are 2560 x 1440; 23 and 26
are the game in a 1920 x 1080 window, copied with its title bar. The control
came first: Windows' OCR (en-US) of each whole shot, with no locator, read
every word, the numbers aside, of all 18 options shown, the underlined and
the green ones too (`ocr_reads_the_options_control`; a word counts when a
line read within that option's own text has one at least 0.8 alike it, and
the test itself asks only for more than half of an option's words). The
values are checked by the tiers they give, below. So OCR reads this window.

**The panel** (measured on the pixels, client pixels). The lengths at 1080 are
three quarters of those at 1440, to the pixel's rounding. Both sizes are 16:9,
so these shots alone do not show whether the client's height or its width sets
the scale. A wide window in Live 2 does: the height (§ "Live 2: the reveal
labels in the game").

| | 2560 x 1440 | 1920 x 1080 |
|---|---|---|
| frame, outer edge | 699 x 340 | 523 x 255 |
| its top left corner | 931, 647 (`19-reveal-first.png`); 487, 647 (`21-reveal-a-options.png`, 22, 24) | 366, 485 (`23-reveal-a-alt.png`, `26-reveal-b-1080p.png`) |
| the frame's thickness | 7 | 5 |
| one option's row | 685 x 108 | 514 x 81 |
| line to line in an option of two lines | not seen | 22 |

- **Place.** The window is centred in 19 and stands 444 pixels further left
  in the others, where the inventory is open. Its height on the screen is the
  same. So the place has to be searched for, never assumed.
- **Rows.** The options are rows of equal height that fill the frame's whole
  inside, with nothing between them. Three rows in each of the three
  reveals. A row is as high for an option of two lines as for one of one.
- **The rest of the window**, from the frame: the title's plate 278 x 47, 374
  above it and 210 from its left edge, the close button right of the plate,
  and the Confirm button 227 x 53, 9 below the panel's inside. The item's
  picture stands between the title and the panel. All of these lie in the
  same places at both sizes.
- **Text.** Only the option's own stat lines with their values, in small
  caps, each line centred on the panel. **No tier, no level, no range and no
  other line** in any of the six shots. The longest line is 430 of the
  row's 685 pixels, so none was seen to wrap. The one option of two lines (26,
  last row) is a modifier of two stat lines.
- **Underlined words** are the names of game terms (attributes, an ailment, a
  damage type, a defence), and not all of those have the line: life has none.
  The line stands 3 or 4 pixels below the letters, 2 pixels thick at 1440 and
  1 at 1080, and costs OCR nothing. What pointing at such a word shows is not
  established.
- **Light.** A click turns the row green, ground, edges and text, and the
  Confirm button gold (24, and the owner's word). In 19 row and button have
  the same colours to a tenth, so that row had been clicked: green says
  "selected", not "best". Pointing at a row only lifts its gray, text and all,
  by at most 12 of 255 on the belt (22 against 21; the owner: "gray") and 13
  on the vest (23 against 26).
- **Rows not touched**, per reveal, each row compared 4 pixels inside its
  edges. The belt: pixel for pixel the same in 21, 22 and 24, taken over three
  and a half minutes. The vest: 23 and 26, about as far apart, differ in both
  such rows, by at most 4 of 255 in 3% and 6% of their pixels. The cause is
  not established (Alt held in 23, the way that shot was taken, or the game).
  So no movement was seen behind the options once they are out, but an
  untouched row is not always the same picture, and nothing may rest on that.
- **Alt** adds nothing that shows: in the panel 23 differs from 26 in the row
  pointed at and by the little just given. That Alt was held rests on the
  owner's word, which was the same for the belt.
- **Before the reveal** (20) the window has the same title, a line of
  instructions, a `REVEAL` button and no panel.
- **Closing and reopening** the window without confirming brought the same
  three options (the owner's word, the belt).
- **After Confirm** the belt's copy holds the option as `{ Desecrated Suffix
  Modifier "of the Wrestler" (Tier: 8) }`, a normal-pool modifier, at the
  tier the crafting helper's data gives for the value the window had shown.
  Before it, the copy named the hidden suffix `"of the Veil"`, where a hidden
  prefix is `"Veiled"`.
- **What was offered**, by the ids in `data/classes`: one exclusive modifier
  and two ordinary ones on the gloves and on the belt, and three ordinary
  ones on the vest. So a set need hold no exclusive one. On the belt and the
  vest, whose copies name the hidden modifier's side, all three were of that
  side. The gloves' three were all suffixes; which side was hidden there was
  not recorded.

**Which static readings held.** In these shots: one text for each option and
no fourth thing in the panel; the stat lines with their values and no tier,
level or range; a click that changes the row's art and text colour, while
pointing does not recolour the text. What did not show: an extra line on an
option, or a wording around its text. In the older exe both depend on the
modifier, so nine options without them do not show that they are gone. Nor
did any effect of the display mode Alt switches. Not testable on still images:
the videos and the blend while the options appear.

**How the app reads it** (`ch-watch`, `reveal_window.rs`). The cue is the
panel's frame: a side is a line where a band 7 pixels thick is brighter than
the dark lines along both its edges. Over the height of one row, the weakest
of its top, left and right side shows over 90% or more of its length in the
six shots, and nothing in the fifteen tooltip shots or in 20 gets past 69% at
1440 and 71% at 1080 (`nothing_else_comes_near_the_frame`). No picture from
the game is stored. The rows come from the panel's height, a whole
number of rows, and from the dark line where two rows meet, which is there
whatever a row's light; that, never the number three, is what makes a set
complete. Then OCR reads the title (or, with the title covered, the button)
and the panel's inside.

An option that OCR reads only in part is left unread instead of taken for a
shorter modifier. How many lines a row has and how far each reaches is
measured on the ink. So is the number of words in each line, because the box
Windows' OCR gives a line spans a word it lost inside: on a wand, `+3 to Level
of all Fire Spell Skills` (tier 2) without its `Fire` is another modifier's
whole text at tier 1. Two words stand further apart than any two letters. In
pixels without a letter, on the 20 lines of the six shots and on 55 modifier
lines of the tooltip shots, which have the same letters
(`words_stand_further_apart_than_letters`):

| | lines | between two letters, at most | between two words, at least |
|---|---|---|---|
| 1440 | 58 | 5 | 7 |
| 1080 | 17 | 4 | 5 |

A line whose words read are not as many as its words in the ink is unread,
also when OCR ran two words together or took one apart; none of the 20 lines
was. Every word of 19, 24 and 26 taken from what OCR read, one at a time and
with the line's box left as it was, left its option unread
(`a_word_lost_inside_a_line_leaves_its_option_unread`). At 1080 one pixel
separates the two gaps, so with letters not seen in these shots they may meet.
An option where they do is unread, unless two of its words stand that close
and OCR loses a word of the same line: only then do the counts agree.

**The reads** (`tests/reveal_shots.rs`): all 18 options of the six shots
settle on one modifier at one tier. The fifteen tooltip shots and 20 read as
no reveal window, and their tooltips read as before. The two shots of Live 2
have joined the lists since, with the same result: the three options of
`27-reveal-wide-options.png` settle, and shot 28 shows no reveal window. With the app's badges
drawn in the rows and beside the panel, nothing read changes.

**Time**, release build, on the owner's machine, which was not idle, one read
of the whole client once it is copied, OCR included (median of 5,
`examples/shot_timings.rs`):

| Shot | With the text | of it OCR | Only whether it is there |
|---|---|---|---|
| `19-reveal-first.png` | 76 ms | 46 ms | 28 ms |
| `21-reveal-a-options.png` | 69 ms | 39 ms | 21 ms |
| `22-reveal-a-hover.png` | 111 ms | 75 ms | 33 ms |
| `24-reveal-a-selected.png` | 92 ms | 64 ms | 23 ms |
| `23-reveal-a-alt.png` | 45 ms | 28 ms | 16 ms |
| `26-reveal-b-1080p.png` | 44 ms | 32 ms | 16 ms |
| `20-reveal-a-closed.png`, no options yet | 58 ms | 0 ms | 52 ms |

The slowest single read was 119 ms. Without the window, the look for tooltips
in the same copy is part of the time. The copy itself is not (about 50 ms
with the locating, § "Live 1" above).

**Not established**: the window during and after a reroll, and where the
reroll's button and count stand (the owner had no Omen of Abyssal Echoes
active, so that check was not run); what pointing at an underlined word
shows; a line too long for its row; a reveal of any other number of options
than three, which is also what is documented
([`crafting-slots-spec.md`](../models/crafting-slots-spec.md),
`desecrate-adds-unrevealed`); the picture while the options appear; any client
language but English; and any window size or screen shape but the three
measured (the third, 3440 x 1417, in Live 2, below). At another the app scales
the lengths by the client's height, as at those three; that this holds there
too is an assumption. Where it is wrong, on a 16:10 screen say, the panel is
not found or not called complete, and there are no labels or no pick. One
screenshot of the options at that size would settle it.

### Live 2: the reveal labels in the game

Measured 2026-12-27, 10:53-11:22Z (times UTC), with the workorder's Live
procedure 2 (capture
`.claude/workorders/crafting-helper-desecration-reveal-live-2.md`; neither it
nor its screenshots are in the repository). The build was the release exe of
commit `6a0ad05`, version 1.0.8 (SHA-256 `ec9f9d5d…5c0cc1`), with a store
folder of its own. The app sent the game nothing: the owner grabbed, revealed,
chose, confirmed and used the orb by hand. The targets, the route and the
switch were set in the app's own window by the agent that ran the session.

Two rares, each with a hidden desecrated prefix: a pair of gloves (Blacksteel
Gauntlets) with the game at 2560 x 1440, and a helmet (Champion Helm) with the
game in a maximised window on a 3440 x 1440 monitor, whose client is 3440 x
1417.

The checks, each against the capture's `## Checks`:

- **build**: pass. The exe was newer than the last change to the app, and its
  `start:` line said 1.0.8.
- **control**: pass. `grab from the shortcut: 20 lines` with the game in
  front, a path known to work since 1.0.
- **tiers-shown**: pass. The gloves' three options logged as `reveal: options
  T6/6, T6/9, T3/9`, and the same three stood on the labels.
- **pick-or-reason**: pass. On the gloves no option was a target and the
  route's chance was not known, so none said `Best`: the log had `reveal: no
  pick (no difference)`, and the watch line said to reroll if the omen is
  active and else to take any, and why. The helmet showed the other case:
  `T4/6, T3/6, T3/7`, then `reveal: pick option 3 (target)` and `Best` on it.
- **placement**: pass, judged at 2560 x 1440. The labels stood beside the
  panel, 8 pixels right of the frame, each within 4 pixels of the height of
  its option's text, none over a text or the Confirm button. On the helmet
  they stood inside the panel, at the right end of the rows, 33 pixels clear
  of the longest text and level within 3. The owner liked the first better.
  The wide window was not the cause (measured with the app's own locator on the
  session's screenshots): the app tried the rows first, and the
  gloves' longest option reached 9 pixels into the room a label needs there,
  while the helmet's options were shorter. Beside the panel comes first since
  (`labels_stand_beside_the_panel_when_there_is_room`, on the places measured
  in the wide window and the panel's at 2560 x 1440). Live 3, later the same
  day, showed it so in the game at 3440 x 1417.
- **hides-after**: pass. `reveal: badges hidden (window gone)` after the
  Confirm, and the owner saw them go.
- **tier-matches-grab**: pass. The option taken on the gloves was labelled `T3
  of 9`, and the item's copy then said `(Tier: 3)`. The helmet, too: `T3 of 7`
  and `(Tier: 3)`.
- **off-hides**: pass. With *Label the reveal options* off, the helmet's
  options were on the screen with no label, and the log had no look for the
  window in those six minutes. Switched on with the same options open, it had
  `reveal: looking`, the window and the options within a second or so: the
  control that shows the switch, and nothing else, had kept it quiet.
- **stop-clean**: pass. `stop`, and the process ended by itself. The one
  `error:` line of the session, the overlay's window no longer valid, fell in
  the last twenty seconds, while the agent was closing the app and had sent
  the overlay's window a close message by mistake; that this caused it is
  inferred.
- **reroll**: not run. The owner had no Omen of Abyssal Echoes.
- **one-each-side**: pass, one try. A Greater Exalted Orb with Omen of Greater
  Exaltation as the only active omen (the owner's word), on the helmet with two
  prefixes and two suffixes, added one prefix and one suffix; the four others
  kept their values. What that does and does not show is in
  [`crafting-slots-spec.md`](../models/crafting-slots-spec.md),
  `greater-one-each-side`.
- **ultrawide**: not run as written, since the client never was 3440 x 1440.
  At 3440 x 1417 the app looked, found the window and read all three options,
  with the labels level. What that shows of the scale is next.

**The height sets the scale**, measured for this one wide window. The frame
was measured in the session's screenshots by the same signature as before, a
band 7 pixels thick between two dark lines (`27-reveal-wide-options.png` is
the wide one); run the same way on `21-reveal-a-options.png`, the measurement
gave the 699 x 340 of the table above.

| Client | Frame, outer edge | Its top left corner | If the width set it |
|---|---|---|---|
| 2560 x 1440 (gloves) | 699 x 340 | 487, 647 | the same |
| 3440 x 1417 (helmet) | 687 x 335 | 940, 637 | 939 x 457 |

1417 is 0.984 of 1440, and 0.984 of 699 x 340 is 688 x 335. The place follows
the height as well: with the inventory open, as in both, the window stands 437
pixels left of the middle of the wide client, and 0.984 of the 444 measured
above is 437. Not tried: a client of 3440 x 1440, a 16:10 one, and one
narrower than 16:9.

The rest of the wide window agrees, measured on the same screenshot in client
pixels: the rows run from x 947 to 1620 with their edges at y 645, 751, 858 and
964, so 673 x 106 or 107; the title's plate is 273 x 46 at 1147, 269, the close
button stands right of it to x 1460, and the Confirm button is 224 x 52 at 1172,
974. 0.984 of the lengths at 1440 (685 x 108, 278 x 47, 227 x 53) is each of
these to a pixel. The options' texts lie between x 1078 and 1490.

**What the game showed besides**, measured:

- **Lines.** The gloves' first option has two lines, 29 pixels apart at 1440.
  The helmet's first two have two each, 29 pixels apart at 3440 x 1417. The
  same measurement gave 22 on the 1080 shot 26, as in the table above.
- **What was offered**, by the ids in `data/classes`: on the gloves
  `prefix-increased-armour-and-evasion-2`, `prefix-to-maximum-mana` and
  `prefix-adds-to-lightning-damage-to-attacks`; on the helmet
  `prefix-increased-armour-and-evasion-3`,
  `prefix-increased-armour-and-evasion-2` and
  `prefix-increased-armour-and-evasion`. Three each time, all ordinary, all of
  the hidden modifier's side. So of five reveals two held an exclusive one.
- **After the Confirm** both copies had the option taken under `{ Desecrated
  Prefix Modifier "…" (Tier: 3) }`, where the gloves' copy before had
  `"Veiled"`.

**Beside the checks:**

- **The hover after the reveal was not read, on either item.** The gloves gave
  `Can't read the item (an unrevealed or fractured modifier)`, the helmet
  `Can't read the item (it may be cut off at the window's edge)`, though its
  tooltip stood whole on the screen, well clear of every edge
  (`28-rare-helmet-revealed-plain.png`). The log does not say what the reader
  saw; run on that screenshot the same day it gave the three causes of § "Item
  tooltip on screen", "Shot 28", since changed (and in Live 3 the hover after a
  reveal was refused again, for another cause: "Shots 29 to 32" there). A grab of the helmet was taken, and the guide went
  on: `craft: miss at
  reveal`, since the option taken was a target, but not the one the step had
  aimed at.
- **The window was lost for a moment** twice, and found again within a second
  or so: on the gloves before any options were read, on the helmet between two
  readings of the same options. Why is not established.
- **Cost.** A whole minute with the options open and the game mostly in front
  counted 86 to 106 copies, each a look for the window, 53 to 58 OCR reads,
  and 5.3 to 6.9 s busy.

Not observed: a tie, an option it could not read, one that does not fit the
item, labels with no room or under the guide overlay, and any reveal of other
than three options.

### Live 3: labels beside the panel, and no grab

Measured 2026-12-27, 15:11-20:46Z (times UTC), with the workorder's Live
procedure 3 (capture
`.claude/workorders/crafting-helper-desecration-reveal-live-3.md`; neither it nor
its screenshots are in the repository). The build was the release exe of commit
`93057ac`, version 1.0.8 (SHA-256 `dbdf53b9…3a3830`), with a store folder of its
own. The app sent the game nothing: the owner grabbed, used the bone, revealed,
chose and hovered by hand; the targets and the route were set in the app's own
window by the agent that ran the session.

One rare helmet (Cryptic Helm) with one prefix and two suffixes, in a window whose
client is 3440 x 1417. The route was `essence-desecrate-double-slam`; its first
step is the bone, here with Omen of Sinistral Necromancy.

The checks, each against the capture's `## Checks`:

- **build**: pass. The exe was newer than the last change to the app, and its
  `start:` line said 1.0.8.
- **control**: pass. `grab from the shortcut: 21 lines`.
- **labels-beside**: pass. `reveal: options T3/3, T5/7, T10/10` and `reveal:
  badges shown`. In the screenshot the three labels stand right of the options'
  frame, each level with its option, over no option's text and not over Confirm.
  They lie partly over the ornaments outside the frame.
- **reads-after-reveal**: **fail**. Three hovers after the reveal, two with the
  helmet still in the Well of Souls and one of 22 seconds in the inventory, were
  each refused from start to end: `the lines read more than one way`. No `craft:`
  line followed, the guide stayed at the reveal, and the app never held an item to
  compare with the copy.
- **stop-clean**: pass. `stop`, and the process was gone.
- **reads-after-bone**: pass. `craft: hit at desecrate (from the screen)`, with no
  second grab.

**Beside the checks**, measured:

- Before any step the same helmet was refused in five hovers, and no good read of
  it is in the log: `a line it does not know`.
- After the bone the hover read well for 30 seconds without a break. Then came 7
  refusals in 17 seconds, with good reads between them, and the watch line changed
  back and forth with each.
- That build's log had one line for every refusal, `watch: tooltip unreadable`,
  which names no reason; the reasons here are from the app's page.
- No option was a target, the route's chance was not known, and the app named none:
  `reveal: no pick (no difference)`, and on the watch line `take any option`. The
  owner took the one with the lowest tier, as the easiest to remove later, and
  asked that the app name a best before the choice.

The causes are in § "Item tooltip on screen", "Shots 29 to 32": of the refusals
before any step and after the reveal **measured** on the session's own screenshots;
of the flicker **reproduced in a simulation only**, since no screenshot shows one
of those refusals, so what caused each of them is **not established**.

### Live 4: the hover again, and a best without a target

Measured 2026-12-28, 11:10-11:41Z (times UTC), with the workorder's Live
procedure 4 (capture
`.claude/workorders/crafting-helper-desecration-reveal-live-4.md`; neither it nor
its screenshots are in the repository). The build was the release exe of commit
`b9d97e9`, version 1.0.8 (SHA-256 `4f80f183…7da22b`), with a store folder of its
own. It had what was changed after Live 3, and none of what "Shot 33" (§ "Item
tooltip on screen") says changed. The app sent the game nothing, as in Live 3.

One rare helmet (Trapper Hood, item level 80) with one prefix and two suffixes, one
of them crafted, from an essence by the owner's word; the same client of 3440 x
1417, the same route and the same omen on the bone. The owner had no Omen of
Abyssal Echoes.

The checks, each against the capture's `## Checks`:

- **build**: pass. The exe was newer than the last change to the app, and its
  `start:` line said 1.0.8.
- **control**: pass. `grab from the shortcut: 17 lines`.
- **reads-before**: **fail**. The first hover, with nothing used yet, was refused
  for its whole 9 seconds: `the lines read more than one way; 2 readings: …`. The
  two readings differ in one modifier, the helmet's Rarity, a T1 prefix in the one
  and a T1 suffix in the other; its copy says suffix. What the craft already holds
  settles that now ("Shot 33"). That was checked by running the app's reader,
  Windows' OCR and the matcher on this session's own screenshot of the refused
  hover. **It was not tried again in the game.**
- **reads-after-bone**: pass. `craft: hit at desecrate (from the screen)`, with no
  grab.
- **best-offered**: pass. `reveal: options T3/6, T6/10, T5/6`, then `reveal: no
  target, option 3 unless rerolled (easier to remove)`. No option was a target; the
  second had a target's modifier below its floor. The watch line named option 3 as
  the easiest to remove later, and in the screenshot its label said `Best if no
  reroll`. The owner took it.
- **reads-after-reveal**: pass. `craft: miss at reveal (from the screen)`, with no
  second grab. The app's item then had the modifiers, sides, tiers and values of
  the copy taken afterwards.
- **no-flicker**: **not-run**. The procedure then asked for one hover of 90
  seconds. The longest without a break was about 37 seconds, after the bone: no
  refusal in it, in the log or on the watch line, and the minute line written during
  it had 62 tooltips and 62 OCR reads, so the picture under the OCR kept changing.
  The owner calls about 30 seconds enough, and the procedure asks for that since. By
  itself this proves little: in Live 3 the build before the change also read for 30
  seconds before its first refusal.
- **stop-clean**: pass. `stop`, and the process was gone.

**The four refusals in the log**, all of the session:

| Time | When | Its reason in the log | On the watch line |
|---|---|---|---|
| 11:31:04Z | before the bone | two readings, the Rarity a prefix or a suffix | yes |
| 11:33:17Z | as the bone was read, just before `watch: tooltip changed` | the same | no |
| 11:37:29Z | after the reveal, between two good reads of one hover | `a line is not accounted for; line 5 of 9, 6 px below the one above, words 3, numbers 0, nearest prefix-increased-evasion-rating-3 at 100 of 100` | no |
| 11:38:23Z | after the reveal, the last read of a hover | the same as at 11:37:29Z | no |

So the watch line held steady through three refusals, because a refusal waits
before it shows. **That the line held steady does not show that those reads were
right**: they were refused.

- *At 11:33:17Z* the cause is the one of the first refusal, since the log has the
  same two readings (measured). Whether the bone's modifier was on the item by then
  is not established.
- *After the reveal* the refusal was right: a line had a modifier's words and none
  of its value. **It fits the tooltip's Alt form**, which is an inference. In the
  plain form that line of this helmet, `16% increased Evasion Rating` of the
  revealed prefix, is the sixth and not the fifth, since the plain form draws a
  desecrated modifier after the ordinary ones, 9 to 12 pixels apart; the Alt form
  groups the modifiers by side, a line under one with a range stands 6 to 7 pixels
  below it, and a line that starts with a percentage and its range is what OCR loses
  there (all measured on the shots). A made-up Alt form of this helmet with its two
  such numbers left out gave that build's log line word for word; the plain form
  with the number left out gave `line 6 of 9, 11 px`.
- **Not established**: that Alt was down at those two moments, or that the game's
  option to always show that form was on. Nobody saw them, and there is no picture.
  The log says `, Alt form` at the end of such a line since.

The helmet's crafted modifier read the same in both readings of the first refusal,
so it was not the cause (measured). It is one that helmets can also roll. The item
had no modifier that only an essence or an alloy adds, and the reader has met none in
the game.

### The tier without the item

*Show tiers without a craft* (1.0.9) gives each option its tier with no item
grabbed. **The rule and every figure here are computed from the shipped data
(`data/classes/`, the game's 1.0.1), not measured in the game**; the last
table says which of it was also run on the owner's screenshots. What a session
in the game showed of it is the next section, "Live 5".

**The rule** (`ch-watch`'s `without_item.rs`). The window names no class,
base, level or side (measured, above). It shows the item's picture, which the
app does not read; whether that could tell the item was not tried. What
decides an option's tier beside its text is the item's class, its base variant
and the hidden modifier's side; call the three a *home*. All options of one
window are for one hidden modifier. The rule takes them all to be of that
modifier's side, so they have one home, and it is one of the data's 112. That
they are of one side was measured only on the four reveals whose hidden side
was known: the belt, the body armour, and the gloves and the helmet of Live 2.

1. For each option, every home whose reveal may offer this text at these
   values, as an ordinary or a desecrated modifier, with the tier and the
   number of tiers it has there. A modifier that only an essence adds is none.
2. Only the homes that every option read fits are kept. An option that is
   unread narrows nothing.
3. An option's answers are its different tiers, each with its count, over the
   kept homes. All of them are named.

A text is matched as a craft's is, and never less strictly: exactly, or word
for word with no other text that might be meant. Otherwise the option is
unread.

**Why the item level is not needed.** It says which tiers an item can roll,
not which tier a value is. A tier is the one whose range holds the value on
that base variant, and the count is the modifier's number of tiers there at
any level. A craft's labels rest on the same: the tier in the item's copy
after the Confirm was the one the data gives for the value in the window, on
the belt and on both items of Live 2 (measured, above).

**What an answer is worth.** The item's own home fits all its options when
they are read right and the data gives that home every modifier and tier the
game offers there. Then the true tier is among the answers, and one answer
alone is the tier. **That the data is complete in this sense is not
established.** A text, or a roll, that no home has is unread and does no harm.
One that the item's own home lacks and another has does: the own home is out
for the whole set, so either no home is left and there are no labels, or the
tiers are another item's, and any of the options can have one tier and a wrong
one. Nothing in the window tells. A value misread as one that only other homes
have does the same. `a_gap_in_the_items_own_home_can_give_one_wrong_tier`
shows it by taking Strength out of the amulets. A guided craft knows its home,
and there such an option is no fit and changes no other.

**How often one tier is left.** `most_options_of_a_set_have_one_tier` draws,
from a fixed seed, 40 sets of three different modifiers of each home, each
modifier by its weight and its tier by the tier's (a tier without a weight
counts 1), and prints:

| The three options | Homes | Options | One tier | Two | More |
|---|---|---|---|---|---|
| all ordinary | 112 | 13,440 | 79.4% | 17.5% | 3.1% |
| one desecrated, two ordinary | 81; the other 31 have no such set | 9,720 | 91.7% | 7.5% | 0.9% |

That a reveal draws its options so is an assumption, so the shares say how far
the texts of different items overlap, and not how often a player will meet two
tiers. To run it again:

```sh
cargo test --manifest-path apps/crafting-helper/Cargo.toml -p ch-watch --locked --test reveal -- --nocapture most_options_of_a_set_have_one_tier
```

**The five recorded reveals**, by the ids in `data/classes`, each at the tier
its item gives, in the order of the window
(`the_recorded_reveals_give_their_tiers`, at 20 rolls of those tiers each).
The screenshots named gave the same answers, read by the app's reader with the
item never asked (`every_reveal_shot_gives_its_tiers_without_an_item`,
2026-12-29); the gloves of Live 2 are on none of the shots that test reads:

| Reveal | The options and their tiers | Without the item | Screenshots |
|---|---|---|---|
| Gloves, a suffix | `desecrated-suffix-to-strength-and-intelligence` 1, `suffix-to-dexterity` 3, `suffix-increased-attack-speed` 3 | T1 of 1, T3 of 9, T3 of 4 | 19 |
| Belt, a suffix | `desecrated-suffix-reduced-ignite-duration-on-you` 1, `suffix-life-regeneration-per-second` 3, `suffix-to-strength` 8 | T1 of 1; **T2 of 8 or T3 of 9**; **T7 of 8 or T8 of 9** | 21, 22, 24 |
| Body armour, a prefix | `prefix-to-physical-thorns-damage` 7, `prefix-increased-evasion-rating` 8, `prefix-increased-evasion-rating-2` 2 | T7 of 7, T8 of 8, T2 of 6 | 23, 26 |
| Gloves of Live 2, a prefix | `prefix-increased-armour-and-evasion-2` 6, `prefix-to-maximum-mana` 6, `prefix-adds-to-lightning-damage-to-attacks` 3 | T6 of 6, T6 of 9, T3 of 9 | none |
| Helmet of Live 2, a prefix | `prefix-increased-armour-and-evasion-3` 4, `prefix-increased-armour-and-evasion-2` 3, `prefix-increased-armour-and-evasion` 3 | T4 of 6, T3 of 6, T3 of 7 | 27 |

The belt has two answers twice because boots could offer the same three
options, at other tiers of fewer. Its labels read `T1 of 1`, `T2 or T3` and
`T7 or T8`.

**Not established**: that a reveal's options are always of one side,
whether the data holds every modifier a reveal can offer, and
how often two tiers are left in play (one option of the six in Live 5).

### Live 5: tiers without a craft

Measured 2026-12-30, 11:48-12:12Z (times UTC), with the workorder's Live
procedure 1 (capture
`.claude/workorders/crafting-helper-idle-desecration-tiers-live-1.md`; neither
it nor its screenshots are in the repository). The build was the release exe of
version 1.0.9 (SHA-256 `35137044…40c505`), built from commit `2debddf`, with a
store folder of its own; the one later change to the app, `2110cbb`, is to
comments alone. The app sent the game nothing: the owner grabbed, revealed,
chose and confirmed by hand. The switch was turned in the app's own window by
the agent that ran the session, who also read the labels' words off the owner's
two screenshots.

Two items, a pair of gloves and a helmet, each with a hidden desecrated prefix,
with the game at 2560 x 1440. No craft was started. The gloves were grabbed
once, for the control; the helmet never was.

The checks, each against the capture's `## Checks`:

- **build**: pass. The `start:` line said 1.0.9, and the watch was `idle (not
  guiding)`.
- **control**: pass. `grab from the shortcut: 21 lines`, a path known to work
  since 1.0.
- **off-reads-nothing**: pass. With the switch off and, by the owner's word, the
  gloves' options open, the log had the grab and no look for the window. In the
  second the switch went on it had the window and the three options: the control
  that shows the switch had kept it quiet.
- **tiers-shown**: pass. The gloves' options logged as `reveal: options T6/7,
  T1/6, T4/9 or T5/10`, and the labels said `T6 of 7`, `T1 of 6` and `T4 or T5`,
  one for each option, right of the panel, none over a text.
- **no-advice**: pass. No label had a word beside its tier, and the log had no
  pick, no tie and no `no pick` line.
- **switch-off-hides**: pass. `reveal: badges hidden (off)` in the same second as
  the switch, then no `reveal:` line for the 11 seconds it stayed off. Switched
  on again with the options still open, the labels were back about a second later.
- **hides-after**: pass. `reveal: window gone` and `reveal: badges hidden (window
  gone)`, in the same second.
- **tier-matches-copy**: pass. The option taken on the gloves was labelled `T1 of
  6`, and the item's copy then said `(Tier: 1)`.
- **second-item**: pass. The helmet's options logged as `T1/10, T5/9, T7/7`, with
  the labels `T1 of 10`, `T5 of 9` and `T7 of 7`. The first was taken, and the
  copy said `(Tier: 1)`.
- **idle-cost**: pass, next.
- **stop-clean**: pass. `stop`, the process gone within 4 seconds, and no error
  line in the whole log.

**What the looks cost**, from the `watch: minute:` lines, on one machine:

| Minute ending | The reveal window | Copies, each a look | Found it | OCR reads | Busy |
|---|---|---|---|---|---|
| 12:06:34Z | open; the game not in front for 8 s | 91 | 91 | 53 | 5,550 ms |
| 12:07:54Z | open | 105 | 105 | 60 | 6,197 ms |
| 12:08:54Z | open, then closed | 73 | 39 | 24 | 4,155 ms |
| 12:09:55Z | closed | 54 | 0 | 0 | 3,399 ms |
| 12:10:55Z | closed | 55 | 0 | 0 | 3,252 ms |
| 12:11:55Z | closed, then open; the game not in front for 3 s | 64 | 27 | 23 | 3,878 ms |

So a minute without the window came to about 3.3 s busy, some 60 ms a look, and
no OCR; a minute with it open to about what Live 2 counted while guiding. The
owner had been asked to use the stash, the inventory and a vendor in the two
closed minutes; which of them were open is not recorded. In 108 of those 109
looks the search ended at `no panel sides`, in one at `no panel top`: none took
anything for the window. A line of 17 copies, written when the switch went
off, is left out.

**The window was lost for a moment** twice on the helmet, as in Live 2: once
before its labels, and once with them up, when they went and were back about two
seconds later. Why is not established.

**What this does not show.** Both options taken had a label with one tier, and
both were tier 1. The one label with two, of the six, was on an option not taken,
so whether its true tier was one of the two is not known. The copy names no
number of tiers, so it does not check the `of 6` and the `of 10`. Not observed: an
option it could not read, a set that fits no one item, labels with no room, any
item but gloves and a helmet, another size of the game's window, a reroll, and
any number of options other than three.
