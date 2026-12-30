# 0010: Expedition Helper names a rune from a table that the picture has to agree with, and gives its own verdict on it

## Status

Accepted, 2026-12-30. Ships with Expedition Helper 1.0.1.

## Context

At an Expedition Remnant each Runeshape combination is a row of runes and a reward.
The game puts a gold frame around the rune that goes on to later monsters, and blue
corners on the Remnant's fixed one. The owner asked, on 2026-12-30, that the app also say
which rune a choice passes on, and point out the best to take and the worst to avoid.

That needs three answers: which tile is marked, what its rune is called, and what is
thought of it. The marks are on the screen, by colour, and read cleanly
([research](../expedition-helper/expedition-helper-research.md) § "The marks on the
runes"). The name is not: a tile shows a glyph, and the list never writes a rune's name.
What a rune is good for is nowhere in the game's list either; player guides say it, and
they partly disagree.

Two rules of the project bound the choice. No game art goes into the repository
(`AGENTS.md` § "Legal"). And the app refuses rather than guesses: a wrong name beside a
row is worse than none, as a wrong price is.

## Options

For the name:

1. **Pictures of the glyphs, kept in the repository**, to compare each tile with. The
   direct way, and extracted game art in a public repository.
2. **Pictures learned on the player's PC.** Nothing is published, but something has to name
   them the first time, and that is the table of option 5. They would add no second source,
   and one error would last.
3. **The colour of the glyph.** It does not say which rune it is, nor whether it is passed on.
4. **Asking poe2db while the app runs.** Always the newest list, and a new request, which the
   app promises not to make ([ADR 0009](0009-expedition-helper-asks-only-when-switched-on.md)).
5. **A table shipped with the app**: the runes of every combination in order. The reward and
   the quantity, which the app reads already, name the combination, and the marked slot picks
   the rune. Such a table is out of date the day a patch changes a combination.

For a rune whose name is in doubt: **name it with a question mark**, or **say that it was not
read**.

For the advice: **a judgement of our own**, **the guides' word**, shown as theirs, or **the
name alone**.

## Decision

The table, checked against the picture; no name in doubt; and a judgement of our own, or the name
alone where we are not sure.

- **The names come from `combinations.json`**, all 324 combinations of poe2db's page, with its
  address, its date and its licence note. It has names and numbers, no picture and no text of
  the game. The owner decided on 2026-12-30 that the app may ship it.
- **The picture can only take a name away.** The row must have as many tiles as the combination
  has runes; every row must have one fixed tile, in one slot, with one rune there by the table;
  no tile of the list may look like the named one under another name, or unlike it under the same;
  and the row must have a gold frame wherever another row has one. The tiles are compared
  with each other, within one copy of the screen, and never with a stored picture.
- **Where a check fails, or a mark is unsure, the label says `Rune not read`.** No question mark
  and no likely name.
- **The verdict is the project's own judgement**, `rune-ratings.json`, written by hand. It is based
  on five player guides, each there with its address and the day it was read, and was not measured in
  the game. The app gives it as its own word, with a reason, and names no guide. The documents and
  the file name the sources.
- **Where we are not sure, the name stands alone**, the same as for a rune nobody rates. That holds
  for Bond, Life and Rebirth, on which the guides contradict each other.
- **The first form was the guides' word**, built and tried in the game on 2026-12-30: `guides
  disagree` and `called risky` on the labels, reasons that counted guides, and a last line with the
  day they were read. The owner overruled it the same day, on reading `Life / guides disagree` in the
  game: the app should be the final voice on whether a rune is worth it, and one it is not sure of
  should look like one it has no opinion on.
- **A name that the picture contradicted stays away.** The app remembers a list that scrolls. A look
  that contradicts the table takes the name away, also one given before, and later looks do not bring
  it back until the list is forgotten, or until one whose runes were seen twice alike shows every
  remembered row, reads every row that ever read, names runes and contradicts nothing. A row refused by
  itself gets its name back only if that look names it. A row or a mark that was only not seen takes
  nothing away.
- **It never touches the price.** No rune gives, moves or removes `Best`, and the value labels say
  the same with rune labels and without. *When* they come is free of the runes too (the owner,
  2026-12-30): the runes settle on their own. Two looks that agree on the rewards bring the values, and
  the rune labels wait for two that agree on the runes.
- **The app says "passes on"** and not how far. When this was decided the guides differed on it.
  Since then the game's own text was read for the lit rune in slot 2 of a Remnant's own bar: the
  modifier in this slot is added to all monsters unearthed after this Remnant
  ([research](../expedition-helper/expedition-helper-research.md) § "Live 4"). In that Remnant's
  list, slot 2 of every row had the gold frame and the blue corners; that it is the same slot
  follows from its number and its glyph. The text does not say which of the two marks means
  that, and the effect was not watched, so the words stay.

## Consequences

- The app needs a new release after a patch that changes combinations. Until then most changed
  rows say `Rune not read`, but not all: a combination of the same length, with the same fixed rune
  and a new rune that no row seen in one look with it speaks against, is named wrongly. Tried on the owner's
  screenshots with every wrong name in turn, 85 % were refused, and in one list of three rows 30 %.
  The guide says so under its known limitations, and the log gives the reason for each refusal.
- The names are poe2db's. The game was seen to use one of them, Fire. If it calls another rune
  otherwise, the table has to change.
- A wrong verdict is the project's own mistake. A player sees in the app neither what a verdict rests
  on nor how old it is; the guide says both.
- The verdicts age with the game and with the guides, and somebody has to read those again.
- The verdicts do not know the player's build or what he already carries. The app sees one list at a
  time, so it could only guess both.
- One mark that never holds still keeps every rune label of the view away: there is none for 5 seconds,
  then every row says `Rune not read`. The values stand meanwhile. Only a picture that changes in more
  pixels than the light under the mouse does takes them away, for the length of one read, because the app
  cannot know before it reads that only a rune changed. Neither was seen in the game, and in the
  screenshots no mark was unsure.
- No new request, no new permission, no picture stored: the privacy section stays as it was, but for
  the runes' names in the log.
- Files, formats and how to refresh them:
  [`rewards-data.md`](../expedition-helper/rewards-data.md).
