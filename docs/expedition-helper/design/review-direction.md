# Review of the labels' and the window's direction (impeccable critique)

Run: 2026-12-28, `impeccable` 4.7.1, `critique` against
[`../ui-design.md`](../ui-design.md) before any page existed, with the
app-screen rules of `taste-skill` 2.1.5 (`references/app-screens.md`: one
question per screen, honest data states, colour on data and not on chrome)
applied alongside.

**DEGRADED: single-context** (the critique ran inside one implementer session
that has no sub-agent tool and no way to ask the owner; the design review came
first and the detector run after it, in that session).

Questions skipped: the owner could not be asked here. What is his to judge is
under "Left for the built pages".

**What was looked at.** There is no page yet, so the direction was drawn as a
**throwaway mock** in headless Microsoft Edge with the family's own token files,
fonts and frame: the label states over flat stand-in rows 88, 64 and 39 px high,
over white, near-black and grey, in both themes; the main window at 480 × 680
and 400 × 480. The mock is not kept and no picture is committed. What it settled
is marked *mock*. **The stand-in rows are invented**, so the mock says nothing
about the game's panel, whose sizes and colours are not established.

**The detector** (`impeccable detect --json`) returned `[]` for the direction,
and on the mock's two pages two `tight-leading` warnings for 14 px text on 18 px
lines in the main window: that is Claude's own `--line-step`, shared by the
sister apps, and stays. The run's snapshot was not saved under `.impeccable/`,
which is outside this change's files.

Mode: **Operate**. The labels are read in a second or two, at the moment of a
choice; the main window is looked at once at the start, or beside the game.

## Critique

### Design health (Nielsen, 0 to 4)

Scored on the first outline: the workorder's list of states, drawn as the
reveal badges are, beside the panel, with one plate for every tag and the help
texts of the sister apps in the window. `ui-design.md` as committed already
holds every change below.

| # | Heuristic | Score | Key issue |
|---|---|---|---|
| 1 | Visibility of system status | 2 | A list without a plain best did not say, over the game, what was missing |
| 2 | Match with the real world | 3 | The game's own reward names and orbs; "thin" and "exchange id" are ours and were kept off the labels |
| 3 | User control and freedom | 3 | One switch, no click taken, nothing chosen for the player |
| 4 | Consistency and standards | 2 | The sister app's shape and type; but the labels stood where the game opens its own tooltip |
| 5 | Error prevention | 1 | A qualified tag that looked like `Best`; labels that could come back beside scrolled rows; "not on the exchange" for a reward whose id is merely unknown |
| 6 | Recognition rather than recall | 3 | The value is on its row, the total for the quantity shown; with the tooltip open the player has to remember the label |
| 7 | Flexibility and efficiency | 3 | The labels come by themselves; the last list is there for a second screen |
| 8 | Aesthetic and minimalist design | 2 | Up to three lines on a label, and the same failure repeated on each |
| 9 | Error recovery | 3 | Every missing price has a reason, and the window says when prices are asked for again |
| 10 | Help and documentation | 2 | The help texts were right and long: they pushed the list below the fold |
| **Total** | | **24/40** | Acceptable; the gaps are where a label could claim more than the app knows |

Cognitive load: low. One checklist item fails, working memory: while the
tooltip is open the labels are gone (issue 1 accepts this).

### Design specificity

The labels could not be moved to another product unchanged: two strengths of
"best" exist only because the app may not have seen or priced every row, the
three reasons are this exchange's, and the note tells the player which way to
scroll. The look is the family's on purpose. The one strong element, the filled
plate, is spent on the one answer that is certain.

### What works

- **The bare word has one meaning.** `Best` appears only when nothing is
  missing, so a player can trust it without reading further.
- **Every row answers.** "Nobody sells it", "nobody traded it", "the app does
  not know it" and "the app could not read it" are four different facts, and
  each has its own words.
- **The last list in words** gives the same answers without the overlay: for a
  screen reader, large text, a second screen, or a tooltip in the way.

### Priority issues and what changed

1. **[P1] The labels stood where the game's tooltip opens** (heuristic 4).
   Resting on a row is how a player reads what the reward is, and the label
   window is always on top, so it would cover that text.
   *Changed:* labels and note go while the pointer is on the list.
2. **[P1] The qualified tag passed for `Best`** (heuristic 5). `Best priced` on
   the same plate reads as "Best" at a glance.
   *Changed:* other words, `Highest known`, and an empty outlined plate where
   `Best` has a filled one. The two are told apart over white and over grey
   (*mock*).
3. **[P1] Labels could come back beside the wrong rows** (heuristic 5). The
   mouse is on the list to scroll it; labels put back from memory when it
   leaves would stand beside other rewards.
   *Changed:* they come back only after a look that shows the same rows in the
   same places, else after a new read.
4. **[P1] `not on the exchange` could be false** (heuristic 5). The reward data
   may hold no exchange id for a reward that is sold.
   *Changed:* a reason of its own, `not in the app's data`.
5. **[P2] Nothing over the game said why no row is best** (heuristic 1).
   *Changed:* the note above the first label, with what is missing in one line
   and, when the dearest row is out of view, its value and which way to scroll.
6. **[P2] One failure on every label** (heuristic 8). Without prices, seven
   labels repeated one reason.
   *Changed:* the labels say `No price`, the note gives the reason once.
7. **[P2] A label of three lines** (heuristic 8). Tag, value and `few trades`
   made it 64 px high, and the rows' height is not known.
   *Changed:* `few trades` follows the value on its line; two lines, 46 px, is
   the most. A set too tight for that is drawn at 12 px type; rows 45 px
   apart hold it without touching (*mock*).
8. **[P2] The window's help pushed the list out of sight** (heuristic 10). With
   the sister apps' long help texts a list of five rows did not fit the window
   (*mock*).
   *Changed:* one short help line per control, switch and league in one section;
   seven rows fit at the default size (*mock*).
9. **[P3] Two equal amounts, one `Best`** (heuristic 2). 1.253 and 1.247 Divine
   are both written `1.25 Divine`.
   *Changed:* equal means equal as written.
10. **[P3] The status line would have flickered** (heuristic 1), saying "away"
    and "back" with each move of the mouse, aloud to a screen reader.
    *Changed:* one sentence that is true in both cases.

### Personas

- **Power user (Alex):** opens a Remnant, reads one plate, clicks. Nothing
  blocks the click. He will meet the labels going away as he moves onto the
  list; by then he has read them.
- **First-timer (Jordan):** may open a list with the mouse already on it and see
  no labels. The status line says they step aside for the mouse; the guide has
  to say it early.
- **Accessibility (Sam):** no state is told by colour, and the last list says
  all the labels say, in a native table at any text size. The labels are
  not announced and keep their size.

## Decisions

1. **Place: beside the panel, on its right, giving way to the tooltip.**
   - *Beside the panel, always*: rejected, it covers the tooltip's text.
   - *Inside the row*: rejected. The free room is not established and differs
     with the number of tiles and the length of the name. One kind of place
     per list means the tightest row decides, so labels would change place from
     list to list; the owner disliked that in Crafting Helper and chose beside
     the panel there (2026-12-27). The labels would also lie in the picture the
     app reads. In the mock, labels in the rows covered text or tiles in three
     of five rows, but those rows are invented.
2. **Giving way is told by the mouse pointer, and takes every label.** Asking
   Windows where the pointer is costs no copy of the screen and needs no
   measured colour. It rests on one fact seen in other people's pictures and
   not yet in our client: the tooltip opens for the row under the mouse. Taking
   only the labels under the tooltip needs that tooltip's own box, which the
   planned reader does not report; it stays possible later. The cost, accepted:
   no values over the game while the mouse is on the list, so after scrolling
   with the wheel the labels follow once the mouse has left it.
3. **Words:** `Best`, `Equal best`, `Highest known`, `Equal highest known`;
   `few trades`; `No price` with `not on the exchange`, `no trades in the hour`
   or `not in the app's data`; `Can't read this one`; `No price yet`. **The
   three reasons after `No price` were replaced the same day**, because they
   say more than one answer of the feed can show: the words in force are in
   [`../ui-design.md`](../ui-design.md) § "Why a row has no price".
4. **Two plates**, filled for a certain best, outlined for a qualified one. No
   green, no gold.
5. **Amounts** in Exalted Orbs, in Divine Orbs from one up, with few enough
   digits to compare at a glance; equal as written is equal.
6. **One note per list**, beside no row, for what is shared or missing.
7. **Main window**: one section for the switch, the league and the prices line,
   one for the last list, theme in the foot, one page that scrolls between a
   fixed title and foot.

### Considered and not done

- **The price of one beside the total.** The row names the quantity; a second
  number would have to be told from the first.
- **A rank on every label** (1st, 2nd). The values already sort themselves, and
  with unknown rows a rank would claim too much.
- **Labels that move past the tooltip.** Things that jump over the game, to a
  place whose size nobody knows.
- **A label for the hovered row alone, elsewhere on the screen.** A second kind
  of place to learn. To look at again if the owner misses it.
- **Fading unpriced rows.** A unique may be the most valuable row; no price
  must not look like no worth.
- **A second line of help about privacy.** It belongs in the guide.

## Left for the built pages

- Whether two lines fit the real rows' distance, whether the tooltip opens
  where the pictures show it, and what a gamepad does: open until Live
  procedure 1 and 2 (`../ui-design.md` § "Not established").
- Whether losing the labels while the mouse is on the list bothers the owner,
  and whether he reads `Highest known` as meant: his to judge in the game.
- An `impeccable` audit of the rendered previews, both themes, every state,
  text at 200 %.
