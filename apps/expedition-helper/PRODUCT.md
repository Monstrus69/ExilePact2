# Product

<!-- impeccable:product-schema 1 -->

> Expedition Helper's product brief, tracked, written before the app was built
> and brought in line with it on 2026-12-29, for its first release, 1.0.0. The app
> was tried in the game in two sessions on that day: an hour with the labels,
> before the switch *Get prices* and the section *Updates* were built, and a few
> minutes with *Get prices* and *Check now*. The rune labels came with 1.0.1, on
> 2026-12-30, and were tried that day for seven minutes and then for 82 minutes of play, where
> `Verisium Pile` read without a quantity and showed its rune. After that the reading of long
> rewards beside five runes changed: that was tried on screenshots only and has not been seen
> over the game. Nor has every verdict been seen there.
> Every fact below is taken from
> [`docs/expedition-helper/ui-design.md`](../../docs/expedition-helper/ui-design.md)
> and the owner's requests of 2026-12-28, 2026-12-29 and 2026-12-30. Where this brief and
> `ui-design.md` disagree, `ui-design.md` wins; there is no `DESIGN.md`, and
> `ui-design.md`
> with the family's `theme/` (a byte copy of the sister apps') is the one
> design source.

## Platform

web

## Stack

Tauri 2 desktop app for Windows 10 and 11 (64-bit); the UI is Svelte 5 and
TypeScript rendered in the Microsoft Edge WebView2 runtime; the app's logic is
Rust.

## Users

Path of Exile 2 players at an Expedition Remnant, choosing one of several
Runeshape combinations: each names a reward and a quantity, and which one is
worth the most is not on the screen. Nor is the name of the rune it passes on to
later monsters, which can make them richer or more dangerous. They look for a second or two, choose and
go on. The game runs in English.

## Product Purpose

Show what each combination is worth while the player chooses. When the
Remnant's list opens, a label beside each row gives the reward's value, the
price of one times the quantity, and the most valuable row is marked. Prices
come from Grinding Gear Games' public Currency Exchange data for the league the
player picked, once the player has turned them on. A row that cannot be priced says
why.

Beside it, second to the value, say which rune the combination passes on, and the app's
own verdict on it: take it, good, risky, or avoid it for one kind of build. Without a sure
verdict the rune's name stands alone, and a rune that did not read for sure gets no name.

## Operating Context

- **Two windows.** The labels: transparent, always on top, click-through, never
  focused, over the game, only while a list is open. The main window: 480 × 720
  by default, usable from 400 × 480, with the switches, the league, the prices
  line, the last list in words, the updates and the theme.
- The labels stand right of the game's panel, where the game also opens the
  hovered row's tooltip, so they step aside while the mouse is on the list.
- Often one screen, the game in borderless fullscreen; with a second screen the
  main window can stay open beside the game.
- What the panel looks like (sizes, colours, whether it shows that all rows
  were seen) was measured in the owner's screenshots at three window sizes:
  [`expedition-helper-research.md`](../../docs/expedition-helper/expedition-helper-research.md).
  How the labels look over it was seen in four sessions: at 2560 × 1440, 1920 × 1080
  and 3440 × 1440 (§ "Live 2" there) each stood beside its own row, clear of the
  list; with prices off, at 2560 × 1440 (§ "Live 3"), each said `No price` and the
  note said how to turn them on. The rune labels were seen at 2560 × 1440 alone
  (§ "Live 4", § "Live 5"): each stood level with its own row, right of the value label. Which
  of the verdicts' words were seen is in § "Live 5", under `verdict-words`.

## Capabilities and Constraints

- **Rust decides, the page renders**: every word on a label, a note and a line
  is Rust's.
- **Rune labels.** The marks on the runes are read from the screen by colour; the name comes
  from a table of all combinations built into the app, and only when the picture agrees
  with it ([ADR 0010](../../docs/adr/0010-expedition-helper-names-runes-from-a-table.md)). The
  app says "passes on" and never how far. The game's own text for the lit rune in slot 2
  of a Remnant's own bar says to all monsters unearthed after this Remnant. That slot had both
  marks in the list, matched by its number and its glyph; the effect was not watched
  (§ "Live 4" of the research).
- **Rune advice is the project's own judgement**, based on player guides and not measured in
  the game. The app is the final voice: it names no guide, and where it is not sure it gives
  no verdict (the owner, 2026-12-30). The documents name the sources. The advice never
  changes a value or `Best`, and it does not know the player's build or what he already
  carries.
- **Reads the screen only.** While the game is in front, one small spot is
  copied twice a second to see whether a list is open. While one is, the list's
  own area is copied instead, as often. Its text is as a rule read only when its
  rows changed, and now and then once more for the same rows: when a gold frame comes or
  goes whole, or when a look at the marks alone gives nothing. The app also asks
  Windows which window is in front and where the mouse pointer is. It reads no
  game memory and sends the game no key, click or movement.
- **Network: only with permission.** Two switches, both off by default. *Get
  prices* asks GGG's public exchange data (`web.poecdn.com`) for one hour when it is
  turned on, then once at each start. One answer covers every league; no timer, no
  refresh button, no saved prices. *Automatically check for updates* asks GitHub
  whether a newer version is out; so does *Check now*, once. With both off and no
  button pressed the app itself sends nothing (WebView2, which draws the windows,
  makes connections of its own).
- **Updates.** A newer version is installed only when the player presses its button,
  and only if it is signed with the project's release key, as in the sister apps
  ([`docs/app-updates.md`](../../docs/app-updates.md)).
- **Prices are an hour's, and old by nature.** The window names the hour and
  its age; a price made from few trades says so.
- **Not in this version**: a hotkey, the hideout's Runeshape Tome, the runes of a row
  that are not passed on, whether the player owns them or carries one already, a setting for
  the build, a switch for the rune labels, prices for uniques and gems.
- **Sizes.** Label type 14 px, 12 px where rows are tight, less only for an
  amount of six figures there (`ui-design.md` § "Sizes"); spacing on the 4 px
  grid.
- **Motion.** None on the labels; 120 ms control transitions in the window,
  none under `prefers-reduced-motion`.

## Brand Commitments

- **Two themes**, chosen in the main window: **Exile**, the default (neutral
  steel frame, charcoal masonry, Cinzel titles in antique gold, Alegreya Sans),
  and **Claude** (the family's earlier look: flat, square, small caps).
- The labels are Crafting Helper's reveal labels in shape, type and ground, so
  the apps read as one family.
- **Original work only.** Fonts under the SIL Open Font Licence and the
  family's own art. No GGG art, logos or fonts, and nothing copied from other
  people's tools for the same list.

## Evidence on Hand

- [`docs/expedition-helper/ui-design.md`](../../docs/expedition-helper/ui-design.md),
  the direction every page follows, with each state and Rust's words.
- [`docs/expedition-helper/design/review-direction.md`](../../docs/expedition-helper/design/review-direction.md),
  its critique and the decisions.
- [`docs/expedition-helper/design/review-pages.md`](../../docs/expedition-helper/design/review-pages.md),
  the audit of the built pages.
- [`docs/expedition-helper/design/review-release.md`](../../docs/expedition-helper/design/review-release.md),
  the critique of the two switches and the updates section, before they were built.
- [`docs/expedition-helper/design/review-runes.md`](../../docs/expedition-helper/design/review-runes.md),
  the critique of the rune labels, before they were built.
- [`docs/expedition-helper/rewards-data.md`](../../docs/expedition-helper/rewards-data.md),
  the runes of each combination and the sources of the rune advice.
- [`docs/expedition-helper/README.md`](../../docs/expedition-helper/README.md), the
  guide: privacy, what a look costs, known limitations.
- Crafting Helper's
  [`ui-design.md`](../../docs/crafting-helper/ui-design.md) § "Reveal badges",
  the pattern, tried in the game.

## Product Principles

1. The most valuable row is the one thing the eye lands on.
2. `Best` stands alone only when every row has a price and all were seen.
3. Refuse, never guess: another reward's price beside a row, or another rune's
   name, is the worst failure this app has.
4. No price is not no worth: say why.
5. Nothing is asked of a server before the player allows it, and beside each switch
   stands who is asked and when.
6. The game's own text, tiles and tooltip come first.

## Accessibility & Inclusion

Nothing is told by colour alone: words, a filled or an outlined plate, a
heavier edge. The last list in the main window says everything the labels say,
in a native table that follows Windows' text size. Native controls with visible
labels and a visible focus ring, contrast of 4.5:1 or more, no text under
12 px but for the one case above, usable at text 200 %.
