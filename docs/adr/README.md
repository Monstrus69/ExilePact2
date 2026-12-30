# Architecture decision records

A decision record says why a design was chosen over the alternatives that
were weighed at the time, so the reasoning outlives the working plan that
argued it out (plans are not kept in the repository; `AGENTS.md`
§ "Documentation & Instructions Maintenance").

Each entry is one file, `NNNN-<short-name>.md`, numbered in the order it
was written, with the sections `## Status`, `## Context`, `## Options`,
`## Decision` and `## Consequences`. An entry is not rewritten when the
decision changes: a new entry supersedes it, and the old one's status says
so and links the new one.

| Entry | Decision | Status |
|---|---|---|
| [0001](0001-crafting-helper-route-design.md) | Crafting Helper: blueprints may be state-ordered, planned from each side's free slots | Accepted, 2026-10-29 |
| [0002](0002-crafting-helper-weight-sources.md) | Crafting Helper: a placeholder makes its pool unknown; another source's weight enters row by row through `weight-overrides.json`, over a real poe2db weight only where a game patch's notes back the change; every chance says which weights it counted | Accepted, 2026-12-17 |
| [0003](0003-crafting-helper-prices-from-the-exchange-feed.md) | Crafting Helper: prices and league names come only from GGG's public Currency Exchange feed, one ended hour per open with *Show average cost* on (off by default) plus the league refresh's click; no retry, polling or cache; the hour asked is the one before the last ended one | Accepted, 2026-12-18 |
| [0004](0004-crafting-helper-short-chance-flexible-floor-three-units.md) | Crafting Helper: odds and chances are short with their basis on demand; "As high as possible" accepts the best tier a usable essence, alloy or liquid emotion gives; the cost is one total in Exalted, Chaos and Divine Orbs with its breakdown on demand | Accepted, 2026-12-18; superseded in part (the three units) by [0006](0006-crafting-helper-carried-cost.md) |
| [0005](0005-crafting-helper-no-limit-without-a-game-fact.md) | Crafting Helper: no crafting item is limited to a class, blueprint or route mode without a game fact behind it, and a route resting on a fact not established labels it; the reroll routes sort last by their `reroll` step, an essence-only route whose essence does not run on the item before them | Accepted, 2026-12-19 |
| [0006](0006-crafting-helper-carried-cost.md) | Crafting Helper: a cost is written as one amount carried between the orbs, whole Divine Orbs, then whole Chaos Orbs, then the rest in whole Exalted Orbs; an orb with no price that hour has no part | Accepted, 2026-12-22 |
| [0007](0007-crafting-helper-imaginary-base-search.md) | Crafting Helper: a base for a craft planned without an item is found by links only, cheapest first above a minimum weighted sum, with the start weights as the weight; one button per chosen base type; the planned targets are kept on the bought base | Accepted, 2026-12-23 |
| [0008](0008-expedition-helper-prices.md) | Expedition Helper: prices come from the same exchange feed as Crafting Helper's, through one shared rule (`ep-prices`), with a request and a `User-Agent` of its own, once at every start and without a switch; no retry, polling or cache | Accepted, 2026-12-28; superseded in part (at every start, without a switch) by [0009](0009-expedition-helper-asks-only-when-switched-on.md) |
| [0009](0009-expedition-helper-asks-only-when-switched-on.md) | Expedition Helper: nothing is asked without permission; *Get prices*, off by default, sends one request when it is turned on, unless GGG has already answered for that hour, and one at each start; *Automatically check for updates*, off by default, as in the sister apps; labels go on without prices | Accepted, 2026-12-29 |
| [0010](0010-expedition-helper-names-runes-from-a-table.md) | Expedition Helper: the rune a combination passes on is named from a shipped table, poe2db's list of combinations, that the picture has to agree with; no glyph is stored, and a rune in doubt has no name; the verdict on it is the project's own judgement, based on player guides, is left out where we are not sure, and never touches the price | Accepted, 2026-12-30 |
