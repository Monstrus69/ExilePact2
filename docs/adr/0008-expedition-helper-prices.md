# 0008: Expedition Helper takes its prices from the same exchange feed, through one shared rule, at every start

## Status

Accepted, 2026-12-28. Adds a second app beside
[ADR 0003](0003-crafting-helper-prices-from-the-exchange-feed.md), which goes
on deciding for Crafting Helper alone and is not superseded.

Superseded in part, 2026-12-29: the app no longer asks at every start without a
switch; it asks only with *Get prices* on, which is off by default
([ADR 0009](0009-expedition-helper-asks-only-when-switched-on.md)). The rest
stands.

## Context

Expedition Helper writes a value beside each Runeshape combination while the
player chooses one at an Expedition Remnant. Without prices it has nothing to
say. The owner asked, on 2026-12-28, for values from GGG's market API, read when
the app starts.

0003 settled where prices may come from, which hour to ask for and how
politely, for one app: Crafting Helper asks only while *Show average cost* is
on, which it is not by default, because its guide promises that nothing is sent
unless asked. It says nothing about an app whose whole purpose is the price, and
its price rule lived inside Crafting Helper.

## Options

1. **A part of Crafting Helper.** One app and one request for both, but the
   labels would need a request behind a switch that is off by default, and
   Crafting Helper watched the screen only while a craft was guided (until
   1.0.9, whose switch for tiers without a craft is off by default). Both were
   promises its guide made. The owner named a helper of its own.
2. **An app of its own with a copy of the price rule.** No shared code to
   move, but two copies of about 600 lines drift, and then two apps give one
   item two prices.
3. **An app of its own with prices from poe.ninja**, as other tools for this
   list do. The owner asked for GGG's own data.
4. **An app of its own on the same feed, through one shared rule.** The rule
   moves out of Crafting Helper, whose behaviour must not change by it.

## Decision

Option 4:

- **The same feed, the same hour, the same manners as 0003**: GGG's public
  Currency Exchange feed (`web.poecdn.com`) and nothing else, the hour before
  the last ended one, no retry, no polling, no cache of prices between runs.
- **One price rule for both apps**, the crate `ep-prices`
  (`apps/shared/crates/ep-prices`): the hour to ask for, whether an answer is
  the feed's, what an item is worth
  ([`crafting-cost-spec.md`](../models/crafting-cost-spec.md) § "From the
  answer to a price") and the leagues an answer names. Crafting Helper
  re-exports it under its old names, and its own tests, not edited, hold that
  its prices stayed the same.
- **A request of its own, under a name of its own**: `ep-net` has one function
  per app, and Expedition Helper's sends the `User-Agent`
  `ExilePact2-expedition-helper`, so GGG can tell the two apps apart.
- **Once at every start, without a switch.** The prices are the app, so there is
  nothing to leave off. One answer holds every league: the league picker and
  another league's prices are read from it, and choosing a league sends
  nothing.

## Consequences

- Starting the app contacts GGG's server, every time. The window and the guide
  have to say so; Crafting Helper's promise is untouched.
- With both apps in use, one hour can be asked for twice, once by each.
- After a failure, or with a clock that reads a time before the first hour the
  app asks for, there are no values until the next start. The window gives the
  reason.
- An app left open keeps the prices of its start and says which hour they are
  from and how old that is.
- A change to the price rule changes both apps and has to pass both apps' tests
  and the spec's cases.
- Whether one answer lists everything that traded in its hour is `not
  established`
  ([`price-feed-research.md`](../crafting-helper/price-feed-research.md)
  § "Measurements of 2026-12-28"). So the app says what the hour's data holds,
  never what was traded or is on sale.
