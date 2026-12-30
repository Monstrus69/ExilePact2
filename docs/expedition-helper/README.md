# Expedition Helper

A small app for Path of Exile 2 that says what each Runeshape combination is
worth while you choose one at an Expedition Remnant. When the game's list opens,
a label appears beside each row with the reward's value, and the most valuable
row is marked. A second label says which rune the row passes on to later monsters,
and the app's own verdict on it: take it, good, risky, or avoid it for one kind of build.

**Turn on *Get prices* to see values.** They come from Grinding Gear Games' public
Currency Exchange data, and the app asks for it only with that switch on. It is
off by default, and until then the labels say `No price`. The app reads the screen
and that data; it sends the game no key, click or movement and reads no game
memory.

**Download**: a version's exe is on the
[releases page](https://github.com/S-Borkowski/ExilePact2/releases?q=expedition-helper)
once it is published there. The page lists it as `Expedition Helper`, and it
downloads as `Expedition.Helper.exe`. There is no installer: run the file. A newer
version installs from the app ([Overview](#overview)). To build it yourself, see
[Working on the app](#working-on-the-app).

The app was tried in the game in four sessions: on 2026-12-29 an hour with the labels,
and a few minutes with *Get prices* and *Check now*; on 2026-12-30 seven minutes with the
rune labels and then 82 minutes of play, both in builds from before the last change to 1.0.1
([what they showed](expedition-helper-research.md) § "Live 2" to § "Live 5").
What they did not show is under [Known limitations](#known-limitations).

- UI design, with every word on a label or a line: [`ui-design.md`](ui-design.md);
  its reviews: [before the pages](design/review-direction.md),
  [of the built pages](design/review-pages.md),
  [of the two switches and the updates section](design/review-release.md) and
  [of the rune labels](design/review-runes.md), both before they were built
- What was measured of the game's list, and how:
  [`expedition-helper-research.md`](expedition-helper-research.md); the facts any
  mod can use: [`RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md)
  § "Runeshape combinations panel (on screen)"
- The rewards and their exchange ids, the runes of each combination, and the verdict on
  each rune, with the player guides it is based on: [`rewards-data.md`](rewards-data.md)
- Why the prices come from this feed:
  [ADR 0008](../adr/0008-expedition-helper-prices.md); why the app asks only when
  it is switched on:
  [ADR 0009](../adr/0009-expedition-helper-asks-only-when-switched-on.md); why the
  runes are named from a table:
  [ADR 0010](../adr/0010-expedition-helper-names-runes-from-a-table.md)
- How an update is checked and installed, the same in the four apps:
  [`app-updates.md`](../app-updates.md)

## Overview

- **Labels over the game.** One stands right of the game's panel beside each
  whole row, level with it. They let every click through and never take the
  focus. They appear once the list was read, and go when it closes, scrolls or
  changes, or when another window comes to the front.
- **Rune labels, in a second column** right of the values. Each says which rune its row
  passes on, the one in the gold frame, and the app's verdict on it
  ([What a rune label says](#what-a-rune-label-says)). They need no prices, so they show
  with *Get prices* off too, and they never move or change a value or `Best`.
- **They step aside for the mouse.** While the pointer is on the list or its
  scrollbar, no label shows, because the game opens the row's tooltip in the same
  place. Take the mouse off the list to see them again.
- **The main window** has three switches, the league, a line that says which hour
  the prices are from and how old that is, the last list in words, the section
  *Updates*, and the theme (*Exile*, the default, or *Claude*). Its status line
  says what the app is doing or what keeps it from working. Closing the window
  quits the app. Only one copy runs; starting a second brings the first to the
  front.
- **The three switches do not depend on each other.** *Label the combinations*, on
  by default, says whether the app looks at the screen; *Get prices*, off by
  default, whether it asks GGG for prices; *Automatically check for updates*, off
  by default, whether it asks GitHub for a newer version by itself.
- **Prices, only with your permission.** With *Get prices* on, the app asks once
  when you turn it on, and then once at each start. There is no refresh button and
  no timer: for newer prices, turn the switch off and on once a later hour is out
  ([How a value is made](#how-a-value-is-made)). With the switch off no price is
  used anywhere, not even one that the app still holds. The labels and the last
  list then say `No price`, the note beside the list says where to turn prices on,
  and the league you chose is the only one offered.
- **Updates, only when you ask.** *Check now* asks GitHub once whether a newer
  Expedition Helper is published. With *Automatically check for updates* on, the
  app also asks when you turn that on, at each start, and then once a day. A check
  downloads nothing. When it finds a newer version, the foot of the window says so
  and the section has the button *Install <version> and restart*. Only that button
  downloads the new exe; the app checks its signature against the key built into
  it, puts the new exe in place of the running one and restarts. When a step fails,
  the window says why, with *Try again*, and the running app is untouched.
- **Only the list of a Remnant** gets labels. The hideout's Runeshape Tome shows
  the same rows, and the app leaves it alone.

What a value label says:

| Label | Meaning |
|---|---|
| `45 Exalted`, `1.25 Divine` | The value of the whole row: the price of one times the quantity |
| `Best` | The most valuable row. Said only when every row has a price and the whole list was seen |
| `Equal best` | The same, for two or more rows whose labels show the same amount |
| `Highest known`, `Equal highest known` | The highest value the app has, while a row has no price, did not read, or may not have been seen |
| `few trades` | Fewer than 10 of the item were traded in the hour, so its price says little |
| `No price` / `depends on the item` | The reward names no one item: a kind of unique, or `Random Currency` |
| `No price` / `none in the hour's data` | GGG's data for that hour gives no price for it in your league |
| `No price` / `not in the app's data` | The app knows no exchange id for it: skill and support gems, quest items and a few others |
| `No price yet` | The prices are still being asked for |
| `No price`, with a note | The app has no prices to use: they are off, or its last request brought none. The note gives the reason |
| `Can't read this one` | The row or its quantity did not read. The app does not guess |

A list of one row gets its value and no tag. A note stands above or below the
labels when something is missing:
how many rows have no price or did not read, that the list has more rows, or
where the most valuable row is when it is scrolled out of view.

### What a rune label says

In the game's list a rune in a **gold frame** goes on to monsters you unearth later, and
one with **blue corners** is the Remnant's fixed one, the same in every row. That is the
owner's and the guides' word; what the app sees is the frame and the corners. How far a
rune goes, the game says itself, in its text for the lit rune in slot 2 of a Remnant's own bar:
the modifier in this slot is added to all monsters unearthed after this Remnant. In that
Remnant's list, slot 2 of every row had both marks. That the two are the same slot follows from
the number and the glyph. The text was read on one screenshot, it does not say which of the two
marks means it, and nobody watched the effect ([research](expedition-helper-research.md)
§ "Live 4"). Three of the guides below agree, and
aoeah.com says the next Remnant only. The app says "passes on" and no more.

| Rune label | Short, where two lines have no room | Meaning |
|---|---|---|
| `Power` / `take it` | `Power: take it` | One of the two best to pass on |
| `Death` / `good to pass on` | `Death: good` | Worth it, with care for most of them |
| `Protective` / `avoid if ranged` | `Protective: not if ranged` | Bad for one kind of build: ranged, physical, leeching (short `leech`), elemental (`ele`), one element (`one ele`), cursing or culling |
| `Toxic` / `risky` | `Toxic: risky` | A danger |
| `Tidal` | the same | No verdict: the app is not sure, or knows nothing of the rune. That does not mean harmless |
| `Passes on none` | the same | No rune of the row has the gold frame |
| `No other rune` | the same | Only the one that every row passes on |
| `Rune not read` | the same | The app is not sure, and names nothing |

A row that passes on two runes has a line for each, or `2 runes: see the app` where there
is no room. A row that passes on three or more, which was never seen, always says
`3 runes: see the app`, with their number; the last list names them. Once the whole list
was seen and every rune in it read, a rune that every row passes on is said once, in a box
above the column: `Every row passes on` / `Cyclonic`; and if no row passes on any, there
is no rune label at all. A list without any gold frame was never seen, though
([Known limitations](#known-limitations)). If the column has no room, it goes and the value
labels stay.

**The runes settle on their own.** The value labels come once two looks in a row read the
same rewards in the same places, whatever the runes. The rune labels come once two looks in
a row agree on the runes as well, which is most often the same look. Until then there is no
rune label and the last list has no runes. If no two looks agreed on them for 5 seconds,
every row says `Rune not read` until two do. Rune labels that are up stay while a mark is
not seen for a look. They lose a name as soon as a look contradicts it, and if a row names
another rune than its label does, all of them go until two looks agree again. A rune that
reads otherwise delays no value label and takes none away; the one case that is left is in
[Known limitations](#known-limitations).

The main window's last list has all of it in full, with one reason for each rune that has
a verdict.

**The verdicts are this project's own judgement**, based on player guides and not measured in
the game. That is why a reason says what a rune *may* do. The app names no guide. The five it
is based on, none of them by Grinding Gear Games, were read on 2026-12-30: raidrelay.com,
epoe.io, worstguidesever.com, aoeah.com, and conquestcapped.com, of which only a search
engine's excerpts could be read. Where they do not settle it, as for Bond, Life and Rebirth,
the app gives the name alone. The addresses, each verdict and what stays uncertain:
[`rewards-data.md`](rewards-data.md) § "The rune ratings". The verdicts do not know your
build, and **the app does not know what you already carry**: it sees one list at a time,
not which row you chose before nor when a new expedition starts. Two of the guides say that
a rune you already have adds nothing a second time, or not to count on it.

### A list that scrolls

It is remembered while it stays open, so rows scrolled past still count, with the
runes they pass on: scroll through it once and `Best` can stand alone. The app forgets
them and starts over when the list closes, another window comes to the front, the
game's window changes size, the switch moves, more than two seconds pass without a
look that saw the list, or a jump leaves fewer than two known rows in view. The game
can open a list where it was left, already scrolled down: the rows above then count as
not seen until you scroll up.

No rune starts the rows over, so none moves `Best`. When a row in view passes on
other runes than the app remembers of it, only the runes start over: the rune labels go
until two looks agree on them, and the names of the rows out of view until you scroll to
them again.

## Platforms and prerequisites

- **Windows 10 or 11, 64-bit**, with the Microsoft Edge WebView2 runtime.
  Windows 11 ships it, and most Windows 10 machines have it through Edge.
- **The game in English**, and **Windows' English OCR** (`Windows.Media.Ocr`).
  Without the OCR the app does not look at the screen, and the status line says so.
- **The game in a window or borderless.** Exclusive fullscreen is not supported.
- **A game window at least 720 high and about 16:9 or wider.** For any other size
  the status line names the size and nothing is copied. Which sizes were seen in
  the game is under [Known limitations](#known-limitations).

To build it you also need the Rust toolchain for the MSVC target (`cargo`; built
here with 1.98.1), the Visual Studio C++ build tools, and Node.js with npm. Every
crate and npm package is pinned to the quest tracker's version; build with
`--locked` and `npm ci`.

## Command reference

### `Expedition Helper.exe`

Takes no arguments.

| Environment variable | Effect |
|---|---|
| `EXPEDITION_HELPER_DIR` | The folder for `settings.json` and `diag.log`. Unset or empty: `%LOCALAPPDATA%\ExilePact2\expedition-helper\`. A folder inside a git checkout is refused: the app then runs on its defaults, saves nothing and writes no log. |

- `settings.json`: `schema` (1), `enabled` (*Label the combinations*; anything but
  `false` loads it on), `prices` (*Get prices*) and `check_updates` (*Automatically
  check for updates*), each on only when it is saved as `true`, so a file without
  them loads both off, `league` (as GGG's data writes it, 1 to 64 characters;
  anything else loads `Conquerors of Wraeclast`) and `theme` (`"exile"` or
  `"claude"`; anything else loads Exile). Written at each change, through a
  temporary file renamed over the old one.
- `diag.log`: one line per event, with the UTC time, moved to `diag.log.1` when it
  reaches 1 MiB:
  - `start: ...` (version, the three switches, theme) and `stop: after <n> s`.
  - `prices: switched on` or `prices: switched off`.
  - `prices: asking for the hour starting <unix time>`, then the answer's status,
    how many markets it holds, how many are in your league and how many leagues are
    offered, or why there is no price.
  - `prices: nothing was asked, <reason>` when prices were turned on and there was
    nothing to ask for: a request is out already, the answer held is the latest
    there is, GGG has asked to wait or sent something the app did not understand for
    that same hour, or the PC's clock is behind. `prices: not sent, they were
    switched off first` when the switch went off before the request had left.
  - `status: ...` whenever the status line changes, with its words.
  - `watch: the game is in front, <width>x<height>`, with a remark when the app
    knows no place for the list in that size.
  - `list: rows <a> to <b> of <n> read, ...`: whether that is all of the list, and for
    each row on the screen its reward, quantity, price of one, value and the words of
    its label, then the runes: `passes on Cyclonic (fixed) and Earth`, `passes on
    none`, or `runes not named: ` and why. A list that did not change is written once.
    Until two looks agree on the rewards, each read that says something new has a line.
    After that there is one when the runes settle, when a look takes away a name that
    a label shows, and for prices that came since the runes settled. No line is written a second time for the same rows in the same places.
    A line has what the app remembers, so before the runes settle it can name a rune
    that no label shows yet.
    For a row that did not read it says why: `no text`, `no quantity` (the nearest
    reward needs one: it has a price id, or the row is not exactly its name), `no name near
    enough` (the OCR misread the name, or the app's table lacks the reward), `two
    names too close`, `a tier that does not fit`, `a number that does not fit` or `an
    extra word`. Why a row's runes have no name, by the checks of [How a rune gets its
    name](#how-a-rune-gets-its-name): `no combination of this reward and quantity`,
    `another number of tiles than the combination has`, `unsure blue corners in the
    list`, `a row without exactly one fixed tile in the list`, `fixed tiles in
    different slots`, `fixed runes that disagree`, `a glyph that contradicts the
    name`, `an unsure gold frame`, `no gold frame where another row has one`, `no
    tiles` or `the row did not read`.
  - `watch: the runes of the open list did not read alike twice in 5 seconds; its rows
    say Rune not read`, once each time they are waited for in vain
    ([What a rune label says](#what-a-rune-label-says)).
  - `watch: a row of the list is <n> px high and clear of the view's edges; ...`: a
    row of a height the app does not know ([Known limitations](#known-limitations)),
    once per height for each open list that held still.
  - `watch: minute: ...`: what the looks of a minute cost
    ([What a look costs](#what-a-look-costs)). Of minutes in a row without a copy
    only the first is written.
  - `labels: ...` about the label window, and `error: ...` with the call that
    failed.
  - `updates: ...`, the lines of the shared update code, as in the sister apps:
    `automatic checks turned on` or `off`; `check started (manual)` or
    `(automatic)`, then what it found or `check failed: <reason>`; for an install,
    `install of <version> started`, `signature of <version> checked`, `replaced the
    running exe with <version>, restarting` and, after the `stop` line, `started the
    new version`, or `install failed: <reason>`, `install cancelled`, `install
    refused: <reason>` or `restart failed: ...`. At every start one `cleanup: ...`
    line says what was left of an install. One line is this app's own: `not sent,
    automatic checks were turned off first`, when the switch went off before the
    request of an automatic check had left.

  No line holds text read off the screen, the name of a league, a web address, or
  anything about your account or character. Of GitHub's answers a line can hold the
  version they name, the status of one the app cannot use (`GitHub answered 500`)
  and, when an install fails over the exe's size, the size listed and how much arrived
  ([`docs/app-updates.md`](../app-updates.md)).

**When an automatic check goes out.** With *Automatically check for updates* on,
and no check or install running:

- when you turn it on and at each start, if no check has started yet in this run of
  the app. So turning it on after *Check now* sends nothing at once;
- 24 hours after the last check started, by either way;
- an hour after an automatic check failed, and again each hour while they fail.
  Pressing *Check now* ends that, whether the press works or fails: the next
  automatic check is then due 24 hours after it.

An automatic check looks at the switch once more right before its request leaves.
If you have turned it off by then, nothing is sent and the check counts as not
started, so turning the switch on again checks at once.

The app saves no time of a check. The newest version is the highest one published
under a tag `expedition-helper-v<major>.<minor>.<patch>`, drafts and prereleases
left out. Every line and reason the section can show is in
[`ui-design.md`](ui-design.md) § "Updates".

### npm scripts

Run from `apps/expedition-helper/`, or with `npm --prefix apps/expedition-helper`.

| Script | What it does |
|---|---|
| `npm run dev` | The pages alone in a browser, over the view fixtures: `http://127.0.0.1:1423/?state=<state>` for the main window, `/labels.html?state=<state>` for the labels, `&theme=claude` for the other theme, and for the labels `&scene=bright` or `dark`. For the section *Updates*, over a first start: `/?state=updates-<state>`. The states are listed in [`ui-design.md`](ui-design.md) § "Label states" and § "Window states". |
| `npm run build` | Type-checks the pages and writes `dist/`, which the executable embeds. Needed before any `cargo` build of the `expedition-helper` package. |
| `npm test` | The pages' tests, in jsdom. |
| `npm run start` | The app under `tauri dev`. |
| `npm run corner-safety` | Draws every state of both windows in the installed Edge, headless, in both themes and at several scales, and fails when words are cut, a box is out of place, text is under 12 px or content lies over the Exile frame. `-- --only <text>` runs the cases whose name contains the text (`labels`, `window`, `prices-off`, `window-updates`). |
| `npm run release` | `tauri build --no-bundle`: `target/release/Expedition Helper.exe`. |

Three developer tools: `py -3 -m tools.expedition_helper.rewards` writes the reward
table ([`rewards-data.md`](rewards-data.md) § "Refreshing it"), `py -3 -m
tools.expedition_helper.runes` writes the combinations and checks them and the ratings
([the same page](rewards-data.md#the-combinations) § "The combinations"), and `py -3 -m
tools.expedition_helper.release` cuts a release
([Working on the app](#working-on-the-app), "Cutting a release").

## How a value is made

1. **The list is found by its place and colours.** Seven small patches of the
   panel's art tell whether it is open; the rows are then found by their paper
   ([research](expedition-helper-research.md) § "Telling the open list from
   everything else").
2. **A row's text becomes a quantity and a reward.** Windows' OCR reads it, and
   the name is matched against the 285 rewards of the app's data. A match has to be
   near and clearly nearer than any other name; `Lesser`, `Greater`, `Perfect` and
   every number have to be the same. A row that is not sure is `Can't read this
   one`: another reward's price beside a row would be worse than none. An item without
   its quantity is not read either, since it may be one or three. Only a reward without a
   price id reads from its name alone, if that is exact: it has no value to get wrong.
3. **The reward's exchange id gives its price** in Exalted Orbs, by the same rule
   as Crafting Helper's costs: what was traded for it against Exalted, Chaos and
   Divine Orbs in one hour, pooled
   ([`crafting-cost-spec.md`](../models/crafting-cost-spec.md) § "From the answer
   to a price"). The rule is the shared crate `ep-prices`, so both apps give one
   item one price.
4. **Price times quantity is the value**, written in Divine Orbs from one Divine
   Orb up.

The price is one past hour's average, not an offer. The hour is the one before the
last that ended, so it ended one to two hours before the app asked. An app left open
keeps its prices, and the prices line says how old they are. For newer ones, turn
*Get prices* off and on, or start the app again. Within the same hour, off and on
sends nothing and shows the prices held again, since GGG's answer would be the same.

**The league** is `Conquerors of Wraeclast` until you pick another. The others'
names come with GGG's answer, so with *Get prices* off only yours is offered. One
answer covers every league, so a change asks for nothing. Private leagues and the
two named `Early Access` are not offered. The app never changes the league by
itself: when the hour holds no trades for it, the prices line says so.

## How a rune gets its name

1. **The marks are found by colour.** On the tiles of each whole row the app looks for the
   gold band just outside of a tile and for the blue edge inside it, on both sides. A mark
   that is neither clearly there nor clearly missing is unsure, and counts as neither.
2. **The name comes from a table**, `combinations.json`: the runes of all 324 combinations,
   in order, as poe2db lists them. Reward and quantity name one combination (without a
   quantity, the reward has to have just one), and the place
   of the marked tile picks its rune. No tile is recognised by its glyph, and the app holds
   no picture of one.
3. **The picture has to agree with the table**, since a patch can change a combination.
   The row has as many tiles as its combination has runes. Every row has one fixed tile, in
   one place, with one rune there by the table. No tile of the list looks like the named
   one under another name, or unlike it under the same name. And the row has a gold frame
   wherever another row has one. If one of these fails, the row says `Rune not read`; if it
   is the second, the whole list does.
4. **A refused name goes, and stays away.** When a later look at the open list contradicts
   the table, a name given before goes too, also when the list was only scrolled past that
   place. From then on the row says `Rune not read`, wherever you scroll. If it is the list's
   fixed runes that disagree, that holds for every row, seen or still to come. A row or a mark
   that a look did not see takes no name away. Only two things bring names back. One is a
   look whose runes were seen twice alike, that shows every row the app remembers of the
   list, reads every row that ever read, names runes and contradicts nothing; a row that was
   refused by itself gets its name back only if that look names it. The other is the list
   being forgotten ([A list that scrolls](#a-list-that-scrolls)).
5. **The verdict** is `rune-ratings.json`'s, a file written by hand: the project's own
   judgement, based on player guides.

Both tables are built into the app and dated; it asks no server for them. What was measured,
and how often a wrong name is caught:
[research](expedition-helper-research.md) § "How a rune gets its name".

## What a look costs

The app does not compare the whole screen. While the game is not in front, or the
switch is off, it copies nothing. Otherwise it looks twice a second:

- **No list open**: one copy of one small area of the panel's place, 0.8 % of the
  game's window at 2560 × 1440, and no OCR.
- **A list open**: one copy of the list's area, 15 % of the window at that size.
  The OCR runs, as a rule, only when the rows changed, so a list that stays as it is gets
  read once. Now and then it runs once more for the same rows: when a gold frame comes or
  goes whole, or when a look at the marks alone gives nothing. A picture
  that differs in the marks on its runes alone is looked at again without the OCR: by the
  parts below that is one more comparison and one look at the tiles, 6 to 10 ms (computed)
  for each such look. A list that shows other rows is compared that second time too, before
  it is read. While labels are up the app also asks Windows for the mouse pointer's place
  ten times a second.

**Measured on the running app** (2026-12-29, before there were rune labels, on the owner's
PC, the game 2560 × 1440;
[research](expedition-helper-research.md) § "Live 2", and § "Live 3" for the row that
names it):

| What the app was doing | CPU time in a minute | Read from |
|---|---|---|
| Looking twice a second, no list open, the game in front | 0.047 s, 0.08 % of one core | the app's process, from outside, one minute |
| *Label the combinations* off | 0 s | the same, the next minute |
| Looking, no list open | 0 to 0.094 s, 0.047 s on average | its watch thread, 30 minutes of the log |
| A list open and left alone | 0.66 to 0.67 s, 1.1 % of one core, no OCR | the same, 3 minutes |
| The same in Live 3, with another list; why it took more is not established | 0.91 to 1.0 s, 1.5 to 1.7 % of one core, no OCR | the same, 3 minutes |
| A list of 19 rows open and scrolled through | 1.1 s, with 10 OCR calls | the same, one minute |
| Another window in front | 0 to 0.016 s, no copies | the same, 3 minutes |

**Not in these figures**: the WebView2 processes that draw the two windows, and,
where only the watch thread was read, what the OCR and the pages use on the app's
other threads. The whole process was not timed with a list open. **Nor are the runes**,
which the app has looked at since. With no list open they cost nothing. By the parts below
they add about 0.05 s a minute to a list left alone, 0.4 ms at each of its 118 looks, 2 to
6 ms to each read, and about 2.5 ms more to one that follows the second comparison
(computed). The running app was not timed again in the same way. Three single minutes of its
log, with the runes, are in the [research](expedition-helper-research.md) § "Live 5": 1.2 s with
a list open and 4 OCR calls, 1.0 s with lists opened and scrolled, and 0.23 s with no list open,
which is more than the table has; why is not established.

You can read the same of your own PC: `watch: minute:` in the log gives the looks,
the copies and their pixels, the reads and the watch thread's CPU time. A look at the
marks alone counts as a read without an OCR call. Windows counts that time in steps of
15.6 ms, so for such short work it is a rough figure: against known busy times it came out between a third too low and three quarters too
high (measured 2026-12-29).

**The parts**, measured on the same PC outside the running app. The three of the reader
were measured again on 2026-12-30, with the runes and without:

| What | Cost | How |
|---|---|---|
| Copying 380 × 40 px | 0.44 ms of CPU time, 10 ms elapsed | 2026-12-28, a Python script making 600 of the same kind of copy, screen 2560 × 1440; the game was running, whether in front was not noted |
| Copying 700 × 900 px | 2.8 ms of CPU time, 10 ms elapsed | the same |
| Telling from a small copy whether the list is open | 11 µs, as before the runes | optimised test build ([research](expedition-helper-research.md) § "The margins of the reader's limits") |
| Finding the rows in a copy of the list, their runes' tiles and marks, and which tiles look alike | 3.7 to 7.5 ms, more with more tiles; 1.5 without the runes | the same |
| Comparing two copies of the list, the marks too | 2.7 to 2.9 ms; 2.4 to 2.5 without the runes | the same |
| OCR of a list of 7 rows | about 190 ms elapsed | 41 pictures through the quest tracker's `ocr.ps1` |

The reader's figures with the runes are from four lists. The reader of today was timed later that
day on six others: 4.0 to 8.2 ms to find the rows and 2.8 to 3.3 to compare two copies. The reader
right before its last change took as long on those six, so that change shows no cost (the same
section of the research).

## Privacy

- **The app itself sends nothing until you allow it.** *Get prices* and
  *Automatically check for updates* are both off by default. With both off, and no
  button in the section *Updates* pressed, the app sends no request at all. This is
  about the app's own requests: WebView2, Microsoft's runtime that draws the
  windows, connects on its own, as measured for the quest tracker
  ([its guide](../quest-tracker/README.md) § "Known limitations"), and no switch
  here governs that.
- **With *Get prices* on: one request to GGG when you turn it on, and one at each
  start.** It asks GGG's public exchange data for one hour: `GET
  https://web.poecdn.com/api/currency-exchange/poe2/<hour>`, where `<hour>` is the
  unix time the hour started at. Turning the switch on sends nothing while a request
  is out, or when GGG has already answered for that hour; a request that got no
  answer is sent again. Nothing else sends one: no timer, no failure, no other
  league, no list. If you turn the switch off while a request is out, its answer is
  kept in memory and not used.
- **What that request carries**: `Accept: application/json`, `User-Agent:
  ExilePact2-expedition-helper` and the `Accept-Encoding` (gzip) that Windows adds.
  It follows no redirect, and ends after 20 s or 16 MiB. The answer stays in memory,
  as prices, until the app asks for a newer hour or closes.
- **An update check: one request to GitHub**, when you press *Check now*, and with
  *Automatically check for updates* on also at the times given above
  ([Command reference](#command-reference)): `GET
  https://api.github.com/repos/S-Borkowski/ExilePact2/releases?per_page=30`, with
  `Accept: application/vnd.github+json`, `X-GitHub-Api-Version: 2022-11-28` and the
  same `User-Agent`. The answer is read up to 2 MiB within 20 s, used only to find
  the newest release, and never saved; what the log can hold of it is named above.
- **An install: two downloads, and only after you press its button**, the signature
  and then the exe: `GET
  https://github.com/S-Borkowski/ExilePact2/releases/download/expedition-helper-v<version>/Expedition.Helper.exe.minisig`
  and the same path ending `Expedition.Helper.exe`, with `Accept:
  application/octet-stream` and the same `User-Agent`. GitHub answers each with a
  redirect; the app follows that one alone, only over HTTPS to
  `release-assets.githubusercontent.com` or `objects.githubusercontent.com`, and
  never logs the address. The exe's download stops at the size the release lists,
  which may be 64 MiB at most, and the signature's at 4 KiB, whatever size the
  release lists for it. Each also stops after 30 s without a byte, or after 15
  minutes in all.
- **Every request** goes over HTTPS on port 443 through Windows' own WinHTTP and
  proxy settings, with no app version, no machine detail, no cookie and no
  credential in its headers. The server sees your IP address, the address asked for
  and those headers. `ep-net`, which the apps share, holds the only network code,
  and the app's own code reaches it in one file
  (`tests.test_expedition_helper_guard`).
- **The screen.** Only the two areas above are copied, and only while the window in
  front is titled exactly `Path of Exile 2`. That is asked again after each copy, and
  a copy that another window may have got into is dropped without a look. Copies and
  the text read from them stay in memory: never saved, logged or sent. The OCR is
  Windows' own and runs on your PC.
- **What it asks Windows**: which window is in front, whether it is the app's own and
  whether its title is the game's (another title is compared, dropped and written
  nowhere), the game
  window's place and size, the displays' scale, the mouse pointer's place, and its
  own thread's CPU time.
- **Nothing is sent to the game**: no key, click, mouse movement or window message,
  and no change of focus. The app opens no other process, reads no game memory or
  file and installs no hook. The one program it ever starts is its own new version,
  after an install you asked for.
- **What it writes**: `settings.json`, `diag.log` and `diag.log.1` in its folder
  ([Command reference](#command-reference)). The log names the rewards of the lists
  it read, with their values and the runes they pass on. An install also writes beside the exe:
  `<exe>.download` while it downloads, deleted when the install fails or is
  cancelled, and `<exe>.old`, the replaced exe, which the next start removes. Both
  take the running exe's own name, and an update keeps that name. WebView2 keeps its
  own profile in `%LOCALAPPDATA%\net.exilepact2.expedition-helper\`.

## Working on the app

| Path | What it holds |
|---|---|
| `apps/expedition-helper/crates/eh-core/` | The rules, with no screen, clock or network: a row's text to a quantity and a reward (`row.rs`), its value and which row is best (`worth.rs`), the runes it passes on, with the checks and the verdicts (`runes.rs`), what is remembered of a list that scrolls (`memory.rs`), the reward table (`rewards.rs`). |
| `apps/expedition-helper/crates/eh-watch/` | The reader: where the panel is in a window of a given size (`layout.rs`), whether it is open (`check.rs`), its rows and their text (`rows.rs`, `reader.rs`), the runes' tiles, their marks and which look alike (`marks.rs`, `tiles.rs`). It names no rune. The OCR is given to it. |
| `apps/expedition-helper/crates/eh-app/` | The app without Tauri: settings, league, when prices are asked for and their tables (`app.rs`, `prices.rs`), when an update is checked for and what installs one (`app/updates.rs`, over the shared `ep-update`), the watch loop (`watch.rs`), where the labels go (`place.rs`), the log, and every word both windows show but the update lines (`view.rs`). |
| `apps/expedition-helper/src-tauri/` | The Tauri glue: the two windows, the screen copies and OCR (through the quest tracker's `qt-capture`), the display scales, the three requests through `ep-net` (`net.rs`), and the restart into an installed update (`restart.rs`). |
| `apps/expedition-helper/src/` | The Svelte pages, the main window with its section *Updates* (`UpdatesSection.svelte`) and the labels, and `ipc.ts`, the types of what the app sends them. |
| `apps/expedition-helper/theme/` | The family's theme: byte copies of the quest tracker's tokens, Exile palette, fonts, frame and masonry. |
| `apps/expedition-helper/data/rewards.json` | The reward table ([`rewards-data.md`](rewards-data.md)). |
| `apps/expedition-helper/data/combinations.json` | The runes of all 324 combinations, from poe2db, with the source, the date and its licence ([`rewards-data.md`](rewards-data.md) § "The combinations"). |
| `apps/expedition-helper/data/rune-ratings.json` | The verdict on each of the 34 runes, with its reason, the player guides it is based on and the dates; written by hand ([`rewards-data.md`](rewards-data.md) § "The rune ratings"). |
| `apps/expedition-helper/fixtures/views/` | One whole view per state of both windows, shared by the pages' tests and `eh-app`'s. |
| `apps/expedition-helper/fixtures/app-settings/` | What the section *Updates* shows, one file per state; its `README.md` says how to write them again. |
| `apps/quest-tracker/crates/qt-screen/`, `qt-capture/` | The quest tracker's screen crates, taken by path and unchanged: the image and the name match, the copies and Windows' OCR. |
| `apps/shared/` | `ep-prices`, the price rule, `ep-net`, the network code, and `ep-update`, the check, the install and the signature check ([`app-updates.md`](../app-updates.md) § "The shared crates"). |
| `tools/expedition_helper/` | Developer-only: the reward table's tool (`rewards.py`), the combinations' and ratings' (`runes.py`) and the release cutter (`release.py`). |
| `.github/workflows/expedition-helper-release.yml` | The release build: from a pushed tag to a draft release. |

Build and run:

```sh
npm --prefix apps/expedition-helper ci            # only when apps/expedition-helper/node_modules is missing
npm --prefix apps/expedition-helper run release
# -> apps/expedition-helper/target/release/Expedition Helper.exe
```

Tests. None of these opens a window or reaches the internet:

```sh
npm --prefix apps/expedition-helper run build                                        # needed before the workspace build
cargo test --manifest-path apps/expedition-helper/Cargo.toml --workspace --locked     # every crate
cargo test --manifest-path apps/expedition-helper/Cargo.toml -p eh-core --locked      # the rules alone; no build of the pages needed
cargo test --manifest-path apps/expedition-helper/Cargo.toml -p eh-app --locked --test prices --test updates  # what is sent, and when: every request is counted in a fake
npm --prefix apps/expedition-helper test                                              # the pages, in jsdom
npm --prefix apps/expedition-helper run corner-safety                                 # both windows, in headless Edge
py -3 -m unittest tests.test_expedition_helper_guard                                  # what the app may do, read off its sources
py -3 -m unittest tests.test_expedition_helper_rewards                                # the reward table's tool
py -3 -m tools.expedition_helper.rewards check                                        # the shipped reward table
py -3 -m unittest tests.test_expedition_helper_runes                                  # the combinations' tool, and the verdicts agreed
py -3 -m tools.expedition_helper.runes check                                          # the shipped combinations and ratings
py -3 -m unittest tests.test_expedition_helper_release                                # the release cutter and the workflow
cargo test --manifest-path apps/shared/Cargo.toml --locked --workspace                # ep-prices, ep-net and ep-update, 127.0.0.1 only
py -3 -m unittest tests.test_app_updates_guard                                        # the shared crates against the four apps' releases
```

Two more have to be asked for:

- **The reader over real screenshots.** They are not in the repository; with the
  owner's folder named in `EH_SHOTS`, `eh-watch`'s ignored tests read every one of
  them. The command and what it proves:
  [research](expedition-helper-research.md) § "How it was read, and how to repeat
  it".
- **The label window and the screen's calls on the real screen**: `cargo test
  --manifest-path apps/expedition-helper/Cargo.toml --locked -p expedition-helper
  --test real_screen -- --ignored --nocapture`. It opens the label window, empty
  and transparent, for a moment. With the game in front it also tries a copy of its
  window.

`tests.test_expedition_helper_guard` reads the sources only: no input, memory or
hook call anywhere; one file that asks which window is in front; one file that
reaches the network, with the three requests and no other, which the glue never
sends by itself and `eh-app` starts from one place each; one process started, the
app's own exe after an install; a label window that passes every click on, takes no
focus and is told nothing of the updates; one version everywhere; every package at
the quest tracker's version; and no picture outside the theme and the icons, so no
screenshot is committed.

**Changing the icon**: `src-tauri/icons/source.png` (the owner's own image) is the
one source. Regenerate the icon files with
`npm --prefix apps/expedition-helper exec tauri icon apps/expedition-helper/src-tauri/icons/source.png -- --output apps/expedition-helper/src-tauri/icons`,
delete what it writes beyond the files `src-tauri/tauri.conf.json`'s `bundle.icon`
names (plus `64x64.png` and `icon.png`), then run
`cargo clean --manifest-path apps/expedition-helper/Cargo.toml --release -p expedition-helper`
before a release build: an incremental build can keep the old `icon.ico` in the exe
(seen for the waystone roller).

**Cutting a release.** A release is the annotated tag
`expedition-helper-v<version>` on the tip of `main`. The version is the one in
`apps/expedition-helper/`'s `package.json`, `package-lock.json`,
`src-tauri/tauri.conf.json`, the workspace's `Cargo.toml` and `Cargo.lock` (the
members `eh-core`, `eh-watch`, `eh-app` and `expedition-helper`). These must agree,
and "Release notes" below needs a `### <version>` section for it. Merging, the
secrets, the tag and publishing are the owner's:

1. Bump the version in those files (build once so `Cargo.lock` follows), unless they
   carry the new one already, and write the version's release notes. Land both on
   `main` through a pull request.
2. Confirm that the repository has the two signing secrets,
   `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
   ([`app-updates.md`](../app-updates.md) § "The release key").
3. On an up-to-date `main`:

   ```sh
   py -3 -m tools.expedition_helper.release check            # every version agrees; the notes exist
   py -3 -m tools.expedition_helper.release notes 1.0.1      # the release body, as it will read
   py -3 -m tools.expedition_helper.release cut --push       # tag HEAD and push the tag
   ```

   `cut` refuses uncommitted changes to tracked files, a HEAD that is not the tip of
   `origin/main`, and a tag that already exists here or on the remote. Without
   `--push` it only creates the tag and prints the push command.
4. The pushed tag starts `.github/workflows/expedition-helper-release.yml`. It checks
   the tag against the files, builds with Rust 1.98.1 and Node 24.19.0 on a Windows
   runner, signs the exe with the release key, and creates a **draft** release. The
   draft holds the built `Expedition Helper.exe` as `Expedition.Helper.exe` (GitHub
   stores a space in a file name as a dot; the page lists it as `Expedition Helper`),
   `Expedition.Helper.exe.minisig` (the signature the app checks before it installs
   an update), `SHA256SUMS.txt` and the body from step 3. Without the
   `TAURI_SIGNING_PRIVATE_KEY` secret the sign step fails the run and no release is
   made.
5. Open the draft on GitHub, read it, publish it, and tick "Set as the latest
   release". The workflow never publishes.

To rebuild a tag, for a failed run or a lost asset, run the workflow by hand
(Actions › Expedition Helper Release › Run workflow) with the tag. If the release
already exists, only its assets are replaced.

## Known limitations

- **Tried in four sessions only**, of an hour, of six and a half minutes, of seven and of 82,
  on one PC. Not tried: turning *Label the combinations* off with a list open. The values were
  compared with the prices the app had loaded, not with what the items sold for.
- **The rune labels were tried in two sessions**, both at 2560 × 1440
  ([research](expedition-helper-research.md) § "Live 4" and § "Live 5"). In the first, a row of
  `Uncut Skill Gem` said `Rune not read`, because the game writes it without a quantity. 1.0.1
  reads such rows: in the second, `Verisium Pile` was seen with its rune. There `Skill Level 20:
  Verisium Manifestations` did not read when its list was opened, all three times. That build was
  from before the fix for such long rewards, and the fix has not been seen over the game. Which of
  the verdicts' words were seen is in § "Live 5", under `verdict-words`. On no screenshot of the game:
  the short words, `Passes on none`, `No other rune`, the box `Every row passes on`, and any
  other window size. Asked for it, the owner saw no price and no rune name blink; nothing but his
  eye measured that. What the app reads of the marks was measured on 14 screenshots of open
  lists, at three window sizes.
- **A gold frame that the app does not see counts as none.** It is not unsure then, so the row
  says `Passes on none`, and once the whole list is known and no row has one, the rune labels and
  the runes in the last list are gone without a word. Only the log's `passes on none` shows it. A
  list without any gold frame was never seen in the game. So if yours has gold frames, you have
  scrolled through all of it, and neither the labels nor the last list say anything of runes, look
  at the log ([Maintenance triggers](#maintenance-triggers)).
- **One look can go wrong.** Once in the 82 minutes two rows of a list that had read did not read
  in one look, with `no text` in the log, and read again two seconds later. It was seen in the log
  only, and the cause is not established.
- **A changed combination can get a wrong name.** The names are poe2db's list of 2026-12-28.
  When a patch changes a combination, the checks of
  [How a rune gets its name](#how-a-rune-gets-its-name) refuse it, unless it has as many runes
  as before, the same fixed one, and a new rune that no row seen in one look with it speaks
  against. The checks compare the rows of one look: two rows that were never in view together
  contradict nothing.
  Tried on the 14 pictures, with each wrong name in turn: 85 % were refused in all, from
  every one in one list down to 30 % in a list of three rows
  ([research](expedition-helper-research.md) § "How a rune gets its name"). The way out is a
  fresh table ([Maintenance triggers](#maintenance-triggers)).
- **A refused name can come back** once the app has forgotten the list, for example when you
  open it again. It then stays until a look shows the contradiction again.
- **The last list can show a name that was refused at the very end.** It has the list as it
  last held still. A contradiction seen while it was scrolled, right before it closed, is in
  the log alone.
- **A panel seen half drawn.** Whether a look can meet the list before all of it is drawn was
  not measured. If one does, tiles or marks can be missing in it, and the app refuses names for
  that. The next looks put it right, unless you scroll before the rune labels came: then
  `Rune not read` can stay until you open the list again.
- **The rune names are poe2db's.** The game was seen to use one of the 34, "Fire Rune" for the
  glyph the app calls `Fire`. Whether it uses the others is not established.
- **The rune verdicts are a judgement, and they age.** They were not measured in the game. Two of
  the guides they are based on are older than the game's version 1.0, and some verdicts rest on
  one guide alone. The app shows neither that nor a date. It does not know your build
  or what you already carry, and has no setting for either.
- **A mark that reads unsteadily keeps the rune labels away**, all of them and not only its
  own. If it never reads alike in two looks in a row there are none for 5 seconds, and then
  every row says `Rune not read`. The values, `Best` and the status line are untouched
  ([What a rune label says](#what-a-rune-label-says)). One case is left: a picture that
  changes in more pixels than the light under the mouse does, such as a gold frame that is
  drawn or gone in full, takes the value labels away for the length of one read, because the
  app cannot know before it reads that only a rune changed. In the 14 screenshots no mark was
  unsure; neither case was seen in the game.
- **Where `Rune not read` is to be expected.** On a row that says `Can't read this one`; while a
  list has one it does not get the box `Every row passes on`. On screenshots scaled down to
  a height of 720 some marks
  were too faded to be sure of; at 900 none was. Another UI brightness and HDR were not tried:
  a mark that is unsure there says `Rune not read`, but a gold frame too faint to count says
  `Passes on none`.
- **At 1920 × 1080 the rune labels are short**, because two lines have no room beside values
  in the larger type. `ele` and `leech` are cut short there: the last list has the full words.
- **The rune labels can lie over a part of the game's words `GAME PAUSED`**, beside the first
  row: at 1920 × 1080 whatever the width of the value labels, and at 2560 × 1440 while they
  are the wide ones. That is computed from where the words stand in the screenshots; at
  2560 × 1440 it was seen so. Clicks go through.
- ***Get prices* was tried in three sessions and *Check now* in one**, each time in one league
  and within one hour of prices. One automatic update check ran, when its switch was turned
  on, and found nothing newer. Not tried in the game: a price request in a later hour or at a
  start, one that fails, and an automatic update check at a start. Tests hold them, with GGG
  and GitHub played by the tests.
- **If the label window is closed from outside, the labels are gone**, and the status
  line says `! Can't show the labels: get_webview_window failed.` It happened once, by
  a mistake in a test; the app did not bring the window back in the 31 seconds before
  it was closed too, and a new start showed labels again. Whether a player can close
  that window is not established.
- **Windows' display scale above 100 %.** The labels grow with it and the game's
  rows do not. When two neighbouring rows both need two lines (a tag, or a reason
  under `No price`) and have no room for them, no label shows at all; the status
  line then says `No room for the labels` and the last list has the values. At
  1920 × 1080 that happens from 125 % on (tested on the rows' measured places), at
  2560 × 1440 from 150 % on (computed). At 1920 × 1080 and 100 % such a list gets
  the smaller labels.
- **A Remnant's own rune bar.** The game can draw it right of the panel, where the
  labels stand, so a label can cover a part of it, and with the rune labels more of
  it. Clicks go through the label.
- **A gamepad.** The labels step aside for the mouse pointer alone. Whether a row
  chosen with a gamepad opens its tooltip under the labels was not tried.
- **Window sizes and shapes.** The panel was measured at 2560 × 1440, 1920 × 1080
  and 3440 × 1417, and the labels were seen beside their rows at 2560 × 1440,
  1920 × 1080 and 3440 × 1440. Other sizes from 720 high on follow by scaling, and
  were tried only on screenshots scaled to them. A window narrower than 16:9, such
  as 1920 × 1200, gets no labels, and the status line names its size.
- **Very wide windows.** At 3440 × 1417 the game leaves a black bar at each side,
  and the panel starts after it; at 3440 × 1440 there is none. The app expects bars
  beyond 2.4 times the height, which fits both, and no wider window was seen. Where
  the rule is wrong the list reads as closed: no labels, and none in a wrong place.
- **Another UI brightness, or HDR.** The app knows the panel by its colours, measured
  with the game's UI brightness at +0.0. With other settings it may not see the list;
  the status line then stays at `Ready: no list seen.`
- **A market missing from GGG's data reads as no price.** Two hours held exactly
  5,000 markets, which may be a limit that cuts the data off; that is not
  established. An item missing from the answer can be on sale all the same. An item
  with one of its markets missing would get its price from the others, and nothing
  would show it.
- **Rewards without a price.** Uniques, `Random Currency`, skill and support gems,
  quest items, uncut gems that name no level, `Verisium Pile` and `Krillson's Bay Key`
  have none, so a list with one of them never has a plain `Best`. They may be the best
  choice all the same.
- **Rows the game writes without a quantity.** An item or quest reward without a price id
  reads from its name alone, says `No price` / `not in the app's data`, and gets its
  rune's name. There are nine: the three uncut gems that name no level, `Verisium Pile`,
  `Krillson's Bay Key` and the four Boons. Only `Uncut Skill Gem` and `Verisium Pile` were
  seen without a quantity on a screenshot; the two other gems are in the app's log alone, and
  the key and the Boons were not met. A reward with a price id still needs its quantity,
  or it is `Can't read this one`. One error is left: if the OCR loses both the `1x` and
  the `(Level 19)` of an uncut gem, the row reads as the gem without a level. It then says
  `No price` where there is one, never a wrong price, and names a rune only if the tiles
  fit that gem's combination.
- **Three rows that did not read.** In the first session three rows of two lists did not
  read, at any opening the log has. What they said was not noted, and whether the OCR misread
  them or the app's reward table or row rules turned them away is not established.
  Since then the log gives a reason for each row that did not read. Version 1.0.0 cut
  the first letter off a long reward beside five runes, such as `Skill Level 20: Verisium
  Manifestations`. That may be what kept these three from reading, but nothing shows it. The
  fix was tried on screenshots only ([research](expedition-helper-research.md) § "OCR").
- **Rows not seen yet**: a quantity of two digits, a quest reward, a list with one
  row, and a row of fewer than five runes whose name has no room beside them. After five
  runes the game was seen to write such a name in smaller letters, on the runes' line; with
  the gold frame on the last of the five it was not seen. The app expects all of these as the
  game's own row templates word them; a row that differs is `Can't read this one`.
- **A row of another height.** Every row seen had one of two heights. From reading
  the code, not from the game: a row of a clearly different height counts as cut off, so it
  gets no label. Unless it is the topmost row in view, the rows below it get none
  either. The app also takes it that rows are still unseen, so `More rows: scroll
  the list` stays while that row is in view, and scrolling does not clear it. No
  such row was seen; a name longer than those seen so far might make one. The log
  names the height of one it meets in a list that held still, but a log without that
  line does not prove that there was none.
- **`10 black copies in a row`** came up once in the first session and went by itself two
  seconds later. What the game showed then was not noted.
- **A failed price request is not repeated by itself.** The reason stands in the
  window. The app asks again at its next start, or when you turn *Get prices* off and
  on: at once after `no answer from GGG`, and in an hour after `GGG asked to wait` or
  `answer not understood`. `no answer from GGG` is also said when the server answered
  with an error; the log has its status.
- **A list that changes while it is open** was not observed. If the game does that,
  rows remembered from before could count until the list is closed.
- **English client only**, and no labels in exclusive fullscreen.
- **WebView2 connects on its own.** Its processes draw the app's windows and are
  Microsoft's, outside the app's code. For the quest tracker they were seen to open
  connections to Microsoft from a few seconds after the start, with nothing switched
  on ([its guide](../quest-tracker/README.md) § "Known limitations"). It was not
  measured for this app, and the same is to be expected.
- **An install has not yet run from a real release**, in this app or in its sister
  apps. The tests cover it in parts that no test joins. `ep-update`'s run every step
  up to the restart, with a fake GitHub and files in a temporary folder, and
  exchange the exe of a small program while it runs. `ep-net`'s run the download and
  its redirect against a server on the same PC. No test covers the start of the new
  version.
- **The update check reads the 30 most recent releases** of the repository, every
  app's together; an older one is not seen. A network that blocks `api.github.com`,
  `github.com` or GitHub's asset host makes a check or an install fail with its
  reason. GitHub answers at most 60 such requests an hour from one IP address
  (GitHub's documentation, not measured here).
- **An install needs a folder the app can write in.** Elsewhere, under `Program
  Files` for example, it fails at once, before any download.
- **The replaced exe stays as `<exe>.old` until the next start**, because Windows does
  not let a running exe be deleted. An older version after that is an earlier
  release, downloaded by hand.
- **Antivirus and SmartScreen behaviour is not established.** The exe has no
  Authenticode signature, and how an antivirus treats one that downloads and renames
  its own file was not measured.

## Maintenance triggers

- **A game patch that moves, resizes or recolours the panel**: new screenshots, then
  the numbers in `eh-watch`'s `layout.rs`, `check.rs` and `rows.rs`, the research
  doc and `RUNTIME_DATA_MODELS.md` together. The sign of it is `Ready: no list seen.`
  with a list open.
- **New or renamed rewards**: refresh the table ([`rewards-data.md`](rewards-data.md)
  § "Refreshing it"). The sign is `Can't read this one` on a row that reads well.
- **A patch that changes combinations or adds a rune**: renew the cached page with
  `py -3 -m tools.expedition_helper.rewards fetch --max-age 0`, since a page younger than 7
  days is not asked for again without it. Then the rest of refreshing `rewards.json`
  ([`rewards-data.md`](rewards-data.md) § "Refreshing it"), and
  `py -3 -m tools.expedition_helper.runes extract`, `check` and `compare`
  ([`rewards-data.md`](rewards-data.md) § "The combinations"). The sign is `Rune not read` on
  rows that read well, with `fixed runes that disagree`, `a glyph that contradicts the name`,
  `another number of tiles than the combination has` or `no combination of this reward and
  quantity` in the log. Do it after every patch that touches Expedition even without a sign,
  since not every change shows one ([Known limitations](#known-limitations)).
- **A patch that changes what runes do, or guides that change their mind**: read the guides
  again and edit `rune-ratings.json`, with the new dates ([`rewards-data.md`](rewards-data.md)
  § "The rune ratings"). The app shows no date, so nothing on the screen says that they are old.
- **A patch that redraws the runes' tiles, the gold frame or the blue corners**: the numbers in
  `eh-watch`'s `marks.rs`, over new screenshots. The sign is `an unsure gold frame`, `unsure
  blue corners in the list` or `a row without exactly one fixed tile in the list` in the log.
  If a patch draws the gold frame in another colour, the log shows none of these. Each row says
  `Passes on none`, and once the whole list is known the rune labels go. So the sign is a list
  whose picture has gold frames and whose log has `passes on none` throughout.
- **A new league**: the default in `eh-app`'s `league.rs`, with Crafting Helper's.
- **GGG changing the feed**: Crafting Helper's guide lists what to change
  ([Maintenance triggers](../crafting-helper/README.md#maintenance-triggers)); the
  rule is shared, so both apps' tests have to pass.
- **A change to `qt-screen`'s name match or to `qt-capture`** is a change to this
  app: run `eh-core`'s and `eh-watch`'s tests, the latter with `EH_SHOTS`.
- **A dependency bump**: keep the versions equal to the quest tracker's; the guard
  fails on any other.
- **GitHub changing its API, its release flow or its asset host**, or the repository,
  the tag prefix `expedition-helper-v` or the asset names changing: update the shared
  crates and `tools/expedition_helper/release.py` together
  ([`app-updates.md`](../app-updates.md) § "The shared crates").
- **The signing key changing** (rotated or lost): follow
  [`app-updates.md`](../app-updates.md) § "Rotating the key"; a copy built with the
  old key cannot install a release signed with the new one.

## Release notes

### 1.0.1

- New: a second label beside each row says which rune the combination passes on to later
  monsters, the one in the gold frame, and the app's verdict on it: `take it`, `good to
  pass on`, `risky`, or `avoid if` and for whom. A rune the app has no verdict on is its name
  alone.
- A rune that every row passes on is said once, above the others.
- The last list in the main window names the runes too, with a reason for each verdict.
- The verdicts are this project's own judgement, based on player guides read on 2026-12-30 and
  not measured in the game. The app does not know your build or what you already carry.
- A rune the app is not sure of says `Rune not read`. It never gets a guessed name. After a game
  patch that changes combinations a name can still be wrong until the app has a new table.
- The rune labels need no prices and send nothing: the lists they use are built into the app.
- Some rewards that never have a price, such as `Uncut Skill Gem` and `Verisium Pile`, said
  `Can't read this one`, because the game writes them without a quantity. They read now.
- A long reward beside five runes, such as `Skill Level 20: Verisium Manifestations`, could
  say `Can't read this one`, because its first letter was cut off. It reads now.
- Values, `Best` and the other marks are as before.
- The rune labels were tried in the game for seven minutes and then for 82 minutes of play, where
  `Verisium Pile` read without a quantity and showed its rune. The change for long rewards beside
  five runes came after that: it was tried on screenshots only and has not been seen over the
  game. Not every verdict has been seen there either.

### 1.0.0

The first version.

- A label beside each row of the list an Expedition Remnant opens, with the
  reward's value in your league, in Exalted or Divine Orbs.
- *Get prices*, off by default: turn it on to see values. The app then asks GGG's
  public Currency Exchange data for one hour's prices, once when you turn it on and
  once at each start. Until you do, the labels say `No price`, and a note beside the
  list says where to turn prices on.
- The most valuable row is marked `Best` when every row has a price and the whole
  list was seen, and `Highest known` otherwise, with a note that says what is
  missing.
- A row without a price says why, and a row that did not read says so.
- The labels step aside while the mouse is on the list, and let every click
  through.
- A window with the switches, the league, the hour and age of the prices, and the
  last list in words. Two themes, Exile and Claude.
- Updates from the app: *Check now* asks GitHub whether a newer version is out, and
  *Automatically check for updates*, off by default, does so by itself. A newer
  version is installed only when you press its button, and only after its signature
  was checked.
- With *Get prices* and *Automatically check for updates* off, and no update button
  pressed, the app itself sends nothing. WebView2, the Microsoft runtime that draws
  its windows, makes connections of its own.
- Nothing is sent to the game. While no list is open the app looks at one small
  spot of the game's window twice a second, and at nothing while the game is not in
  front.
