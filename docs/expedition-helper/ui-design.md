# Expedition Helper — UI Design

Expedition Helper has two windows: **labels** over the game, one beside each
Runeshape combination while the list of an Expedition Remnant is open, and one
ordinary **main window** with the switch, the league, where the prices are from
and the last list in words. The labels answer one question, *"which of these is
worth the most, and how sure is that?"*; the main window answers *"is it
working, with which prices, and what did the last list hold?"*.

This is the direction the pages follow, written before any page exists. Its
critique, the alternatives and what was decided:
[`design/review-direction.md`](design/review-direction.md). The product brief:
[`PRODUCT.md`](../../apps/expedition-helper/PRODUCT.md). The labels start from
Crafting Helper's reveal badges
([its `ui-design.md`](../crafting-helper/ui-design.md) § "Reveal badges") and
keep their shape, type and grounds, so the two apps read as one family.

Every size below is the label's own. **No size, colour or place of the game's
panel is established yet**: what is known was read off pictures, and nothing
is coded from them (§ "Not established").

## Principles

- **Rust decides, the page renders.** Every word of a label, a note, a status
  line and the last list comes from Rust as sent; the pages place and draw.
- **Refuse, never guess.** A row that could not be read says so. A tag never
  claims more than the app has seen: the bare word `Best` has one meaning.
- **Never colour alone.** The best row is told by a word, the plate behind it
  and a heavier edge. Unread rows and failures are told by words.
- **Every row gets an answer.** A row with no price says why: an empty place
  would look like a bug, or like "worth nothing".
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

### Which tag

| Rows read since the panel opened | Tag | Note (§ "The note") |
|---|---|---|
| every row priced, and known to be the whole list | `Best` on the dearest | none |
| the same, with equal values at the top | `Equal best` on each | none |
| some row has no price, some row did not read, or rows may be unseen | `Highest known` on the dearest priced row (`Equal highest known` on each of a tie) | what is unknown |
| one row in all | none, its value alone | none |
| no row has a price | none | none when each label gives its own reason; else the reason |
| the dearest row, and every row equal to it, scrolled out of view | none on any visible row | where it is, and its value |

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
one.

### Before the prices, and without them

| State | A row with an exchange id | The note |
|---|---|---|
| Prices asked for, not in yet | `No price yet` | `Asking for prices` |
| The request failed | `No price` | `No prices this time:` and the short reason |
| The hour's answer holds no trades for the league: it does not name it, or names it without trades | `No price` | `No prices this time:` / `none for this league` |
| The PC's clock reads a time before the first hour the app asks for, so nothing was sent | `No price` | `No prices this time:` / `PC clock is behind` |

A row without an exchange id keeps its own reason in all four, and an
unread row its own words. The shared reason is said once, in the note, not on
every label. When the prices arrive, the values replace the words in place.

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

- **One width for every label of a set and its note: 96 px, or 180 px** when
  the set holds a note, `few trades`, a reason, `Can't read this one`,
  `Highest known`, `Equal highest known` or `under 0.1 Exalted`. Measured in
  the theme's font, with 9 px of padding a side: the widest words of the first
  group need 95 px, of the second 175 (`under 0.1 Exalted, few trades`), and
  the longest ordinary note 151. In a box of 160 px that ordinary cheap row
  would shrink the whole set, the 12 px one to less than 12 px. The built page
  measures them again.
- The box is fixed by the kind of words, because Rust places the labels before
  the page draws them. Words that outgrow it all the same are drawn at the
  size that fits, one factor for the set, as on the reveal badges; `12500
  Exalted, scroll down` needs 161 px and fits. Words are never cut.
- Boxes follow the display's scale, not the client's height, and not Windows'
  text size setting; the main window is the place that grows with it.
- **Rows closer together than the labels are high**: if two labels would stand
  less than 4 px apart, the whole set is drawn once smaller, at 12 px type
  (6/7 of every size: 24 and 40 px high). If that does not fit either, no label
  is shown and the main window says so. No third layout, no text under 12 px.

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
| Inside the row | Nearest to the reward; free of the tooltip | Free room in a row is not established, and it hangs on the number of tiles and the length of the name, so the tightest row would decide for the list and labels would change place from list to list, which the owner disliked in Crafting Helper. The labels would lie in the picture the app reads | rejected |
| Beside the panel, giving way to the tooltip | As the first, and the tooltip is never covered | While the mouse is on the list, the values are only in the main window | **chosen** |

The place:

- A label's box starts 8 px right of the panel's right edge, and all start on
  one line. In that gap it carries a **notch**, 6 px deep, at the height of its
  row's middle, drawn as one shape with the label, so it points at its row. The
  words are left-aligned, against the panel.
- A label's middle is its row's middle.
- **Every whole row gets a label**, and only whole rows: a row cut by the
  list's edge gets none until it is scrolled in.
- It is all of the set or none of it. No room to the right of the panel inside
  the client: no labels, and the main window says so. There is no second place:
  the panel is docked at the left edge.
- Distances are at scale 1 and follow the display's scale. No label leaves the
  game's client.

**Giving way.** While the mouse pointer is on the list, all labels and the note
are gone; they come back when it leaves.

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

All of these hold: the switch is on, the game is in front, the list of a
Remnant is open, its rows were read twice alike, the pointer is not on the
list, and every label has room. They go on the first look at which one of them
stops holding: another list, a scrolled one, a closed panel. They appear,
change and go in place, with no fade and no motion. The list the hideout's
Runeshape Tome opens gets no labels.

**While labels are up, each look copies the list**, not only the small area
that tells whether one is open. In the pictures of it that area shows the same
art for every list, so a scroll changes nothing in it.

### Known limits

Both are kept as they are.

- **Windows' scale above 100 %.** The labels grow with it and the game's rows do
  not. Two rows 47 px apart, as read off a picture of the list at 1920 × 1080,
  have room for two-line labels at 100 % in the 12 px set only, and at 125 % not
  at all: no label is shown then, and the main window says so.
- **A Remnant's own rune bar.** The game draws it beside the panel, so a label
  can lie over a part of it. Clicks go through the label.

### Label states

One view fixture and one preview each.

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
| `tight` | rows 45 px apart: the 12 px set |
| `away` | nothing: the pointer is on the list |

## Main window

`index.html`, titled "Expedition Helper", in the taskbar, one instance.
480 × 680 by default, resizable, usable from 400 × 480. Exile draws the steel
frame flush with the window's edges, 48 px corners, over the masonry; nothing
is painted over the frame's art. Title, status line and foot stay; the middle
is the one part that scrolls. From the top:

1. **Expedition Helper** (`h1`), and under it the **status line**: what the app
   is doing now, or what keeps it from working.
2. **Label the combinations**: the switch, on by default. Help: "When a list
   opens at an Expedition Remnant. Off: the app does not look at the screen."
3. **League**: a native select. It offers the leagues of the answer, and always
   the saved one. A change re-prices the last list and the labels from the
   answer already held.
4. **The prices line**, under the league: the hour, its date and its age. Under
   it, the help "Asked for once, at the start, from GGG's exchange data
   (web.poecdn.com)."
5. **Last list** (`h2`): the last list read, in words. This is the way to read
   it without the labels.
6. The foot: **Theme**, a native select, Exile or Claude; the version; "Created
   by ST4H".

2 to 4 are one section, 5 the other; in Exile each is a panel, black at 45 %
with a fine steel edge. Every control saves itself. Text is `--size-row` for
the status, control labels and result, `--size-step` for help and rows,
`--size-caption` for column heads and the foot, each on its token's line
height. Titles are in the theme's caps face, 13 px or more. No updates section:
this version does not check for updates.

### Last list

- **The result**, one line at 500 weight, then in secondary what kept a row
  from being best.
- **The rows**, a native table with the heads Reward and Value, in the list's
  order, rows scrolled past included. Left, the quantity and the reward's name
  from the app's data, never the text read off the screen, after the same plate
  as on its label. Right, the value; under it `few trades` or the reason.
- An unread row keeps its place: `Row 4: can't read this one`, in the warning
  colour. Rows are counted from the first one seen.
- It stays when the panel closes and is replaced by the next list. It shows
  while the labels are away, have no room, or stand over a game on another
  screen.
- Seven rows fit at the default size without scrolling.

### Words

| What | Form |
|---|---|
| Status, off | `Off: the app is not looking at the screen.` |
| Status, game not in front | `Waiting for Path of Exile 2 to be in front.` |
| Status, game in front, no look has worked yet | `Looking at the game.` |
| Status, the last look that worked saw no list | `Ready: no list seen. Open one at an Expedition Remnant.` |
| Status, first read under way, 5 seconds at most | `Reading the list.` |
| Status, labels up or away | `5 labels beside the list; they step aside for the mouse.`; one: `1 label beside the list; it steps aside for the mouse.` |
| Status, no room | `No room for the labels: the values are below.` |
| Status, the app cannot look or read | § "When the app cannot look or read" |
| Prices, asked | `Asking GGG's exchange data for the hour to 15:00 UTC, 2026-12-28.` |
| Prices, in | `Prices from the hour to 15:00 UTC, 2026-12-28, 2 hours old.`; the age counts from the hour's end, in whole hours, then days |
| Prices, failed | `! No prices: <reason>. The app asks again the next time it starts.`, in the warning colour |
| Prices, the PC's clock reads a time before the first hour the app asks for; nothing is sent | `! No prices: this PC's clock is behind the first hour the app asks for. Set the clock, then start the app again.`, in the warning colour |
| Prices, none for the league | `! No prices for <league>: GGG's data for the hour to 15:00 UTC, 2026-12-28 holds no trades for it. The app asks again the next time it starts. If you play in another league, pick it above.` |
| Result, best | `Best: 10x Divine Orb, 10 Divine.` |
| Result, tie | `Equal best: <reward> and <reward>, 1.25 Divine each.` |
| Result, qualified | `Highest known: <reward>, 1.25 Divine.` (`Equal highest known: …`), then `2 rows have no price and 1 row did not read, so none is marked best.`; `More rows were not seen, so …`; `There may be more rows, so …` |
| Result, one row | `One row: <reward>, 45 Exalted.` |
| Result, none priced | `No row has a price.` |
| Nothing read yet | `None read yet. The next list you open is written here, with every value the labels show.` |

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
| The game is in front, and the app knows no place for the list in a window of its size | `! Can't look for the list: its place is not known for a game window of 1280x720. Try another size.` The size is the game's client area in pixels |
| 10 black copies in a row, about 5 seconds | `! Can't see the game: 10 black copies in a row. It has to run windowed or borderless.` |
| The small area says that a list is open, and two looks in a row find no rows in it | `! Can't read the list: something like it is open, but no rows were found in it.` |
| Rows found, and not one of them gave any text | `! Can't read the list: its 5 rows gave no text. Open it again for another try.`; one: `its one row gave no text` |
| Rows found, and 5 seconds without two reads alike | `! Can't read the list: 5 seconds of reads, no two alike. Open it again for another try.` |

- **`Ready` is earned by a look.** It needs English OCR and a copy of the small
  area that was taken without an error, was not black and showed no list. Until
  one such look since the game came to the front or the switch was turned on,
  the line is `Looking at the game.` A failed call takes `Ready` away at once,
  black copies at the tenth in a row: a black copy is not a look that worked,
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
  shown without an error. When the rows change and no two reads are alike for
  5 seconds, the count gives way to the line above. A long scroll can bring
  that up; the next two reads alike take it away.
- **A failure stays until what failed works again**: that call, a size with a
  place for the list, a copy that is not black, a list that reads. Closing the
  list does not clear it, nor does leaving the game: with one screen, the
  player sees the main window only while the game is not in front. Only the
  line for no rows goes at the first look that sees that panel closed, since it
  may not have been a list.
- **One line at a time**, the first that holds: off, no English OCR, a failed
  call, a size without a known place, black copies, a list that did not read,
  then the ordinary states. The size comes before black copies because the line
  for those asks for a windowed game, which may be what brought the new size.
  Switching off and on forgets every failure but the missing OCR.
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
without a known place has none: the page draws it as it does `black-copies`, in
other words.

## Accessibility

- Native controls (checkbox with `role="switch"`, select, table), each with a
  visible label, 28 px high or more, with the theme's focus ring.
- The status line and the last list's result are the window's two polite live
  regions. The rows are not announced; the table is there to be read.
- The labels take no focus and are not announced. Everything they say is in the
  last list, which follows Windows' text size setting, as the labels cannot.
- Text contrast at least 4.5:1, no text under 12 px, usable at text 200 %.
- No motion beyond the family's 120 ms control transitions, none under
  `prefers-reduced-motion`, and none on the labels.

## Not established

Each of these is open until the named step closes it. None may be filled in
from the pictures the panel was first seen in.

| Open | What rests on it | Closed by |
|---|---|---|
| The panel's right edge, the rows' heights and distances at each client size | whether two lines fit a row's distance (50 px at scale 1; 44 for the 12 px set) | Live procedure 1, `panel` |
| Whether the tooltip opens only for the row under the mouse, right of the panel, in our client | giving way by the pointer | the hovered shot of Live procedure 1; Live procedure 2, step S3 |
| What a gamepad does: a row chosen with no mouse on the list may open the tooltip under the labels | the same | not planned; a known limit until tried |
| Whether other parts of the game's screen stand right of the panel, at the lower rows or beside the title | the labels' column and the note's place | Live procedure 1's shots |
| Whether the scrollbar shows that all rows were seen | how often a bare `Best` can appear at all | Live procedure 1, `panel` |
| Whether the small area can come back black with nothing wrong (a loading screen, a dark map) | how often the line for black copies shows without cause; its words are true either way | not planned; a known limit until tried |
| Whether an open list reads twice alike well within 5 seconds | whether the line for unsettled rows shows only when something is wrong | Live procedure 2 |
| Whether one answer of the feed lists everything that traded in its hour | no words here: a reward or a league missing from the answer is said to be missing from the data (§ "Why a row has no price") | not planned; [`rewards-data.md`](rewards-data.md) § "Not established" |
| How the labels look over the game | every choice of form here | Live procedure 2 |

## Not in this version

Which runes a row needs or whether you own them, the price of one, a price
history, the Runeshape Tome, labels on vendors or items, a hotkey, a size
setting for the labels, and any motion.
