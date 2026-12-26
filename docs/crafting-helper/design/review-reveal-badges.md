# Review of the reveal badges' direction (impeccable critique)

Run: 2026-12-26, `impeccable` 4.7.1, `critique` against
[`../ui-design.md`](../ui-design.md) § "Reveal badges" (and the parts of
"The screen watch's line", "Settings window" and "Browser preview" it
extends) before any component existed, with the app-screen rules of
`taste-skill` 2.1.5 (`references/app-screens.md`: one question per screen,
honest data states, colour on data and not on chrome) applied alongside.

**DEGRADED: single-context** (the critique ran inside one implementer
session that has no sub-agent tool and no way to ask the owner; the design
review and the detector run were done one after the other in that session,
the review first). The brief was the workorder's description of the
feature, the owner's one screenshot of the reveal window (kept on his
machine, not in this repository) and the shipped overlay's page, styles and
tokens.

There is no page yet, so the direction was looked at as a **throwaway mock**:
the badges drawn in headless Edge with the app's own token files and fonts,
over flat rectangles standing in for the options' rows (one of them green),
in both themes, over white and near-black, with rows 108 and 81 px high.
The mock was made for this review and is not kept. What it settled is
marked *mock* below; it says nothing about the game's window, whose sizes,
free space and colours are not established. The detector (`impeccable
detect --json`) returned `[]` for the direction document, and on the mock's
four pages only the mock's own grey captions over white, nothing on a badge.
The run's snapshot was not persisted under `.impeccable/critique/`, which is
outside this change's files. Questions skipped: the owner could not be
asked in this session; what is his to judge is under "Left for the built
page".

Mode: **Operate** (labels over the game, read once or twice per reveal, at
the moment of a choice that cannot be undone).

The screen's one question, in the app-screen rules' terms: *"which one do I
take, and how good is each?"*. Its one finding is the pick's tag; the
second is each option's tier. The most frequent job, reading the pick, is
zero clicks away: the badges come by themselves when the reveal window opens
on a guided craft's reveal step. They have no control of their own and let
every click through.

## Design health (Nielsen, 0–4)

Scored on the direction's first outline: the workorder's content list for
the badges (the tier and count, `target` or the floor, the word `Best`, in
the row or beside the panel) with nothing decided about the tag's words
under a reroll, about what happens between two offers, or about sizes. The
critique and the writing ran in the same session, so `ui-design.md` as
committed already holds every change below.

| # | Heuristic | Score | Key issue |
|---|---|---|---|
| 1 | Visibility of system status | 2 | Between the window opening and the first badge, and between a reroll and the new badges, nothing said the app was reading |
| 2 | Match with the real world | 3 | The game's and the app's own words (tier, target, floor, reroll); "badge" is ours, so the player reads "labels" |
| 3 | User control and freedom | 3 | One switch turns it off; nothing is chosen for the player, and no click is taken from the game |
| 4 | Consistency and standards | 3 | The overlay's ground, type and tokens, and one watch line in two places; a green pick would have clashed with the game's own green row |
| 5 | Error prevention | 1 | `Best` on an offer that should be rerolled, or left on a row whose modifier has changed, leads straight to a choice that cannot be undone |
| 6 | Recognition rather than recall | 3 | The tier carries its count and the fact names the player's own floor, so neither has to be looked up |
| 7 | Flexibility and efficiency | 2 | Two kinds of place and words when neither fits; no size setting |
| 8 | Aesthetic and minimalist design | 3 | At most three short lines, and only the pick has a tag; the odds and the cost stay in the watch line |
| 9 | Error recovery | 3 | Every state with no pick says why and what to look at |
| 10 | Help and documentation | 3 | The Settings help line says what the labels are and what they depend on |
| **Total** | | **26/40** | Acceptable; the gaps are where a confident word outlives or outruns what the app knows |

## Design specificity

The direction could not be moved to another product unchanged: its lines
are a crafting reveal's facts (the tier out of the tiers this item can
have, the player's own floor for the target), its tag has a form that
exists only because the app cannot see an omen, and half its states are
about not knowing. The look is the overlay's, on purpose: the two windows
are on screen together and must read as one voice. The app-screen tells
(icon tiles, tinted pills, glass, gradients, a coloured accent on chrome)
are absent, and the one strong element, the filled plate, is spent on the
one answer.

## What works

- **The tier with its count.** Nearly every exclusive modifier has one
  tier, so `T1` alone would praise all of them; `T1 of 1` beside `T3 of 9`
  tells the truth in the same space.
- **All of the set or none of it.** With one badge missing, its row would
  look judged and found worthless. Either every option is labelled or the
  watch line speaks alone.
- **Refuse, then say what to look at.** An unread option, a set that may be
  incomplete and a tier that cannot be told each lose the tag, keep the
  tiers that were read, and name the thing to check.

## Priority issues and what changed

1. **[P1] `Best` talked the player out of the reroll** (heuristic 5). With
   no target on offer and Omen of Abyssal Echoes active, the right move is
   to reroll, but the app cannot see the omen, and the outline marked the
   best of a bad set `Best`. The badge sits on the option; the "unless" was
   only in a line at the top of the screen.
   *Changed:* the tag itself carries the condition, `Best if no reroll`
   (`Equal if no reroll` on a tie), until the reroll is known to be spent;
   the watch line leads with the reroll.
2. **[P1] A stale `Best` after a reroll** (heuristics 1 and 5). A new set
   counts only when read twice alike, and once a set is confirmed the
   screen is read at most once a second, so old badges kept until the new
   set was confirmed would stand on changed rows for a second or more, at
   the moment the player chooses. A badge in a row could also lie on the
   new option's longer text and keep it from being read.
   *Changed:* the badges go with the first read that shows another offer,
   or text running under one of them, and the line says the app is reading;
   the new ones come when the new set is confirmed.
3. **[P1] The pick could be taken for the game's highlight, or lost**
   (heuristic 4). The game lights a row green by itself, and Claude's own
   "wanted" colour is a green. Over a bright scene the pick's light edge
   vanished (*mock*; 1.2:1 against white, computed).
   *Changed:* green is on no badge; the pick is a word on a filled plate
   and a heavier edge, all in the primary ink; 1 px of the panel's dark
   ground runs round that edge, which holds it over white (*mock*).
4. **[P2] Beside the panel, a badge did not say whose it was**
   (heuristic 6). The panel's frame stands between the row and the badge,
   and a tall badge comes near its neighbour's row.
   *Changed:* a notch at the option's middle points at the row; badges are
   centred on their option, start on one line, use one kind of place for the
   whole set and keep 4 px apart. In rows 108 and 81 px high each badge read
   as its row's (*mock*).
5. **[P2] The reroll line lost its answer on the overlay** (heuristic 1).
   With the omen's full name, `Reroll if Omen of Abyssal Echoes is active;
   if not, take option 2` takes 388 px (*mock*, measured in the theme's
   font) and Exile's Screen row holds about 384, so the ellipsis took the
   option's number.
   *Changed:* `Reroll if Abyssal Echoes is active, else take option 2`, 322
   px; the instruction on the same overlay has the full name. Every line
   leads with the action and the option, and the reason comes last.
6. **[P2] Nobody knew how large a badge is** (heuristic 8). Rust places the
   badges before the page draws them and cannot measure the words, so a box
   that fits its words would have been a guess, and a wrong guess covers
   the game's text.
   *Changed:* three heights and two widths, fixed by the kind of words, from
   the widest words measured in the theme's font (*mock*: 88 and 134 px
   with their padding, so 92 and 136); one width for the whole set, which
   also makes the column.
7. **[P3] `T1 of 1` was hard to read** (heuristic 2). The face's default
   figures are old-style, and its low `1` looks like a small capital
   (*mock*).
   *Changed:* lining, tabular figures on the badges. They take the same
   width, so nothing else moves.

## Considered and not changed

- **The option's number on its badge**, to match "option 2" in the watch
  line. Beside `T2 of 8` it is a third figure to tell apart; the line also
  names the modifier, and options are counted from the top.
- **The chance or the cost on each badge.** It would answer "how much
  better", which the watch line does for the pick; on three badges it is
  six more numbers over the game, and with prices off or a chance unknown
  they would be gaps.
- **`not a target` on plain options.** Said twice in most sets, it makes
  the one `target` harder to find. No fact line means no fact.
- **A header badge over the panel** for the states with no pick. It would
  cover the item's picture or the title, and the watch line already says it
  in the two places the player looks.
- **A smaller, one-line badge when there is no room.** A second layout to
  learn for a case nobody has seen; the watch line carries the result. To
  look at again if the real window turns out to refuse the badges often.
- **The pick's line in the primary ink.** It is an instruction, but the
  Screen row's two tones already mean "reporting" and "needs you", and a
  third would blur both. The verb leads instead.
- **A fade when badges come or go.** Motion over the game, on every reveal;
  they change in place.

## Personas

- **Power user (Alex):** reveals dozens of items in a row, reads one word
  and clicks. The plate is findable without reading the rest, a badge never
  blocks the click, and a changed offer never carries an old answer.
- **First-timer (Jordan):** does not know tiers count down or what a floor
  is for. The count gives the tier a scale, the fact line says "your"
  floor, and the watch line says the pick as a sentence. `Best if no reroll`
  asks them to know about the omen; the step's instruction, on the overlay,
  names it.
- **Accessibility (Sam):** every state is told by words; the pick has a
  plate and a heavier edge besides its tag; no colour carries anything
  alone. Two limits are stated in the direction: the badges are not
  announced, and the tiers of the options not picked are on the badges
  only; and a badge keeps its size at a larger text setting, the craft
  window's line being the one that grows.

## Left for the built page

- Whether the badges fit in the game's rows, on which side, and how often
  neither place is free: not established until the window has been measured
  in full-size shots.
- Whether the wait before the first badge feels long, and whether the
  owner reads `Best if no reroll` as meant: his to judge in the game.
- The audit of the rendered page (both themes, bright, dark and the
  stand-in rows, text at 200 %), which this file gets when it exists.
