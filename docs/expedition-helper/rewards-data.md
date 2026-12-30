# Expedition Helper: the reward table, the combinations and the rune ratings

`apps/expedition-helper/data/rewards.json` holds one row per distinct reward
of a Runeshape combination: its name, its kind, the id GGG's Currency Exchange
feed knows it by or the reason it has none, the page that was read and the day
it was read. The developer tool `tools/expedition_helper/rewards.py` writes it;
the app only reads it. How the app gets from a row to a value:
[the guide](README.md) § "How a value is made".

Two more files stand beside it: `combinations.json`, the runes of every
combination ([below](#the-combinations)), and `rune-ratings.json`, the project's
verdict on each rune ([below](#the-rune-ratings)). The developer tool
`tools/expedition_helper/runes.py` writes the first and checks both.

Labels used below: **measured** (counted or read by the tool named beside it),
**static reading** (read in a file, never watched in the game), and **not
established**.

## Where the rows come from

- The rewards are the entries of
  <https://poe2db.tw/us/Runeshape_Combinations>, fetched on 2026-12-28. That
  page listed 324 combinations (Runes 134, Currency 93, Gems 59, Uniques 24,
  Alloys 14); the same reward in another quantity is one row here, which
  leaves 285.
- An item's id is on its own poe2db page. 43 rows reuse an id from
  `apps/crafting-helper/data/price-ids.json`, with the day it was read there;
  the other 157 linked items, the 29 gems and the 4 quest items took 190 pages.
- `fetch` reads robots.txt before anything else, sends one request at a time,
  3 s apart by default and never less than 2 s, and only to poe2db.tw. It asks
  for the combinations page again after 7 days and for an item page once. The
  cache is outside the repository, in
  `%LOCALAPPDATA%\ExilePact2\expedition-helper\poe2db-cache\`.
- `rewards.json` keeps only names, ids, addresses and dates: no pictures and no
  prices from poe2db. The runes of each combination are in `combinations.json`.

## Refreshing it

```
py -3 -m tools.expedition_helper.rewards fetch
py -3 -m tools.crafting_helper.price_feed probe <hour> --save "%LOCALAPPDATA%\ExilePact2\expedition-helper\feed"
py -3 -m tools.expedition_helper.rewards extract --market <the saved cx-<hour>.json>
py -3 -m tools.expedition_helper.rewards check
py -3 -m tools.expedition_helper.rewards coverage --market <the saved cx-<hour>.json>
```

`<hour>` is the unix time an hour starts at, and that hour must have ended at
least an hour ago; ask once. `extract` stops, with nothing written, on
anything it does not know: a new reward without a link, a new kind of link, a
page about another item, two rewards with one id. Look at what it names and
decide; do not loosen the rule.

## What a row says

| Kind | Rewards | What it is |
|---|---|---|
| `item` | 205 | a named item: orbs, alloys, fluxes, runes, sagas, uncut gems |
| `gem` | 51 | a skill gem (44) or a support gem (7) given as itself |
| `unique` | 24 | a kind of unique item, such as `Unique Ring`, not one item |
| `random` | 1 | `Random Currency` |
| `quest` | 4 | the four Boons, whose pages say `Quest Items` |

Only an `item` can have an id. A name carries no quantity, and is worded by
the game's own row templates (**static reading** of the client's strings, files
dated 2026-12-13): `<n>x <name>` for an item, `Skill: <name>`,
`Skill Level <n>: <name>` and `Support: <name>` for a gem. Whether a gem is a
skill or a support is read from the `Class` row of its page.

Two traps the tool handles, both **measured** on the pages of 2026-12-28:

- A page can open on something else with the item's name. Aldur's Legacy and
  three of the Boons open on a tab without an item id, so the id is read from
  the tab whose `BaseType` row is the reward's name, never from the open tab.
- poe2db writes one entry as `Greater Exalted Orb (Level 20) x3`. It links the
  same orb as the entry without a level, and the level is dropped.

## Coverage in one hour of the feed

**Measured** on 2026-12-28 with `coverage`, on one answer of the feed: the hour
1798480800 (2026-12-28, 18:00 to 19:00 UTC), league `Conquerors of Wraeclast`,
4,228 of the answer's 5,000 markets.

| Kind | Rewards | With an id | Listed | Traded |
|---|---|---|---|---|
| `item` | 205 | 200 | 190 | 183 |
| `gem` | 51 | 0 | 0 | 0 |
| `unique` | 24 | 0 | 0 | 0 |
| `random` | 1 | 0 | 0 | 0 |
| `quest` | 4 | 0 | 0 | 0 |
| all | 285 | 200 | 190 | 183 |

*Listed* means the id is one side of a market of the league; *traded* means one
of those markets had units on both sides. These count rewards, not how often a
Remnant offers them.

## What stays without a price, and why

- **No id, 85 rewards.**
  - 24 uniques and `Random Currency` name no one item, so there is nothing to
    look up.
  - 51 gems and 4 quest items: the 37 ids their pages give were looked for in
    the hour above, in every league and whatever folder an id stands in, and
    none was there. For the 7 support gems that look has a control: the same
    answer lists 88 other support gems, by their ids (counted in the saved
    file). For the 44 skill gems and the 4 quest items it has none: the answer
    lists no skill gem but the uncut ones and no quest item at all, which would
    look the same if the feed knew them by other ids. This is one hour's
    observation, and `extract` stops if a later hour lists one of them.
  - `Uncut Skill Gem`, `Uncut Spirit Gem` and `Uncut Support Gem` name no
    level. Every level is an item of its own with its own price, so a price
    here would be a guess.
  - `Krillson's Bay Key` and `Verisium Pile`: poe2db links no item for them.
    Its page for the key, asked for once by hand, answered HTTP 404.
- **An id, but not listed in that hour, 10 rewards:** Vision Rune with its
  Lesser and Greater forms, Lesser Charging Rune, and Thaumaturgic Flux of
  levels 6 and 8 to 12.
- **Listed, nothing traded, 7 rewards:** Aldur's Saga, Charging Rune, Warding
  Rune of Desperation, Warding Rune of Stability, and Thaumaturgic Flux of
  levels 5, 7 and 14.
- **Traded, but not against an Exalted, Chaos or Divine Orb, 1 reward:** Warding
  Rune of Courage. The price rule needs one of the three, so it has no price
  either, which leaves 182 rewards the hour can price.

The last three groups were counted in that one hour, and no other was counted.
The label for all three is `none in the hour's data`, which says what the answer
holds and not what was traded or what a reward is worth
([`ui-design.md`](ui-design.md) § "Why a row has no price").

## The combinations

`apps/expedition-helper/data/combinations.json` holds the 324 combinations of
the page above, as cached on 2026-12-28: the reward, named exactly as in
`rewards.json`, its quantity, and its runes from the first tile to the last.

- **Source and licence.** poe2db's page
  <https://poe2db.tw/us/Runeshape_Combinations>; its wiki content is CC
  BY-NC-SA 3.0, and the file says so. It holds names and numbers: no picture
  and no text of the game. The owner decided on 2026-12-30 that the app may
  ship it.
- **The quantity is null where the app expects a row without a number**: gems,
  uniques, `Verisium Pile` and `Random Currency`. Rows of the first three were seen
  without one: gems and `Verisium Pile` in screenshots, four kinds of unique in the
  app's log alone. For `Random Currency` it is **the app's assumption**: nobody has
  seen the row, and poe2db writes `5x`. If it is wrong, a row that shows a number
  says `Rune not read`, with `no combination of this reward and quantity` in the log.
  Any other reward without a number on the page is one of it.
- **A row can lack the quantity the file has.** The game writes `Uncut Skill Gem` without
  one (**measured**, 2026-12-30: one screenshot, read by the test
  `the_row_without_a_quantity_reads_in_the_session_shot`), while `1x Uncut Skill Gem
  (Level 19)` in the same list has one. The file keeps its 1. The app reads a reward
  without a price id from its name alone, and takes the only combination the reward has;
  each of the nine such items and quest rewards has just one. The two other gems without a
  level read without a quantity too, in the app's log alone
  ([research](expedition-helper-research.md) § "Live 5"); the key and the Boons were not seen.
- **Reward and quantity name one combination.** No pair is there twice
  (**measured** on that page; `extract` and `check` stop on one).
- **A rune is named twice on the page**, by the address its picture links and by
  the picture's title. `extract` stops when the two differ.

After a patch, refresh `rewards.json` first ([above](#refreshing-it)), but renew the
page with `py -3 -m tools.expedition_helper.rewards fetch --max-age 0`. A plain `fetch`
keeps a combinations page younger than 7 days: `extract` then writes the old
combinations again, and `compare` agrees with old data. Then:

```
py -3 -m tools.expedition_helper.runes extract
py -3 -m tools.expedition_helper.runes check
py -3 -m tools.expedition_helper.runes compare
```

None of the three sends a request. `extract` stops, with nothing written, on a
reward `rewards.json` lacks, a rune it does not know, a combination without
runes and two combinations with one reward and quantity. A new rune needs its
name in `RUNES` in `runes.py` and a row in the ratings. `compare` reads the page
again in memory and prints how many combinations of the shipped file agree with
it; it needs the cache, so it runs only on a machine that has fetched.

Not established:

- **Whether the game calls a rune what poe2db calls it**, for all but one. The names are a
  **static reading** of poe2db's page. `Fire` is **measured**: the game's own text calls the
  glyph that the app names so "Fire Rune" (2026-12-30, one screenshot,
  [research](expedition-helper-research.md) § "Live 4").
- **Whether the page is right for every combination.** In each of the 14 screenshots
  of an open list, which show 7 different lists, the rows that read all have, by this file, the same rune in the slot
  the game marks as fixed. That was measured in those screenshots; it is not a rule known of
  the game. `tests/test_expedition_helper_runes.py` holds the file to ten rows of three
  of them, the shots `carried-one`, `carried-fixed` and `carried-two` of 2026-12-30.
  The wider check is `the_table_agrees_with_every_glyph_in_the_shots` in `eh-watch`'s
  `tests/shots.rs`, which needs the owner's screenshots: it holds every glyph of the 108
  rows that read against the names in the table
  ([research](expedition-helper-research.md) § "How a rune gets its name").
- **How the game words `Random Currency`, a Boon and `Krillson's Bay Key`.** No
  such row was photographed. `Bait` is only in the key's combination, and poe2db
  shows it with the picture it uses for `Power`.

## The rune ratings

`apps/expedition-helper/data/rune-ratings.json` says, for each of the 34 runes,
whether it is worth passing on to later monsters. It is written by hand. **It is
the project's own judgement**, based on player guides and **not measured in the
game**; none of the guides is Grinding Gear Games'. The app shows the verdict and
its reason as its own word and names no guide. The sources are here and in the file.

| Verdict | Meaning | Runes |
|---|---|---|
| `take` | the best to pass on; every guide puts it at the top | Opulent, Power |
| `good` | worth it; every guide that rates it likes it, some with care | Death, Oath, Soul, Time |
| `avoid_if` | bad for the build in `condition` | Protective (ranged), Stone (physical), Bloodletting (leeching), Prismatic (elemental), Adaptive (one element), Vision (cursing), Ward (culling) |
| `risky` | a danger; two guides warn of it, none likes it | Toxic, Moon |
| `none` | no verdict: not sure, or nothing known | the other 19, Bond, Life and Rebirth among them |

**Why Bond, Life and Rebirth have none.** The guides contradict each other on
them, and nothing here settles it. Bond: one rates it great, two leave it out
because problems were reported. Life: one calls it fine, two mention poor loot, and
an excerpt of another calls it bad against a single target. Rebirth: one calls it
good and an excerpt of another worth having, two warn of extra time or danger. A
verdict the project is not sure of is not given (the owner's decision of
2026-12-30), so the app shows the name alone, as for a rune nobody rates. The three
rows keep their sources.

The guides. Four were read on 2026-12-30, and of the fifth excerpts only:

| Guide | Its own date |
|---|---|
| <https://raidrelay.com/poe-2-grand-expedition-farming> | updated 2026-12-30 |
| <https://epoe.io/blog/path-of-exile-2-expedition-guide> | patch 0.5.5e |
| <https://worstguidesever.com/poe2-remnants-verisium-guide> | patch 0.5.5h, 2026-12-10 |
| <https://www.aoeah.com/news/4989--poe-2-10-expedition-farm-guide-island-rumors-tablets-biomes-maps--atlas> | 1.0, 2026-12-22 |
| <https://conquestcapped.com/guides/path-of-exile-2/expedition-remnants-runes/> | not read |

conquestcapped.com refused the fetch (HTTP 403), so only a search engine's
excerpts of it were read. Its sources are marked `excerpt_only`, and no verdict
may rest on such sources alone: at least one has to have been read itself. The
excerpts may be from that page or from its tier list
(<https://conquestcapped.com/guides/path-of-exile-2/expedition-tier-list/>).

**To change a rating**, edit the rune's row: the verdict, for `avoid_if` alone the
`condition` (a few words in lower case that follow "avoid if") and the
`short_condition` (the same after "not if", where a label has little room), the
reason (one line in the app's own words that names no guide, with "may" for what
was not measured) and the sources, each with its
address, what it says in a few words of ours and the day it was read. Never copy
a sentence of a guide. `py -3 -m tools.expedition_helper.runes check` holds the
file to these rules, and `tests/test_expedition_helper_runes.py` lists the
verdicts agreed, so change them there too; the reasons are listed in the tests of
`eh-core`'s `runes.rs`. A longer short condition has to fit the rune column:
[`ui-design.md`](ui-design.md) § "Rune labels" has the widths. After a patch, read the guides again
and set the new dates.

Not established:

- **Whether any rating is right.** Two of the guides are older than 1.0.
- **Prismatic, Adaptive, Vision and Ward's culling** rest on raidrelay.com alone.
  So does Stone here; a search excerpt says the same of it, but which page it is
  from was not noted.
- **How far a rune carries, as an effect in the game.** The game states it: its own text for
  the lit rune in slot 2 of a Remnant's own bar says that the modifier in this slot is added to
  all monsters unearthed after this Remnant (one screenshot,
  [research](expedition-helper-research.md) § "Live 4"). In that Remnant's list, slot 2 of every
  row had both marks; that it is the same slot follows from its number and its glyph. Three
  guides agree, and aoeah.com says the next Remnant only. The text does not say which of the
  two marks means it, and nobody watched the effect. The app says "passes on" and no more.

## Not established

- **How the game words every row.** Seen in one session, on 2026-12-29
  ([research](expedition-helper-research.md) § "Live 2"):
  - In its screenshots: a `(Level 20)` gem entry shows as `Skill Level 20: <name>`
    (six rows), and `Animus Splinters` (page class `Meta Skill Gem`) as `Skill:`.
  - In the app's log alone: rows of `Unique Ring`, `Unique Belt`, `Unique Amulet`
    and `Rare Unique Item` read, each without a quantity. The log gives the app's
    own name for a row that read, so it does not show that the game's words are
    poe2db's to the letter. No such row was photographed.

  On 2026-12-30 a row of `Uncut Skill Gem` was photographed, without a quantity
  ([above](#the-combinations)).

  No row of `Random Currency` or of a quest item was seen. The app leaves a row it
  cannot match unread (`eh-core`'s `row.rs`:
  the nearest name has to be near and clearly nearer than any other, with the same
  `Lesser`, `Greater` or `Perfect` and the same numbers), so a wrong wording should
  cost a value and not show a wrong price.
- **Whether poe2db lists every reward**, or the ones the current patch offers.
- **Whether the feed's answer is complete.** This hour held exactly 5,000
  markets, and so did the hour 1798470000 read earlier the same day. The
  hour 1798549200 (2026-12-29, 13:00 to 14:00 UTC), which the app asked for in
  [research](expedition-helper-research.md) § "Live 3", held 4,869. A round
  number twice may be a cap that cuts the list, and an hour below it fits a cap
  as well as none, so "not listed" is not proof
  that an item cannot be sold. A cut could also take one of an item's markets
  and leave the others: its price would then rest on a part of its trades, and
  nothing would show it.
- **Why no Vision Rune is listed.** Their three ids were in neither of those two
  hours. Whether nobody listed one, the answer was cut, or poe2db's ids are out
  of date is open.
- **What `Krillson's Bay Key` and `Verisium Pile` are**, and whether the exchange
  lists them under an id nobody here has read.
