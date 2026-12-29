# 0009: Expedition Helper asks for prices, and for updates, only when it is switched on

## Status

Accepted, 2026-12-29. Ships with Expedition Helper 1.0.0. Supersedes only the
part of [ADR 0008](0008-expedition-helper-prices.md) that asks for prices "once
at every start, without a switch". Where the prices come from, which hour is
asked for, the one shared price rule and the request's own name stay as they
were.

## Context

0008 let the app ask GGG for prices at every start and gave no way to say no,
because the price is what the app is for. Before the first release the owner
asked for the opposite, on 2026-12-29: no internet traffic without specific
permission. The currency data is to be refreshed only when its setting is
switched on, the check for updates works the same way, and both are off by
default.

Crafting Helper has a switch for the same data, *Show average cost*. It asks only
when the app opens: switched on in a run it sends nothing, and says that prices
come the next time the helper opens
([ADR 0003](0003-crafting-helper-prices-from-the-exchange-feed.md)). The update
check of the family is a switch already, off by default, and does act when it is
switched on.

## Options

1. **Ask at every start and say so**, as 0008 decided. Values from the first list
   on, and a request nobody allowed.
2. **A switch as Crafting Helper's**, which acts at the next start. The family
   would behave alike, but a player who has just turned prices on would see
   nothing happen, and the owner asked for the switch itself to refresh them.
3. **A switch that asks when it is turned on, then once at each start.** What the
   player does is what sends the request. The help under the switch has to name
   both moments.
4. **The third with a refresh button or a timer.** Newer prices without a restart,
   and more traffic than was allowed.
5. **A question at the first start**, "May the app get prices?". A window in the
   way of an app whose other half works without an answer.

## Decision

The third, for prices, and the family's own switch for updates.

- ***Get prices*, off by default.** Only a saved `true` is a permission: a
  settings file without the key loads it off. With it off nothing is asked and no
  price is used, not even one that the app still holds.
- **Turning it on sends one request**, for the hour that 0008's rule gives, unless
  that would bring nothing new: a request is out already, GGG has answered for that
  hour, or GGG asked to wait for it or sent something that did not read. A request
  that got no answer is sent again.
- **Each start with the switch on sends one**, and nothing else does: no timer, no
  league, no list, no other setting, no failure.
- **One request at most is out at any time.** The decision to ask and the move of
  the switch are one step, and the request's own thread looks at the switch again
  right before it sends. Turned off before that, nothing goes out. Turned off
  while it is out, the answer is kept and not used until the switch is on again.
- **Looking at the list goes on without prices.** The labels say `No price`, and
  the note beside the list says where prices are turned on.
- **Updates as in the sister apps**
  ([`app-updates.md`](../app-updates.md)): *Automatically check for updates* is
  off by default and only checks; *Check now* asks once; only the install button
  downloads anything.

## Consequences

- With both switches off, and no button pressed in the section *Updates*, the app
  itself sends nothing. That is a statement about the app's own requests: WebView2,
  Microsoft's runtime that draws the windows, makes connections of its own, which
  no switch of the app governs, so no document may say that the computer sends
  nothing.
- A new player sees no value until he turns prices on. The labels' note, the prices
  line and the last list each say why.
- Two apps of the family treat a switch for the same data differently, on purpose.
  What is kept from Crafting Helper is that an answer already held is not asked for
  twice.
- Newer prices in a running app take turning the switch off and on once a later
  hour is out; 0008 left the next start as the only way.
- After a failure the player has the same two ways, the switch and the next start,
  and the prices line says which of them helps when.
- What is sent, and when, is held by two kinds of test: `eh-app`'s count every
  request in a fake, and `tests/test_expedition_helper_guard.py` reads the sources,
  so that nothing else in the app can send one.
