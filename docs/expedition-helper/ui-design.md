# Expedition Helper — UI Design

Expedition Helper has two windows: **labels** over the game, beside each
Runeshape combination while the list of an Expedition Remnant is open, and one
ordinary **main window** with the switches, the league, where the prices are
from, the last list in words and the updates. The labels answer *"which of these is
worth the most, and how sure is that?"*, and in a second, quieter column *"which rune
does it pass on, and is that worth it?"*; the main window
answers *"is it working, with which prices, and what did the last list hold?"*,
and holds the two switches that allow the app its requests.

The direction was written before the pages, and the pages are built to it. Its
critique, the alternatives and what was decided:
[`design/review-direction.md`](design/review-direction.md); the audit of the built
pages: [`design/review-pages.md`](design/review-pages.md). The prices switch, what
is said while it is off, and the updates section came after both, the same way,
direction first: [`design/review-release.md`](design/review-release.md). So did the
rune labels: [`design/review-runes.md`](design/review-runes.md). The product brief:
[`PRODUCT.md`](../../apps/expedition-helper/PRODUCT.md); the guide:
[`README.md`](README.md). The labels start from
Crafting Helper's reveal badges
([its `ui-design.md`](../crafting-helper/ui-design.md) § "Reveal badges") and
keep their shape, type and grounds, so the two apps read as one family.

Every size below is the label's own. The game's panel, its places, sizes and
colours, was measured in the owner's screenshots
([research](expedition-helper-research.md) § "The Runeshape Combinations panel").
The value labels were seen over the game in four sessions, two on 2026-12-29 and two on
2026-12-30, and the rune labels in the last two, at 2560 × 1440. What they showed and what they
did not is under § "Not established". Which of the verdicts' words of today were seen there is in
the research's § "Live 5", under `verdict-words`; all of them were seen in a browser.

## Principles

- **Rust decides, the page renders.** Every word of a label, a note, a status
  line and the last list comes from Rust as sent; the pages place and draw.
- **Refuse, never guess.** A row that could not be read says so. A tag never
  claims more than the app has seen: the bare word `Best` has one meaning.
- **Never colour alone.** The best row is told by a word, the plate behind it
  and a heavier edge. Unread rows and failures are told by words.
- **Every row gets an answer.** A row with no price says why: an empty place
  would look like a bug, or like "worth nothing". The same goes for a row that
  passes on no rune, or whose rune did not read.
- **The app is the final voice.** Whether a rune is worth passing on is the project's
  own judgement, based on player guides and not measured in the game
  ([`rewards-data.md`](rewards-data.md) § "The rune ratings"). The app says it in its own
  words and names no guide; what a rune does, it says only as `may`. Where it is not
  sure, the rune's name stands alone, the same as where it has no opinion. The
  documents give the sources.
- **Nothing is sent without permission.** Two switches, both off until the player
  turns them on, allow the app's requests: prices from GGG, the update check from
  GitHub. Beside each stands who is asked and when. Apart from them the app sends
  something only when the player presses a button. This is about the app's own
  requests: WebView2, Microsoft's runtime that draws the windows, makes connections
  of its own, which no switch here governs (measured for the quest tracker,
  [its guide](../quest-tracker/README.md) § "Known limitations").
- **The game comes first.** No label covers the reward text, the rune tiles or
  the game's tooltip; no click or key is taken from the game; nothing moves.

## Theme

The family's two looks, chosen in the main window: **Exile**, the default, and
**Claude**. `theme/` is the family's: `tokens.css`, `exile.css`, the fonts and
the steel frame and masonry, byte copies as in the sister apps
([Crafting Helper's § "Theme"](../crafting-helper/ui-design.md)). A missing or
unknown saved theme is Exile. No new colour, font or art is added, and no GGG
art is used.

The labels are one design with each theme's tokens. They have square corners,
no shadow, no blur, no gradient, no frame art and no masonry, and their words
are always Alegreya Sans, never Cinzel.

## Labels

`labels.html`: transparent, undecorated, always on top, off the taskbar, never
focused, every click and the pointer let through. The window is as large as the
box around its labels and no larger.

There are two columns. The **value labels** and their note stand beside the panel;
everything from here to § "When they show" is about them, but where it names the rune
labels. The **rune labels** stand right of them (§ "Rune labels"). The value labels
are the same, box by box and word by word, whether there are rune labels or not.

### What a label says

One or two lines. The tag comes first when there is one, then the row's answer.

| Line | What it says | How it is drawn |
|---|---|---|
| The tag, on the most valuable row alone (on each of a tie) | `Best`, `Equal best`, `Highest known`, `Equal highest known` | on a plate, `--font-weight-title`, 16 px high in its 18 px line, 6 px at each side of the words |
| The value of the whole row, price of one times the quantity | `45 Exalted`, `1.25 Divine` | `--color-text-primary`, 500 weight |
| ", few trades" after the value, when fewer than 10 of it were traded | `45 Exalted, few trades` | on the value's line, `--color-text-secondary`, 400 weight |
| No price, with its reason on the second line | `No price` / `none in the hour's data` | the first as a value, the reason in `--color-text-secondary` |
| Not read | `Can't read this one` | alone, `--color-warning`, 500 weight |

- **Two plates, one per certainty.** `Best` and `Equal best` stand on a filled
  plate: `--color-text-primary` with the words in `--color-panel-bg`. `Highest
  known` and `Equal highest known` stand on an empty plate with a 1 px outline,
  words and outline in `--color-text-primary`. The two differ by word and by
  shape, so the weaker claim cannot pass for the stronger one at a glance.
- **Every tagged label** has a 2 px edge in `--color-text-primary` where the
  others have 1 px in `--color-panel-border`, and 1 px of `--color-panel-bg`
  around that edge, or it would vanish over a bright scene.
- No green and no gold on a label: the game's own highlight and its item
  colours would compete with them.
- `few trades` never removes a tag. It stands beside the value it weakens.
- A tag is about the price alone. No rune gives, moves or removes one.

### Which tag

| Rows read since the panel opened | Tag | Note (§ "The note") |
|---|---|---|
| every row priced, and known to be the whole list | `Best` on the dearest | none |
| the same, with equal values at the top | `Equal best` on each | none |
| some row has no price, some row did not read, or rows may be unseen | `Highest known` on the dearest priced row (`Equal highest known` on each of a tie) | what is unknown |
| one row in all | none, its value alone | none |
| no row has a price | none | none when each label gives its own reason; else the reason |
| the dearest row, and every row equal to it, scrolled out of view | none on any visible row | where it is, and its value |

- **"Since the panel opened" starts over** whenever the app may have missed
  another list: the panel closed, another window came to the front, the game's
  window changed size, *Label the combinations* was turned off or on, or no look
  saw the list for more than 2 seconds. It does so too when a read does not
  continue what is remembered as a scroll would, with two known rows at least still
  in view. Rows read before then no longer count, so `Best` can fall back to
  `Highest known` until the list is scrolled through again.
- **Equal means equal as written.** The row with the highest value leads; every
  row whose label would show the same amount shares its tag. Two labels reading
  `1.25 Divine` with `Best` on one of them would look like a mistake, and the
  difference is smaller than the label can show.
- `Highest known` says only what the app knows: of the values it has, this is
  the highest. "Best known" reads as "famous", "best so far" promises that the
  rest will still come, and a unique's price never will.

### How an amount is written

| Amount | Form | Examples |
|---|---|---|
| under 0.1 Exalted Orb | `under 0.1 Exalted` | |
| under 10 Exalted | one decimal | `0.4 Exalted`, `9 Exalted` |
| from 10 Exalted, under 1 Divine | whole | `45 Exalted` |
| from 1 Divine | two decimals under 10, one under 100, then whole | `1.25 Divine`, `12.5 Divine`, `140 Divine` |

A zero at the end of the decimals is dropped (`10 Divine`). The unit is chosen
from the exact value, then the number is rounded. In an hour with no Divine Orb
price everything stays in Exalted Orbs (`12500 Exalted`). The amount is for the
whole row, never for one: the row beside it already names the quantity.

### Why a row has no price

| What the app knows | Second line |
|---|---|
| The reward names no one item, so there is nothing to look up: uniques (`Unique Ring`) and `Random Currency`, the kinds `unique` and `random` of `rewards.json` | `depends on the item` |
| It has an exchange id, and the hour's answer gives no price for it in this league: not listed, listed without trades, or traded only against something the price rule cannot turn into Exalted Orbs | `none in the hour's data` |
| Any other reward without an exchange id in the app's data: skill and support gems, quest items, and the few items whose id was not read or that name no level | `not in the app's data` |

**A reason says what the app has, never what the exchange sells or what was
traded.** Whether one answer of the feed lists everything that traded in its
hour is not established ([`rewards-data.md`](rewards-data.md) § "Not
established"), so what is missing from it may be on sale all the same. The ids
that the pages of gems and quest items give were left out of the app's data
because one hour did not list them; the app would not see one that a later hour
lists, so the label says that the app lacks it. No label, note or line says
`not on the exchange`, `no trades in the hour` or that a league has ended. The
first two were this design's words until 2026-12-28, and decision 3 of the
review record still lists them; the table above replaces them.

A row whose quantity did not read is `Can't read this one`, never the price of
one. Only a reward without a price id reads without a quantity, as the game writes
some of them: it says `not in the app's data`.

### Before the prices, and without them

| State | A row with an exchange id | The note |
|---|---|---|
| Prices are off, as they are until the player turns them on | `No price` | `Prices are off:` / `turn on in Expedition Helper` |
| Prices asked for, not in yet | `No price yet` | `Asking for prices` |
| The request failed | `No price` | `No prices this time:` and the short reason |
| The hour's answer holds no trades for the league: it does not name it, or names it without trades | `No price` | `No prices this time:` / `none for this league` |
| The PC's clock reads a time before the first hour the app asks for, so nothing was sent | `No price` | `No prices this time:` / `PC clock is behind` |

A row without an exchange id keeps its own reason in all five, and an
unread row its own words. The shared reason is said once, in the note, not on
every label. When the prices arrive, the values replace the words in place.

**With prices off no price is used anywhere**, not even one the app holds from
before the switch was turned off: no value, no tag, no `few trades`. Looking,
reading and labelling go on under *Label the combinations*. The labels then name
no best row, and the note is where the player learns why, beside the list. Turned
off with a list open, the values give way to `No price` in place, and come back in
place.

The short reasons:

| What happened | Short reason |
|---|---|
| no connection, or an answer with any status but the two below | `no answer from GGG` |
| status 429 | `GGG asked to wait` |
| status 200, and the body is not the feed's answer | `answer not understood` |
| the answer holds no trades for the league | `none for this league` |
| nothing was sent, because of the clock | `PC clock is behind` |

The main window gives the long form, and the log has the status.

### The note

A small box in the labels' column that belongs to no row: no notch, no tag, a
1 px edge in `--color-panel-border`, words in `--color-text-primary` at 400
weight. It exists only when it has something to say. Its lines, in this order:

| When | Line |
|---|---|
| the dearest row is out of view | two lines: `Best is above:` / `10 Divine, scroll up`, or `Highest known is below:` / `1.25 Divine, scroll down`; of a tie, the nearest |
| rows have no price | `2 rows have no price`, `1 row has no price` |
| rows did not read | `1 row did not read`, `2 rows did not read` |
| both of those | one line: `2 no price, 1 not read` |
| rows are known to be unseen | `More rows: scroll the list` |
| the app cannot tell whether it saw them all | `There may be more rows` |

At most four lines. It stands directly above the first label, 8 px clear of
it, or below the last one when there is no room above. With room for neither
it is left out: the qualified tag still says that something is missing, and
the main window says what.

### Sizes

Type is `--size-step` (14 px) on 18 px lines in both themes, lining and tabular
figures. At scale 1:

| | One line | Two lines | Note, `n` lines |
|---|---|---|---|
| Height | 28 px | 46 px | 10 + 18 × `n` px |

- **One width for every value label of a set and its note: 96 px, or 180 px** when
  the set holds a note, `few trades`, a reason, `Can't read this one`,
  `Highest known`, `Equal highest known` or `under 0.1 Exalted`. Measured in
  the theme's font, with 9 px of padding a side: the widest words of the first
  group need 95 px, of the second 175 (`under 0.1 Exalted, few trades`), and
  the longest ordinary note 151, the one for prices turned off 172. All four
  include the padding, 18 px together. In a box of 160 px that ordinary cheap row
  would shrink the whole set, the 12 px one to less than 12 px. The built page
  measures the same to within a pixel. Its figures are of the words alone, without
  the padding: 76.8 and 157.0 px for the widest of the two groups
  ([review](design/review-pages.md) § "The longest words"), and 153.2 px for the
  longer line of the note for prices turned off. That one is in no review: it was
  read on 2026-12-29 from what `corner-safety` measures of its set of the longest
  words (`npm run corner-safety -- --only labels-longest-wide`), which checks that
  the line fits and prints only the widest one of the set.
- The box is fixed by the kind of words, because Rust places the labels before
  the page draws them. Words that outgrow it all the same are drawn at the
  size that fits, one factor for the set, as on the reveal badges; `12500
  Exalted, scroll down` needs 161 px and fits. Words are never cut. In the
  12 px set that can mean less than 12 px, for an amount of six figures in
  Exalted Orbs beside narrow labels only: `125000 Exalted`, in an hour without
  a Divine Orb price, is drawn at 11.4 px.
- Boxes follow the display's scale, not the client's height, and not Windows'
  text size setting; the main window is the place that grows with it.
- **Rows closer together than the labels are high**: if two labels would stand
  less than 4 px apart, the whole set is drawn once smaller, at 12 px type
  (6/7 of every size: 24 and 40 px high). If that does not fit either, no label
  is shown and the main window says so. There is no third layout, and no text
  under 12 px but for the one case above.

Contrast on the label's ground, `--color-panel-bg` at `--opacity-default`
(0.92), computed over white and over black: Exile's primary 13.0:1 and 15.7:1,
secondary 7.4:1 and 8.9:1, warning 8.4:1 and 10.1:1; Claude's 12.1:1 and
15.0:1, 7.5:1 and 9.3:1, 6.3:1 and 7.8:1; the filled plate's words 15.6:1 and
14.8:1.

### Where a label goes

**Beside the panel, on its right, level with the row, and out of the way of the
game's tooltip.** The three places compared:

| Place | For | Against | |
|---|---|---|---|
| Beside the panel, always | One column, level with the rows, whatever they hold. What the owner asked for ("next to them") and preferred for the reveal labels | The game opens a hovered row's tooltip in the same place, so the labels would cover its text | rejected |
| Inside the row | Nearest to the reward; free of the tooltip | Free room differs from row to row, with the number of tiles and the length of the name, so the tightest row would decide for the list and labels would change place from list to list, which the owner disliked in Crafting Helper. The labels would lie in the picture the app reads | rejected |
| Beside the panel, giving way to the tooltip | As the first, and the tooltip is never covered | While the mouse is on the list, the values are only in the main window | **chosen** |

The place:

- A label's box starts 8 px right of the panel's right edge, and all start on
  one line. In that gap it carries a **notch**, 6 px deep, at the height of its
  row's middle, drawn as one shape with the label, so it points at its row. The
  words are left-aligned, against the panel.
- A label's middle is its row's middle.
- **Every whole row gets a label**, and only whole rows: a row cut by the
  list's edge gets none until it is scrolled in.
- It is all of the value labels or none of them. No room to the right of the panel
  inside the client: no labels, and the main window says so. There is no second place:
  the panel is docked at the left edge of the game's picture (measured:
  [research](expedition-helper-research.md) § "Sizes, scale and the black bars").
- Distances are at scale 1 and follow the display's scale. No label leaves the
  game's client, and none stands in what the app copies of it.

**Giving way.** While the mouse pointer is on the list, all labels of both columns
and the note are gone; they come back when it leaves.

- *On the list* means inside the box around all rows read and the scrollbar,
  cut rows and the gaps between rows included. The title is not the list. The
  scrollbar is, because dragging it moves the rows: labels that stayed up until
  the next look would stand beside the wrong rewards.
- The app asks Windows where the pointer is, the way it asks which window is in
  front: no copy of the screen, nothing sent to the game. While labels are up
  it asks at least every 100 ms, and once more right before showing them, so a
  label does not wait for the next look to get out of the way.
- **All of them, not only the ones under the tooltip**, because how far down a
  tooltip reaches depends on its text. Later, labels the tooltip does not reach
  may stay, but only if the reader can tell *this* tooltip's own box from the
  pixels; a height taken from one screenshot is not the next item's.
- **They come back only after a look that shows the same rows in the same
  places.** The list may have been scrolled meanwhile, and a remembered place
  would put a value beside the wrong row. Rows that moved are read again first.
- The app keeps reading the list while its labels are away, so rows scrolled
  past still count.

### When they show

All of these hold: *Label the combinations* is on, the game is in front, the list
of a Remnant is open, its rows were read twice alike, with the same rewards in the same
places (a look that shows the same rows as the one just read counts as the second,
whatever the marks on their runes), the pointer is not on the list, and every label has
room. They go on the first look at which one of them stops holding: another list, a
scrolled one, a closed panel. They appear, change and go in place, with no fade and no
motion. The list the hideout's Runeshape Tome opens gets no labels.

**The runes settle on their own.** All of the above goes by the rewards alone, so a rune
that reads otherwise neither delays a value label nor makes one blink (what is left:
§ "Known limits"). The rune labels need one thing more: two
looks in a row that agree on every row's runes, or that show the same picture, marks too.
Most often that is the look that brings the values. What shows until then:
§ "Rune labels", "While the runes are waited for".

**While a list is open, each look copies the list's area** and not the small one
that tells whether one is open. The small one shows the same art for every list
(measured), so a scroll changes nothing in it.

### Rune labels

What a combination **passes on** to later monsters: the runes whose tile has the gold
frame. A **rune label** says which, and the app's own verdict on it, one beside
the value label of each whole row. The app says "passes on" and never how far. It is read
before a choice, second to the value: first which row is worth the most, then what comes
with it.

**What the gold frame means**, that the rune in it goes on to later monsters, is the
owner's word and the guides'. It was not measured: the app sees the frame and nothing of
what follows from it ([research](expedition-helper-research.md) § "The marks on the runes").
The game's own text for the lit rune in slot 2 of a Remnant's own bar says that the modifier in
this slot is added to all monsters unearthed after this Remnant (one screenshot, § "Live 4"
there). In that Remnant's list, slot 2 of every row had both marks; that it is the same slot
follows from its number and its glyph. The text does not say which of the two marks means that,
and the effect was not watched.

**What it says.** The words are fixed, so a rune says the same everywhere. The *full
words* take a line for the name and one for the verdict, the *short words* one line for
both:

| The app's verdict | Full words | Short words | The verdict's colour |
|---|---|---|---|
| the best to pass on | `Power` / `take it` | `Power: take it` | primary |
| worth it | `Death` / `good to pass on` | `Death: good` | secondary |
| bad for one kind of build | `Protective` / `avoid if ranged` | `Protective: not if ranged` | primary |
| a danger | `Toxic` / `risky` | `Toxic: risky` | secondary |
| none: not sure (`Bond`, `Life`, `Rebirth`), or nothing known | `Tidal` | `Tidal` | |

The seven that are bad for one kind of build name it in both, cut short where the width
asks for it (widths of the short words, under "Place and size"):

| Rune | Full words | Short words | At 14 px type | At 12 px |
|---|---|---|---|---|
| Bloodletting | `avoid if leeching` | `Bloodletting: not if leech` | 133.6 px | 114.5 px |
| Protective | `avoid if ranged` | `Protective: not if ranged` | 129.4 px | 110.9 px |
| Adaptive | `avoid if one element` | `Adaptive: not if one ele` | 124.1 px | 106.4 px |
| Stone | `avoid if physical` | `Stone: not if physical` | 111.5 px | 95.6 px |
| Vision | `avoid if cursing` | `Vision: not if cursing` | 109.7 px | 94.0 px |
| Prismatic | `avoid if elemental` | `Prismatic: not if ele` | 103.8 px | 89.0 px |
| Ward | `avoid if culling` | `Ward: not if culling` | 103.0 px | 88.3 px |

And what else a row can say:

| The row | Words | Colour |
|---|---|---|
| passes on two runes | the short words of each, a line each, in the order of their tiles | as above |
| passes on two, and two lines have no room | `2 runes: see the app` | primary |
| passes on three or more (never seen) | `3 runes: see the app`, with their number | primary |
| has no gold frame, unless the whole list is known to have none (below) | `Passes on none` | secondary |
| passes on nothing but the rune in the box above the column, while another row passes on more | `No other rune` | secondary |
| a mark, a name or the row itself did not read, or a check failed, in this look or in an earlier one of the open list; or no two looks agreed on the list's runes for 5 seconds, and then every row says it | `Rune not read` | secondary |

**While the runes are waited for** (§ "When they show"), the labels and the last list are in
one of three states:

1. **Waiting: no rune column, no box, no runes in the last list.** Not `Rune not read`:
   nothing has failed yet, and those words would be replaced half a second later on every
   list that has one late mark.
2. **Waited for 5 seconds: `Rune not read` on every row, no box**, until two looks agree. No
   column at all also means that no row passes on a rune, so silence for good would say
   something false. The status line says nothing of it.
3. **Settled: the names.** They stay while single looks differ, so a mark that comes and goes
   does not make the column blink. Until the runes settle again a label can lose its name and
   not gain one: a row that a look refuses says `Rune not read` from that look on. When a
   row names other runes than its label does, all rune labels go, and it is the first
   state again. A mark that was not seen changes nothing.

**A name can go again.** When a later look contradicts the table, a name that stood on a
label goes: the row says `Rune not read` from then on, wherever the list is scrolled, and
so does every row when it is the list's fixed runes that disagree. How long, and what
lifts it: [`README.md`](README.md) § "How a rune gets its name".

**What speaks for every row waits for every row.** Three things do: the box `Every row
passes on`, the words `No other rune`, and a rune column left out because no row passes
on anything. They need the whole list: the rows read are known to be
all of it, as for `Best` (§ "Which tag"; prices play no part here), and none of them says
`Rune not read`. Until then each row says what its own tiles show, and nothing is said of
the others:

- A rune that all rows read so far pass on is named on each of them, like any other.
- A row without a gold frame says `Passes on none`, also while no row read so far has one.

When the last row is read, the words change in place. While the list has a row that did not
read, they do not. One row is not enough to know a rune for all of them: in the 14 screenshots
measured, of 7 different lists
([research](expedition-helper-research.md) § "The marks on the runes"), the marks stood in
the same slots in every row that was long enough, but whether the game keeps to that in
rows out of view is not established. Nor do many rows without a gold frame speak for the
rest: in one of the 14 screenshots, `gems-bottom`, ten rows had none, and the eleventh had
one. What this
costs: where two lines have no room (below), a row that passes on the shared rune and one
more says `2 runes: see the app` until the list was seen whole.

**When there is no rune label.** The whole list is known, by the rule above, and no row
has a gold frame: there is no rune column at all, as `Passes on none` on every row would
tell nothing. Such a list was never seen in the game. And a gold frame that the reader does not
see counts as none, so if a patch recoloured the frame, the column would go in the same silence
([`README.md`](README.md) § "Known limitations").

**A rune that every row passes on**, by the same rule, tells no row from another. It is
said once, in a box of its own above the column: `Every row passes on` in secondary, and
under it the rune's short words, `Cyclonic` or `Power: take it`. The rows then say only
what they pass on besides it. If no row passes on anything else, the box stands alone.

**How it is drawn.** It has to come second, and never pass for a price:

- **The labels' ground and no edge at all**, no notch and no plate. The value labels keep
  their edge, and the most valuable one its heavier edge and its plate, so that one is
  still the first thing seen. The rune label hangs on to its row by its place: level
  with the value label, and closer to it than to the rune label of the next row.
- **400 weight throughout**, where a value has 500. Names in `--color-text-primary`.
  Of the verdicts, `take it`, `avoid if …` and `not if …` are in primary too, the
  others in `--color-text-secondary`: the two that ask for something are easier to
  find, and it is the word that says which of them it is.
- `Rune not read` is quiet, without the warning colour of `Can't read this one`. A
  whole list can say it, so does every row that did not read, and it takes nothing away
  from the value.
- Never the words `Best` or `Highest`, never an amount, no new colour, no motion. Ground
  and colours are the value labels', so the contrast is that of § "Sizes".

**Place and size**, at scale 1:

| | Length |
|---|---|
| From the value label's right side to the rune label's left, the same at both type sizes | 4 px |
| Width, one for all rune labels and the box above | 156 px; 134 in the 12 px set |
| Clear room at each side of the words | 9 px |
| Height | as a value label: 28 px for one line, 46 for two; 24 and 40 in the 12 px set |
| From the box `Every row passes on` to the nearest rune label | 8 px |

- **156 px is the longest words' width.** Measured in the theme's font on 2026-12-30,
  the same in both themes: `Bloodletting: not if leech` needs 133.6 px at 14 px type and
  114.5 at 12, in a room of 138 and 119.2 (the built page, by `corner-safety`). After
  it come the other short words of the table above, `avoid if one element` (110.2),
  `3 runes: see the app` (106.5) and `Every row passes on` (106.3). Words that outgrow the box
  all the same are drawn at the size that fits, one factor for the rune column, which
  never touches the value labels' own.
- **The type is the value labels' type**, 14 px or 12, never a size of its own.
- A rune label's middle is its row's middle. The column starts beside the value labels as
  they are, 96 or 180 px wide. When they change width, as when the prices arrive, the
  column moves with them, in place and at the same moment. In the game it stood about 84 px
  further left with prices on than off, at the same height ([research](expedition-helper-research.md)
  § "Live 4").
- **The box above** ends 8 px above the first rune label; without rune labels, above
  the place that one of one line would have in the first row. With no room above it
  stands 8 px below the last one, and with room for neither it is left out: the main
  window says it. It is placed by its own column. The note beside it does not move, so
  the two may end at different heights.

**Without room.** The value labels are placed first, as if there were no runes. Then
the first of these that fits is taken, for the whole column:

1. the full words;
2. the short words;
3. the short words, with `2 runes: see the app` on each row that passes on two;
4. no rune column, and the value labels alone.

It fits when all of it is inside the client, clear of what the app copies, and two rune
labels are at least 4 px apart. At 2560 × 1440 the full words fit (rows 63 px on, 50
needed). At 1920 × 1080 (47 px on) two neighbours of two lines fit in the 12 px set,
which needs 44, and not in the 14 px one: so there the short words show while the values
are in 14 px type (computed). The third step fits wherever the value labels
do, so only the client's right side can bring the fourth. The last list has the runes in
full words in every case. The status line counts the value labels, whatever becomes of
the runes.

**When they show.** With the value labels and never without them: every rule of § "Where a
label goes" and § "When they show" holds for them too. They need no prices, so with *Get
prices* off they stand beside `No price`. They have no switch of their own.

### Known limits

They are kept as they are. The guide has the others
([`README.md`](README.md) § "Known limitations").

- **Windows' scale above 100 %.** The labels grow with it and the game's rows do
  not. The closest rows are 47 px apart at 1920 × 1080 and 63 at 2560 × 1440
  (measured). Two neighbours with labels of two lines then have room at 1080 in
  the 12 px set at 100 % and not at all at 125 %, and at 1440 up to 125 % and not
  at 150 % (computed): no label is shown then, and the main window says so.
- **A Remnant's own rune bar.** The game draws it beside the panel, so a label
  can lie over a part of it, and with two columns over more of it. Clicks go through
  the label.
- **The game's words `GAME PAUSED`.** They stand beside the first row, whose rune label,
  or the box above it, can lie over a part of them. Where the words are was measured on
  the screenshots, by the colour of their letters
  ([research](expedition-helper-research.md) § "The panel"); where the column ends is
  computed:

  | Client | The words, x | y | The column ends beside narrow value labels | Beside wide ones |
  |---|---|---|---|---|
  | 1920 × 1080 | 841 to 1079 | 142 to 167 | 860: over their first 19 px | 944: over 103 px |
  | 2560 × 1440 | 1123 to 1437 | 189 to 222 | 1058: clear of them | 1142: over 19 px |

  At 2560 × 1440 the screenshots of § "Live 4" show both cases so: clear of the words beside
  narrow value labels, and over a part of their first letter beside wide ones.
- **One unsteady mark holds back every rune label**, and not only its own: a name rests on
  checks over all rows in view, and the box and `Passes on none` speak for the list. There is
  no column, then `Rune not read` on every row (§ "Rune labels"). The values are untouched. Only a
  picture that changes in more pixels than the light under the mouse does, such as a gold
  frame drawn or gone in full, takes them away for the length of one read, because the app
  cannot know before it reads that only a rune changed. Neither was seen in the game.
- **Three builds are cut short.** Where only the short words have room, `leech` stands for
  leeching and `ele` for elemental or, in `one ele`, element. The last list has the full
  words. `avoid if` or the full build in the short words would need 140 to 164 px.

### Label states

One view fixture, `labels-<state>.json`, and one preview each.

| State | What it shows |
|---|---|
| `best` | four rows with values, `Best` on one, narrow |
| `equal-best` | `Equal best` on two of three rows |
| `highest-known` | `Highest known`, `few trades`, all three no price reasons, an unread row, and the note `3 no price, 1 not read` |
| `equal-highest-known` | the tie of a list with an unseen part, `More rows: scroll the list` |
| `may-be-more` | every row priced, `Highest known`, `There may be more rows` |
| `best-out-of-view` | values without a tag, `Best is above:` and its value |
| `one-row` | one value, no tag, no note |
| `no-ids` | rows without an exchange id, each with its own reason, no tag, no note |
| `waiting` | `No price yet` on each row but one without an exchange id, `Asking for prices` |
| `no-prices` | `No price`, the note with a short reason |
| `prices-off` | `No price`, one row with its own reason, the note `Prices are off:` / `turn on in Expedition Helper`, no tag |
| `tight` | rows 45 px apart: the 12 px set |
| `away` | nothing: the pointer is on the list |

For the rune labels six more, by their fixtures' full names. The value labels in them
are what they would be without runes:

| State | What it shows |
|---|---|
| `labels-runes` | full words beside values of both shapes: `take it`, `good to pass on`, `avoid if physical`, `risky`, the names `Rebirth` and `Fire` alone, and one row that says `Passes on none`; `Best` on a row whose rune is not the one to take |
| `labels-runes-two` | rows that pass on two runes, a line each, one of them `Bloodletting: not if leech`; a row with one |
| `labels-runes-fixed` | a list seen whole, every rune read: the box `Every row passes on` / `Cyclonic`; under it rows with another rune, and one with `No other rune` |
| `labels-runes-unread` | `Rune not read` beside a value and beside `Can't read this one`, between rows that all pass on one rune: each names it, and there is no box |
| `labels-runes-tight` | rows 47 px apart, values in 14 px type: the short words |
| `labels-runes-prices-off` | `No price`, the note for prices turned off, and the runes all the same |

## Main window

`index.html`, titled "Expedition Helper", in the taskbar, one instance.
480 × 720 by default, resizable, usable from 400 × 480. Exile draws the steel
frame flush with the window's edges, 48 px corners, over the masonry; nothing
is painted over the frame's art. Title, status line and foot stay; the middle
is the one part that scrolls. Two exceptions, from the audit of the built pages
([review](design/review-pages.md) § "Where the pages depart from"): in a page
under 420 px high, which takes a larger text size, everything scrolls as one; and
in a Windows contrast theme the masonry and Exile's own select and switch give way
to plain ones. From the top:

1. **Expedition Helper** (`h1`), and under it the **status line**: what the app
   is doing now, or what keeps it from working.
2. **Label the combinations**: a switch, on by default. Help: "When a list
   opens at an Expedition Remnant. Off: the app does not look at the screen."
3. **Get prices**: a switch, off by default (§ "The prices switch"). Help: "Asks
   GGG's public exchange data (web.poecdn.com) when turned on, then once at each
   start. Sends nothing about you, the game or the screen."
4. **League**: a native select. It offers the leagues of the answer, and always
   the saved one; with prices off, the saved one alone. A change re-prices the last
   list and the labels from the answer already held, and sends nothing.
5. **The prices line**, under the league: that prices are off, or the hour, its
   date and its age, or why there are none.
6. **Last list** (`h2`): the last list read, in words, with the runes it passes on.
   This is the way to read it without the labels.
7. **Updates** (`h2`): the switch *Automatically check for updates*, off by
   default, and *Check now* (§ "Updates").
8. The foot: **Theme**, a native select, Exile or Claude; the version, and a newer
   one when a check found it; "Created by ST4H".

2 to 5 are one section, 6 the next, 7 the last; in Exile each is a panel, black at
45 % with a fine steel edge. Every control saves itself. Text is `--size-row` for
the status, control labels and result, `--size-step` for help, rows and the update
lines, `--size-caption` for column heads and the foot, each on its token's line
height. Titles are in the theme's caps face, 13 px or more.

**The switches do not depend on each other.** *Label the combinations* says
whether the app looks at the screen, *Get prices* whether it asks GGG,
*Automatically check for updates* whether it asks GitHub by itself. Each works, and
says what it says, whatever the others are.

**Why 720 high.** Scrolled to its top, the window shows a list of seven priced
rows whole, when no runes are named in it (with them: § "Last list"). On the built
page (measured in headless Edge, 100 % scale) the seventh row then ends 50 px above the edge of the part that scrolls in Exile and 92 in
Claude, and the heading *Updates* shows whole below it, which tells that there is
more. With the line under a qualified result the row ends 30 and 74 px above, and in
Exile the heading is just out of sight; at 680 that line would cut the seventh row by
10 px in Exile. On a first start everything fits without scrolling.

### The prices switch

Off until the player turns it on; a settings file without it, from a version
before the switch, means off. It stands above the league and the prices line
because it governs both.

**When a request goes out**, one at most at any time:

- when the switch is turned on, unless the app already holds the answer for the
  hour it would ask for, or GGG has asked it to wait, or sent something it could not
  read, for that same hour. A request that got no answer is sent again;
- once at each start, with the switch on.

Nothing else sends one: no timer, no league, no list, no other setting. So the
help's "when turned on" is the most it can be. Turned off and on within the hour,
the answer held is used again at once; after a newer hour is out, off and on asks
for that one. Turned off before the request has left, none is sent; turned off while
it is out, its answer is kept and not shown, and turned on again meanwhile, no second
one goes out.

With prices off:

- the prices line says so in the primary colour, without `!`: nothing went wrong.
  It names the switch, in quotes, for a player who came from the note beside a list;
- the league stays where it is, with the saved league alone: the others' names come
  with GGG's answer, and the line says that too;
- the status line is what it would be with prices on. It tells about looking.

### Updates

The shared update flow ([`app-updates.md`](../app-updates.md)), in the words and
states of the sister apps, below the last list: it is looked at rarely, and may be
scrolled to. From the top:

1. **Automatically check for updates**: a switch, off by default. Help: "Asks
   GitHub whether a newer version is out: when turned on, at each start, then once a
   day. Downloads nothing until you press the install button. Off: contacts GitHub
   only when you press a button here." To stay at three lines the help leaves
   out two rules of the shared updater, which the guide gives (below, and
   [there](README.md#command-reference), "When an automatic check goes out").
2. **The check's line**, and under it **the install's line** when it has one, as
   the two tables below give them. An available version's line has 500 weight. A
   failure starts with `!`, in the warning colour, and its wrapped lines hang after
   the mark.
3. **The download**, only while one runs: a flat bar, the numbers (`6.7 MB of
   12.3 MB`, in KB under one MB) and **Cancel**, in one row that may wrap. If the
   size is not known there is the number of what came and no bar.
4. **The buttons**: the install's own first, when there is one, then **Check now**,
   which is always there.

| Check | Line |
|---|---|
| `idle` | `Not checked yet.` |
| `checking` | `Checking for updates…` |
| `up-to-date` | `You have the latest version (1.0.0).` |
| `available` | `Expedition Helper 1.1.0 is available. You have 1.0.0.` |
| `no-release` | `No Expedition Helper release is published yet.` |
| `failed` | `! Could not check for updates: <reason>.` A newer version already known stays, with its button |

| Install | Line | Button |
|---|---|---|
| `none`: no newer version is known | none | none |
| `ready` | none | **Install 1.1.0 and restart**, the primary one |
| `unsigned` | `1.1.0 is available but cannot be installed: the release is not signed.` | none |
| `downloading` | `Downloading Expedition Helper 1.1.0…` | **Cancel**, beside the bar |
| `verifying` | `Checking the signature of Expedition Helper 1.1.0…` | none |
| `restarting` | `Expedition Helper 1.1.0 is installed. Restarting…` | none |
| `failed` | `! Could not install Expedition Helper 1.1.0: <reason>.` | **Try again**, the primary one |

The lines, the reasons and the label of the install button are `ep-update`'s, the
same in all the apps that update themselves. The reasons:

- of a check: `GitHub did not answer in time`, `GitHub could not be reached`, `the
  connection to GitHub was not secure`, `GitHub's answer was too large`, `GitHub's
  answer could not be read`, `GitHub refused the check for now (rate limit), try
  again later`, `GitHub answered 500`, `the request failed (error 12345)`, `the
  request stopped unexpectedly`, `this build cannot check for updates`;
- of an install: a request's again, or what is wrong with the download (`the
  download ended early`), the signature (`the update is signed with another key`),
  the app's folder (`the app's folder cannot be written (permission denied)`) or
  the exchange of the two files (`the new version could not be put in place
  (permission denied)`). `ep-update` holds the whole list (`check.rs`,
  `signature.rs`, `swap.rs`, `updater.rs`).

**When an automatic check goes out** (read in `ep-update`'s `updater.rs`): with the
switch on, and no check or install running, as soon as one of these holds:

- no check, automatic or by *Check now*, has started in this run of the app;
- the last check started 24 hours ago;
- the last check was an automatic one that failed an hour ago. If that one fails too,
  the next is again an hour later, so while GitHub cannot be reached the app asks
  about once an hour and not once a day. A *Check now* ends that, whether it works
  or fails: the next automatic check is then due 24 hours after it.

So turning the switch on sends nothing by itself when a check already started in this
run: the next one waits for the 24 hours, or for the hour after a failed automatic
one. The app keeps no time between runs, so the next start with the switch on checks
again. An automatic check looks at the switch once more right before its request
leaves (`eh-app`'s `updates.rs`). Turned off by then, it sends nothing and counts as
not started: the line goes back to what it said before, and turning the switch on
again checks at once.

How they behave:

- **Nothing is downloaded before the install button is pressed**, and that button
  says that the app restarts. No link and no button opens a web page.
- ***Check now* rests** while a check or an install runs, and the install button
  while a check runs. A resting button keeps its place, its words and the focus, is
  announced as unavailable (`aria-disabled`), and a press sends nothing. It is drawn
  in `--color-text-secondary` on the plain button's ground, with
  `--color-panel-divider` for its edge; the line above says what is going on. The
  family's disabled colours are not used: their words would have 2.3:1 in Exile.
- ***Cancel* is beside the bar and not where the install button was**, so a second
  click on that button cannot stop what the first one began. If the button with the
  focus goes away, the focus moves to *Check now*, which rests while an install runs.
  The page scrolls to it only if the keyboard was used.
- **A newer version is said in the foot too**, which never scrolls away:
  `Version 1.0.0, 1.1.0 is available`. Under a long list the section is out of sight.
  Nothing about an update is ever said beside the game's list.

The buttons are the family's, `--size-button` high (28 px in Claude, 32 in Exile):
plain ones on `--color-action-secondary-bg`, the primary one on
`--color-action-primary-bg` at 700 weight, one primary at most. The bar is 8 px
high, `--color-edit-accent` on `--color-panel-sunken`, with a 1 px edge in
`--color-panel-divider`, since Exile's track is as dark as its panel; a Windows
contrast theme keeps the native bar.

### Last list

- **The result**, one line at 500 weight, then in secondary what kept a row
  from being best.
- **The rows**, a native table with the heads Reward and Value, in the list's
  order, rows scrolled past included. Left, the quantity and the reward's name
  from the app's data, never the text read off the screen, after the same plate
  as on its label. Right, the value; under it `few trades` or the reason.
- An unread row keeps its place: `Row 4: can't read this one`, in the warning
  colour. Rows are counted from the first one seen.
- With prices off, or not in, each row keeps its place and says `No price` or `No
  price yet`, as on its label.
- It stays when the panel closes and is replaced by the next list. It shows
  while the labels are away, have no room, or stand over a game on another
  screen.
- Seven priced rows without runes show at the default size without scrolling: with
  the window at its top, the seventh ends above the edge of the part that scrolls.
  *Updates* follows below and may be scrolled to.

**With runes**, whenever the list would get a rune column or the box above it, and
also when that had no room. While the runes are waited for it has none, and after 5 seconds
`Rune not read` under each reward, by the labels' own three states (§ "Rune labels"); a list
that closes meanwhile stays as it was. The result, the values and the rows never wait for
them.

- **Under each reward, what it passes on**, in secondary: the full words on one line, the
  name and the verdict with a colon between, `Power: take it`, `Protective: avoid if
  ranged`, `Tidal`. Each rune has a line of its own, three and more as well. A row
  without one says `Passes on none`, `No other rune` or `Rune not read`, as on its label.
  The first head becomes `Reward, and what it passes on`. A row that did not read keeps
  its one sentence, which says it all.
- **A rune that every row passes on** is said once, on a line between the result and the
  table: `Every row passes on Cyclonic.`, with a verdict `Every row passes on Power: take
  it.` The rule is the labels' (§ "Rune labels"): only for a list seen whole in which every
  rune read. For any other, also one that closed before its end was seen, each row names
  the rune and the line is not there. The rune that every row has but none passes on is
  not mentioned: it helps no choice.
- **Why, below the table:** one sentence or two for each rune named above that has a
  verdict, in the order in which they first come up, each once: the name, the verdict's
  full words, then the reason as the app's data gives it, in the app's own voice.
  `Protective, avoid if ranged. Its monsters may raise shields that a ranged character has
  to step inside of.` A rune without a verdict gets none. Nothing stands under the reasons:
  no source and no date.
- **Four rows show whole at 480 × 720, not seven.** The line under the reward makes a
  priced row 49 px high in Exile instead of 29, and 45 in Claude instead of 27. Measured
  on the built page (headless Edge, 100 % scale, one rune a row, rewards that need one line),
  with the window at its top: the fourth row ends 36 px above the edge of the part that
  scrolls in Exile and 82 in Claude, with the line for a rune that every row passes on.
  With the line under a qualified result as well it is 16 and 64. The fifth shows whole in
  Exile only without both lines, by 7 px. So the rule for a list with runes is **four
  rows**, held on `window-runes`; the seven hold for a list without. A higher window was
  rejected: seven rows would need about 850 px, more than a 1080p screen has free at 125 %.

### Words

| What | Form |
|---|---|
| Status, off | `Off: the app is not looking at the screen.` |
| Status, game not in front | `Waiting for Path of Exile 2 to be in front.` |
| Status, game in front, no look has worked yet | `Looking at the game.` |
| Status, the last look that worked saw no list | `Ready: no list seen. Open one at an Expedition Remnant.` |
| Status, a list is open and its first read under way, 5 seconds at most. It stays while the pointer has been on the list since before any label was shown in this run | `Reading the list.` |
| Status, labels up or away | `5 labels beside the list; they step aside for the mouse.`; one: `1 label beside the list; it steps aside for the mouse.` |
| Status, no room | `No room for the labels: the last list is below.` True without prices too |
| Status, the app cannot look or read | § "When the app cannot look or read" |
| Prices, off | `Prices are off. Turn on "Get prices" for values and other leagues.` |
| Prices, asked | `Asking GGG's exchange data for the hour to 15:00 UTC, 2026-12-28.` |
| Prices, in | `Prices from the hour to 15:00 UTC, 2026-12-28, 2 hours old.`; the age counts from the hour's end, in whole hours, then days |
| Prices, no answer | `! No prices: no answer from GGG. The app asks again at its next start, or when you turn prices off and on.`, in the warning colour |
| Prices, GGG asked to wait, or sent something else than the feed's answer | `! No prices: GGG asked to wait. The app asks again at its next start, or when you turn prices off and on in an hour.`, in the warning colour; the other with `answer not understood` |
| Prices, the PC's clock reads a time before the first hour the app asks for; nothing is sent | `! No prices: this PC's clock is behind the first hour the app asks for. Set the clock, then turn prices off and on.`, in the warning colour |
| Prices, none for the league | `! No prices for <league>: GGG's data for the hour to 15:00 UTC, 2026-12-28 holds no trades for it. If you play in another league, pick it above. The app asks again at its next start, or when you turn prices off and on in an hour.`, in the warning colour |
| Result, best | `Best: 10x Divine Orb, 10 Divine.` |
| Result, tie | `Equal best: <reward> and <reward>, 1.25 Divine each.` |
| Result, qualified | `Highest known: <reward>, 1.25 Divine.` (`Equal highest known: …`), then `2 rows have no price and 1 row did not read, so none is marked best.`; `More rows were not seen, so …`; `There may be more rows, so …` |
| Result, one row | `One row: <reward>, 45 Exalted.` |
| Result, none priced | `No row has a price.` |
| Result, none priced because prices are off: a row has an exchange id | `No row has a price: prices are off.` |
| A rune that every row passes on, once the whole list was seen and every rune read | `Every row passes on Cyclonic.` |
| What a row passes on; why | § "Last list", "With runes" |
| Nothing read yet | `None read yet. The next list you open is written here, with every value the labels show.` |
| Nothing read yet, prices off | `None read yet. The next list you open is written here, without values while prices are off.` |
| Update lines | § "Updates" |

**A failure line says what really brings the next request** (§ "The prices
switch"). `in an hour` is enough if the PC's clock was right when the request went
out, because the app asks for whole hours: an hour later a newer one is out. Until
then turning prices off and on sends nothing, so the line does not send the player to
try it at once. If the clock was ahead then and has been set right since, turning
prices off and on sends nothing until, by the clock, a later hour than the one asked
for is out, which can take longer than the line says. The next start asks at once.

The status line does not change when the labels step aside: it would flicker
with every move of the mouse. The app never switches league by itself, and
never says or hints that one has ended: a league missing from one answer has
not thereby ended. `Hardcore`, on the trade site's list of 2026-12-17, was
missing from the hour captured that day (`ep-prices`, `league.rs`) and from the
hour to 19:00 UTC, 2026-12-28 (counted in the saved answer).

### When the app cannot look or read

An app that cannot see or read the list must never call itself ready. Each of
these is said on the status line, in the warning colour, with a leading `!`:

| State | Form |
|---|---|
| Windows has no English OCR; asked once, at the start, and the app then does not look at all | `! Can't read any list: Windows has no English OCR. Add it in Windows, then start the app again.` |
| A call failed | `! Can't <what>: <call> failed.` `<what>` is `find the game's window`, `see the game`, `read the list` or `show the labels`; `<call>` is the system call's own name, as in the log (`BitBlt`) |
| The app's own watch ended, by an error in it or because its thread did not start. Nothing looks at the game until the app is started again | `! Can't see the game: the app's own watch failed.` |
| The game is in front, and the app knows no place for the list in a window of its size | `! Can't look for the list: its place is not known for a game window of 1920x1200. Try another size.` The size is the game's client area in pixels |
| 10 black copies in a row, about 5 seconds | `! Can't see the game: 10 black copies in a row. It has to run windowed or borderless.` |
| The small area says that a list is open, and two looks in a row find no rows in it | `! Can't read the list: something like it is open, but no rows were found in it.` |
| Rows found, and not one of them gave any text | `! Can't read the list: its 5 rows gave no text. Open it again for another try.`; one: `its one row gave no text` |
| Rows found, and 5 seconds without two reads alike in their rewards. Runes that differ are not said here (§ "Rune labels") | `! Can't read the list: 5 seconds of reads, no two alike. Open it again for another try.` |

- **`Ready` is earned by a look.** It needs English OCR and a copy of the small
  area that was taken without an error, was not black and showed no list. Until
  one such look since the game came to the front or *Label the combinations* was
  turned on, the line is `Looking at the game.` A failed call takes `Ready` away
  at once, black copies at the tenth in a row: a black copy is not a look that worked,
  but from the first to the ninth the status line keeps what it said.
- **`Ready` says what was seen.** The app cannot tell a closed list from one it
  does not recognise, so it claims neither: `no list seen` with a list open on
  the screen tells the player that this one was not recognised.
- **A size without a known place is no `Looking at the game.`** Nothing is
  copied at such a size, so no look can work for as long as the game keeps it.
  The line names the size, for the player to change, and goes at the first look
  that finds the game at a size with a place. It promises nothing about any
  other size.
- **`5 labels beside the list` is earned too**: only once the label window was
  shown without an error. When the rows change and no two reads have the same
  rewards for 5 seconds, the count gives way to the line above. A long scroll can bring
  that up; the next two reads alike take it away.
- **A failure stays until what failed works again**: that call, a size with a
  place for the list, a copy that is not black, a list that reads. Closing the
  list does not clear it, nor does leaving the game: with one screen, the
  player sees the main window only while the game is not in front. Only the
  line for no rows goes at the first look that sees that panel closed, since it
  may not have been a list. The line for the watch's end stays until the app is
  started again.
- **One line at a time**, the first that holds: off, the watch's end, no English
  OCR, a failed call, a size without a known place, black copies, a list that did
  not read, then the ordinary states. The size comes before black copies because the line
  for those asks for a windowed game, which may be what brought the new size.
  Switching off and on forgets every failure but the missing OCR and the watch's
  end.
- Rows that gave no text still get their labels, `Can't read this one`; the
  status line then gives the failure and not the count.

The 5 seconds, the 10 copies and the two looks without a row are chosen, not
measured; the 10 is Crafting Helper's. It takes two looks because one can fall
into the moment the panel is being drawn.

### Window states

One fixture and one preview each: `empty` (nothing read yet, `Ready`), `best`,
`highest-known`, `equal-best`, `asking`, `failed` (the prices), `league-empty`,
`off`, `not-in-front`, `first-look`, `no-room`, `long-list` (more rows than
fit); and for the app that cannot look or read, `no-ocr`, `call-failed`,
`black-copies`, `list-no-rows`, `list-no-text`, `list-unsettled`. A size
without a known place and the watch's end have none: the page draws them as it
does `black-copies`, in other words.

For the prices switch, two more, by their fixtures' full names:

| State | What it shows |
|---|---|
| `window-prices-off` | a first start: prices off, nothing read, `Ready` |
| `window-prices-off-list` | prices off, a list read: `No price` on each row, `No row has a price: prices are off.` |

For the runes, one more:

| State | What it shows |
|---|---|
| `window-runes` | a list seen whole, seven priced rows that read, each with one line under the reward: runes with every kind of verdict, two without, and a row that says `No other rune`; the line for a rune that every row passes on; the reasons. Its fourth row shows whole at 480 × 720 |

And for the updates section one per state, `window-updates-<state>`, each drawn
over the view of `window-prices-off`, its own part in
`fixtures/app-settings/<state>.json`; the preview is `/?state=updates-<state>`. In
them 1.0.0 runs and 1.3.0 is the newer version, the one the shared signature
fixtures are signed for:

| State | Check | Install |
|---|---|---|
| `window-updates-idle` | not checked yet | none |
| `window-updates-checking` | checking, *Check now* resting | none |
| `window-updates-up-to-date` | the latest version | none |
| `window-updates-available` | 1.3.0 is available, in the foot too | the install button |
| `window-updates-no-release` | no release published | none |
| `window-updates-failed` | `!` and the reason, 1.3.0 still known | the install button |
| `window-updates-install-unsigned` | available | the line, no button |
| `window-updates-install-downloading` | available | the bar, the numbers, *Cancel*; *Check now* resting |
| `window-updates-install-verifying` | available | the line; *Check now* resting |
| `window-updates-install-restarting` | available | the line; *Check now* resting |
| `window-updates-install-failed` | available | `!` and the reason, *Try again* |

## Accessibility

- Native controls (checkbox with `role="switch"`, select, button, progress,
  table), each with a visible label or, for the bar, the name "Download", 28 px
  high or more but for the bar, with the theme's focus ring. Each switch is
  described by its help.
- The window has four polite live regions: the status line, the prices line, the
  last list's result, and the update lines. The prices line is one because it is the
  answer to the switch above it. The rows, the runes with their reasons, and the
  download's numbers are not announced; they are there to be read.
- The labels take no focus and are not announced. Everything they say, the runes
  included, is in the last list, which follows Windows' text size setting, as the labels cannot.
- Text contrast at least 4.5:1 (measured on the built pages: 6.4:1 at the least on
  a label, 7.6:1 in the main window), no text under 12 px but for the case in
  § "Sizes", usable at text 200 %. Of the new controls, computed: 6.8:1 at the least,
  a resting button in Exile.
- No motion beyond the family's 120 ms control transitions, so no bar that runs
  back and forth for a download of unknown size; none under
  `prefers-reduced-motion`, and none on the labels.

## Not established

What the screenshots of 2026-12-28, the two sessions of 2026-12-29 and the two of
2026-12-30 answered, and what stays open. The sections named are the
[research doc](expedition-helper-research.md)'s; all five are written down in its
§ "Live sessions".

Answered:

| Was open | What was measured | Where |
|---|---|---|
| The panel's right edge, the rows' heights and distances | At 2560 × 1440, 1920 × 1080 and 3440 × 1417 every length follows the client's height; two lines fit at 100 % scale, at 1080 in the 12 px set | § "Sizes, scale and the black bars", § "Rows" |
| Whether the panel is docked left | Yes, at the left edge of the game's picture, which at 3440 × 1417 starts behind a black bar | the same |
| Whether other parts of the game's screen stand right of the panel | Yes: a Remnant's own rune bar and its button (§ "Known limits") | § "Live 1" |
| Whether the scrollbar shows that all rows were seen | It shows on the list of 14 rows and not on the one of 7, and its thumb tells which end is reached. The app calls an end reached only when the outermost row agrees | § "Scrollbar" |
| How the labels look over the game | In five shots at three sizes each stood beside its own row, readable, and nothing lay over the list, its runes or the game's text. At 1920 × 1080 labels of two lines stood on neighbouring rows in the 12 px set without touching. The owner saw nothing wrong | § "Live 2" |
| How the rune labels look over the game | At 2560 × 1440, in three shots of two lists, each stood level with its own row, right of the value label, and could be read, with one line and with two. None lay over a Remnant's rune bar; for `GAME PAUSED` see § "Known limits" | § "Live 4" |
| Whether a rune or value label blinks while a list is left alone | No, by the owner's word, asked after ten seconds. The log had no new line for 52 seconds then, but it has none for a blink either, so nothing but his eye measured it | § "Live 5" |
| Whether they give way | Yes: with the mouse on a row and its tooltip open no label and no note showed, and in the later session no rune label either | § "Live 2", § "Live 4" |
| Whether an open list reads twice alike well within 5 seconds | Yes, in every list left open: the labels came within about a second of the first look, and about a second after a list of 19 rows had been scrolled through. The line for unsettled rows never came | § "Live 2" |
| Whether the note for prices turned off shows over the game | Yes: in one shot at 2560 × 1440 both its lines could be read, with `No price` on the two rows | § "Live 3" |
| Whether values and `No price` take each other's place with the list open | Yes, by the owner's word and the label window's text: values came, went and came back as *Get prices* was turned on, off and on | § "Live 3" |
| 3440 × 1440 without a title bar | The list is found there. There is no black bar, and the panel starts at the client's left edge | § "Sizes, scale and the black bars" |

Open:

| Open | What rests on it | Closed by |
|---|---|---|
| Whether every tooltip opens only for the row under the mouse, right of the panel. Two were seen: both from the panel's right edge, starting above the row and reaching below it (§ "The row under the mouse, and its tooltip") | giving way by the pointer | not planned; two rows were tried |
| What a gamepad does: a row chosen with no mouse on the list may open the tooltip under the labels | the same | not planned; a known limit until tried |
| Whether the list can change in place while it is open. It was **not observed**: choosing a combination closes the list, and the first eight rows were the same when it was opened again (§ "Live 1") | the rows remembered since the panel opened. If it does change, a row that is gone could keep `Best` from a visible one until the list closes | not planned; a known limit until seen |
| Other sizes: clients lower than 1080, and when the game draws black bars beyond the two wide sizes seen (§ "Not established") | whether the list is found there. Where its place is wrong, no label shows | a screenshot at that size |
| Whether the small area can come back black with nothing wrong (a loading screen, a dark map). The line for it showed once, for two seconds; what the game showed then was not noted (§ "Live 2") | how often the line for black copies shows without cause; its words are true either way | not planned; a known limit until seen again |
| Whether one answer of the feed lists everything that traded in its hour | no words here: a reward or a league missing from the answer is said to be missing from the data (§ "Why a row has no price") | not planned; [`rewards-data.md`](rewards-data.md) § "Not established" |
| How the labels that the shots do not hold look over the game: the two for a tie, `No price yet`, and the notes for a request that is out or failed. For the look of all of them there are only the previews and the page tests. (`Best` alone and `few trades` are in the shots of § "Live 4") | nothing but their look; they share the form of the ones seen | not planned |
| What of the rune labels the sessions did not show: the verdicts' words that § "Live 5" names as missing under `verdict-words`; whether `take it` beside one row and `Best` beside another confuse; `Passes on none`, `No other rune`, the box above the column, the short words, `2 runes: see the app`; any size but 2560 × 1440 | the column's look; for these a mock ([review](design/review-runes.md)) and the built pages, in a browser | the words of the verdicts: § "Live 5"; the rest is not planned |
| Whether there is a list in which no row has a gold frame. None was seen | the rune column left out without a word (§ "Rune labels") | not planned; a known limit until seen |
| Whether a look can meet a half drawn panel, with rows and not yet all of their tiles, marks or scrollbar | how often a name is refused without cause. The next looks put it right, unless the list is scrolled before the rune labels came: then `Rune not read` stays until it is opened again | not planned; a known limit until seen |
| Whether the game calls a rune what the app calls it, for 33 of the 34. The names are poe2db's (a reading of its page). `Fire` is answered: the game's text at that glyph begins "Fire Rune" (§ "Live 4") | every other rune's name on a label and in the last list | not planned |
| Whether a rune passed on does reach every later monster. The game's own text for the lit rune in slot 2 of a Remnant's own bar says that it is added to all monsters unearthed after this Remnant (§ "Live 4"). That this is the slot with both marks in the list is an inference from its number and its glyph; three guides agree and one does not. The effect was not watched | nothing: the words are "passes on" | not planned |
| An update installed by the running app. None of the family's apps has run one from a real release ([`app-updates.md`](../app-updates.md)) | the lines from `verifying` on, and the restart; `ep-update`'s tests hold the steps | the second release of the app |
| Whether the labels come back after their window was closed from outside. It happened once, by mistake: the status line said `! Can't show the labels: get_webview_window failed.`, and the window was not back 31 seconds later, when the app was closed (§ "Live 3"). Whether a player can close it is not established either | the labels; a new start showed them again | not planned; a known limit |
| Whether the labels leave when *Label the combinations* is turned off with a list open. No list was open when it was (§ "Live 2"), and Live 3 did not turn it off | nothing drawn; `eh-app`'s tests hold it (`nothing_is_copied_with_the_switch_off`) | not planned |

## Not in this version

The runes of a row that are not passed on, whether you own them, which runes you
already carry, how far one is passed on, what a rune does number by number, a setting
for your build, a switch for the rune labels, the price of one, a price
history, prices asked for on a timer or kept from one start to the next, a button to
refresh them, updates installed without a press, word of an update beside the
game's list, the Runeshape Tome, labels on vendors or items, a hotkey, a size
setting for the labels, and any motion.
