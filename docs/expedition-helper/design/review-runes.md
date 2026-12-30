# Review of the rune labels (impeccable critique)

Run: 2026-12-30, `impeccable` 4.7.1, `critique` against
[`../ui-design.md`](../ui-design.md) before any of it was built. It covers what a
second column beside the game's list says of the runes a combination passes on, and
the same in the main window's last list. The rest was reviewed in
[`review-direction.md`](review-direction.md), [`review-pages.md`](review-pages.md) and
[`review-release.md`](review-release.md).

**DEGRADED: single-context** (the critique ran inside one implementer session that
has no sub-agent tool and no way to ask the owner; the design review came first and
the detector run after it, in that session).

Questions skipped: the owner could not be asked here. That the app names the runes and
repeats the guides' verdicts is his request of 2026-12-30. The words of the labels and
the second column were fixed before this review, which adds what they left open.

**What was looked at.** A **throwaway mock** outside the repository, in headless
Microsoft Edge, with the app's own theme files and fonts. It is not kept and no
picture is committed. In it:

- both columns drawn with plain boxes in place of the rows, eight sets, in both themes,
  over grey, white and near-black: with an edge and without, verdicts in one colour
  and in two, one line and two, two runes, the box above with and without the note;
- the width of every rune's name, verdict and sentence that a label can say, at 14 and
  12 px type, in both themes;
- the built main window with the runes put into its last list, in two shapes, in both
  themes, at 480 × 720, at 400 × 480 and at text 200 %. Nothing scrolled sideways in the
  shape that was chosen.

What the mock settled is marked *mock*. It says nothing about the game behind the
labels, and nothing about the app's own placing: the boxes were put where the design
says, not by the app.

**The detector** (`impeccable detect --json`) returned `[]` for the direction, for the
labels in both themes and for the main window in Exile. On the window in Claude it gave
`tight-leading` alone, eleven times: Claude's own line heights, shared by the sister
apps, which stay, as in [`review-release.md`](review-release.md). The run's snapshot was
not saved under `.impeccable/`, which is outside this change's files.

**Superseded in part: the owner's decision of 2026-12-30.** He tried the built labels in
the game the same day, read `Life / guides disagree`, and decided that the app is the
final voice on whether a rune is worth it; where it is not sure, it shows the rune's name
alone, as where it has no opinion. The verdicts are now the project's own judgement, based
on player guides and not measured in the game. That replaces what this review says of
guides, on the labels and in the last list: guides that are said to disagree ("What
works"), "Whose word is it?" (issue 9) with its last line and date, and what Riley finds in
the main window ("Personas"). The words `guides disagree`, `disputed` and `called risky`
are gone, and `some avoid` became `not if` with the build, `Protective: not if ranged`, so
the longest words of issue 3 are now `Bloodletting: not if leech`, and the 156 px stay.
The words in force: [`ui-design.md`](../ui-design.md) § "Rune labels". The rest of this
review stays as it was written.

Mode: **Operate**. A glance before a choice, with the game waiting.

## Critique

### Design health (Nielsen, 0 to 4)

Scored on the first outline: a second column of labels like the first ones, 130 px wide,
with the words fixed before the review, and one more line in each row of the last list.
`ui-design.md` as committed already holds every change below.

| # | Heuristic | Score | Key issue |
|---|---|---|---|
| 1 | Visibility of system status | 3 | `Rune not read` says so. A row left with nothing but the rune that all rows pass on had no word |
| 2 | Match with the real world | 3 | The runes' names are poe2db's; whether the game uses them is open |
| 3 | User control and freedom | 3 | The column steps aside with the rest. It cannot be turned off alone |
| 4 | Consistency and standards | 2 | A second column drawn like the first looks like a second answer to the same question |
| 5 | Error prevention | 2 | `take it` beside one row and `Best` beside another, in equal weight, are two orders |
| 6 | Recognition rather than recall | 3 | The verdict stands beside the name; nobody has to know 34 runes |
| 7 | Flexibility and efficiency | 2 | The two verdicts that ask for something were as hard to find as the four that do not |
| 8 | Aesthetic and minimalist design | 2 | Up to fourteen boxes with edges beside a list of seven |
| 9 | Error recovery | 3 | A refusal names nothing wrong; its reason is for the log |
| 10 | Help and documentation | 2 | On a label the verdict does not say whose it is |
| **Total** | | **25/40** | Acceptable; the gaps are where the second column competes with the first |

Cognitive load: moderate. A list of seven has fourteen things to read instead of seven.
What keeps it bearable is that one of them still stands out.

### Design specificity

The words belong to this one screen of one game. The look is the family's, on purpose:
the same ground, type and corners, one step quieter.

### What works

- **Value and rune are apart, and level.** Each question has its column, and the row
  holds the two answers together.
- **What every row has in common is said once**, so the column shows only what a choice
  can change. *Superseded since:* this waits until the whole list is known, and until
  then each row names the shared rune too ([`ui-design.md`](../ui-design.md) § "Rune
  labels").
- **Doubt stays visible.** Guides that disagree are said to disagree, a condition is
  written out, and a rune that did not read has no name.

### Priority issues and what changed

1. **[P1] Two columns of the same rank** (heuristics 4, 8). With the value labels' edge
   around the rune labels too, the eye went down two equal columns, and a two-line rune
   label beside a one-line value looked like the more important one (*mock*).
   *Changed:* rune labels have the ground alone, no edge and no notch, and 400 weight.
   `Best`, with its plate and heavier edge, is then the first thing seen on all three
   grounds and in both themes (*mock*).
2. **[P1] `Best` and `take it` on different rows** (heuristic 5). One is the price, the
   other the guides' word on the rune.
   *Changed:* the rank above, the rune's name over the verdict, and the rule that no
   rune gives, moves or removes a tag. Whether that is enough is for the first session
   in the game.
3. **[P1] 130 px was too narrow.** The outline's width left room for 112 px of words;
   `Bloodletting: some avoid` needs 135, `Protective: some avoid` 122 (*mock*), and the
   whole column would have shrunk for them.
   *Changed:* 156 px. The column ends 24 px further right than the outline had it, and
   covers more of `GAME PAUSED` at 1920 × 1080 (computed; a known limit).
4. **[P1] Seven rows no longer fit the main window** (heuristic 8). A line under each
   reward makes a row 49 px high in Exile instead of 29.
   *Changed:* the number, not the window: four rows with runes, seven without. The
   alternatives are under "Decisions".
5. **[P2] Take and avoid were lost among the rest** (heuristic 7). The owner asked for the
   best to take and the worst to avoid.
   *Changed:* those two verdicts are in the primary colour, the others in the secondary.
   The word says which is which, so nothing hangs on the colour.
6. **[P2] A row without an answer** (heuristic 1). In a list where every row passes on one
   rune and some a second, a short row has only the first. The outline had no word for
   it: `Passes on none` would be untrue, and an empty place looks like a bug.
   *Changed:* `No other rune`. *Superseded since:* these words too wait for the whole list
   ([`ui-design.md`](../ui-design.md) § "Rune labels"). Until then the row names the rune it
   has, and a row with the shared rune and one more can say `2 runes: see the app` (issue 7).
7. **[P2] Two runes where two lines have no room**, at 1920 × 1080 with values in 14 px type.
   The outline would have dropped the whole column.
   *Changed:* `2 runes: see the app` on those rows, so the others keep theirs.
8. **[P2] `Rune not read` in the warning colour** would have been the loudest thing beside
   the list, seven times over when a whole list is refused.
   *Changed:* secondary colour. The value column keeps the warning colour for a row that
   did not read at all.
9. **[P2] Whose word is it?** (heuristic 10). A label has no room for it.
   *Changed:* the last list gives each reason with the guides in it, and the last line the
   date. The guide has the sources. On the label itself it stays unsaid.
10. **[P3] `Passes on` before every rune of the last list** gave `Passes on Death: good to
    pass on`.
    *Changed:* the head of the column says it once, `Reward, and what it passes on`, and
    the line under a reward has the words of its label.

### Personas

- **First-timer (Jordan):** sees names he does not know, but beside each the word that
  matters. He may read `take it` as "take this row". The main window explains it; the
  label cannot.
- **Power user (Alex):** knows his build and reads `avoid if ranged` as yes or no. He will
  ask for a setting that decides it for him, which this version does not have.
- **The careful one (Riley):** asks who says so, and finds the reasons and the date in the
  main window. He may take a name without a verdict for harmless; it says only that the app
  has no verdict to repeat.
- **Accessibility (Sam):** the labels are not announced, as before. All of it is in the last
  list, as text, with no meaning in a colour.

## Decisions

1. **A second column, level with the first.** *A third line in the value label* fits at
   neither size: it needs 68 px from row to row, and there are 63 or 47. *In the value's own
   line* it would read as part of the price. *Inside the row* was rejected for the values
   already.
2. **Ground without an edge.** *The same edge* makes two equal columns (*mock*). *No ground
   either* cannot be read over a bright scene. *A smaller type* would go under 12 px in the
   small set.
3. **4 px from the value label.** Less than the distance between two rune labels at either
   size of the game, so the pair is seen as one row. *At a fixed place beside the wide set*
   the column would never move, but it would stand 88 px away from narrow value labels.
   It moves only when the value labels change their width, at the same moment.
4. **One width.** *Two*, as the value labels have, would save 24 px in lists without the long
   short words, and let the column change its shape from list to list.
5. **The type size of the value labels.** *12 px for the runes alone* would bring the full
   words back at 1920 × 1080, with two sizes of type in one row.
6. **The box above says the verdict too**, `Power: take it`. It tells no row from another,
   but the whole Remnant can still be left alone.
7. **In the last list a line under the reward.** *A third column*, Reward, Value, Passes on,
   kept seven short rows whole in both themes, and with the names of ordinary rewards cut
   the seventh in Exile by 12 px or more; at 400 px it scrolled sideways or broke a verdict
   into several lines, and at text 200 % it broke words down to a few letters a line
   (*mock*). *12 px type for that line* gains 4 px a row, and with it no row.
8. **Four rows whole, and the window stays 480 × 720.** *About 850 px high* would show seven,
   and be too high for a 1080p screen at 125 %.
9. **The rune that every row passes on stands above the table**, not below with the reasons:
   without it `No other rune` cannot be understood. It costs a line of the first view.
10. **The reasons are sentences below the table, each once**, not a line in every row that
    has the rune.

### Considered and not done

- **A mark for good and bad**, an arrow, a tick, a colour: it would claim more than guides
  that partly disagree can give, and green or red would compete with the game's own.
- **Runes in the choice of `Best`.** A verdict has no price.
- **Hiding runes without a verdict.** An empty place would look like a rune that was missed.
- **A switch for the rune labels, a setting for the build.** Neither is in this version.
- **Naming the rune that every row has and none passes on.** It helps no choice.

## Left for the built pages

- `corner-safety` with the rune column at every scale it knows, the longest words at both type
  sizes, and its own fit: words that outgrow the rune column must not shrink the values.
- The rule for `window-runes`: at 480 × 720 and the window's top, the **fourth** row ends above
  the edge of the part that scrolls; `window-seven-rows` stays as it is. Its control, a window
  200 px lower, has to be reported.
- The value labels box by box the same, with runes and without.
- The line under the reward at text 200 % and at 400 × 480 in the real page.
- Over the game: whether the two columns are read as one row, whether `take it` and `Best`
  confuse, and what the column covers.
