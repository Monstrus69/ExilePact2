# Expedition Helper

A small app for Path of Exile 2 that says what each Runeshape combination is
worth while you choose one at an Expedition Remnant. When the game's list opens,
a label appears beside each row with the reward's value, and the most valuable
row is marked. Prices come from Grinding Gear Games' public Currency Exchange
data, asked for once when the app starts. The app reads the screen and that one
answer; it sends the game no key, click or movement and reads no game memory.

**Not released.** The app was tried in the game in one session, on 2026-12-29
([what it showed](expedition-helper-research.md) § "Live 2"); what it did not show
is under [Known limitations](#known-limitations). There is no download, update
check or installer: build it from this checkout
([Working on the app](#working-on-the-app)).

- UI design, with every word on a label or a line: [`ui-design.md`](ui-design.md);
  its reviews: [before the pages](design/review-direction.md),
  [of the built pages](design/review-pages.md),
  [of the two switches and the updates section](design/review-release.md), before
  they are built
- What was measured of the game's list, and how:
  [`expedition-helper-research.md`](expedition-helper-research.md); the facts any
  mod can use: [`RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md)
  § "Runeshape combinations panel (on screen)"
- The rewards and their exchange ids: [`rewards-data.md`](rewards-data.md)
- Why the prices come from this feed, at every start:
  [ADR 0008](../adr/0008-expedition-helper-prices.md)

## Overview

- **Labels over the game.** One stands right of the game's panel beside each
  whole row, level with it. They let every click through and never take the
  focus. They appear once the list was read, and go when it closes, scrolls or
  changes, or when another window comes to the front.
- **They step aside for the mouse.** While the pointer is on the list or its
  scrollbar, no label shows, because the game opens the row's tooltip in the same
  place. Take the mouse off the list to see them again.
- **The main window** has the switch *Label the combinations* (on by default),
  the league, a line that says which hour the prices are from and how old that
  is, the last list in words, and the theme (*Exile*, the default, or *Claude*).
  Its status line says what the app is doing or what keeps it from working.
  Closing the window quits the app. Only one copy runs; starting a second brings
  the first to the front.
- **Only the list of a Remnant** gets labels. The hideout's Runeshape Tome shows
  the same rows, and the app leaves it alone.

What a label says:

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
| `No price`, with a note | There are no prices in this run; the note gives the reason |
| `Can't read this one` | The row or its quantity did not read. The app does not guess |

A list of one row gets its value and no tag. A note stands above or below the
labels when something is missing:
how many rows have no price or did not read, that the list has more rows, or
where the most valuable row is when it is scrolled out of view.

**A list that scrolls** is remembered while it stays open, so rows scrolled past
still count: scroll through it once and `Best` can stand alone. The app forgets
them and starts over when the list closes, another window comes to the front, the
game's window changes size, the switch moves, more than two seconds pass without a
look that saw the list, or a jump leaves fewer than two known rows in view. The
game can open a list where it was left, already scrolled down: the rows above then
count as not seen until you scroll up.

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
  `false` loads it on), `league` (as GGG's data writes it, 1 to 64 characters;
  anything else loads `Conquerors of Wraeclast`) and `theme` (`"exile"` or
  `"claude"`; anything else loads Exile). Written at each change, through a
  temporary file renamed over the old one.
- `diag.log`: one line per event, with the UTC time, moved to `diag.log.1` when it
  reaches 1 MiB:
  - `start: ...` (version, switch, theme) and `stop: after <n> s`.
  - `prices: asking for the hour starting <unix time>`, then the answer's status,
    how many markets it holds, how many are in your league and how many leagues are
    offered, or why there is no price; or that nothing was asked because of the
    clock.
  - `status: ...` whenever the status line changes, with its words.
  - `watch: the game is in front, <width>x<height>`, with a remark when the app
    knows no place for the list in that size.
  - `list: rows <a> to <b> of <n> read, ...`: whether that is all of the list, and
    for each row on the screen its reward, quantity, price of one, value and the
    words of its label. A list that did not change is written once.
  - `watch: minute: ...`: what the looks of a minute cost
    ([What a look costs](#what-a-look-costs)). Of minutes in a row without a copy
    only the first is written.
  - `labels: ...` about the label window, and `error: ...` with the call that
    failed.

  No line holds text read off the screen, the name of a league or anything about
  your account or character.

### npm scripts

Run from `apps/expedition-helper/`, or with `npm --prefix apps/expedition-helper`.

| Script | What it does |
|---|---|
| `npm run dev` | The pages alone in a browser, over the view fixtures: `http://127.0.0.1:1423/?state=<state>` for the main window, `/labels.html?state=<state>` for the labels, `&theme=claude` for the other theme, and for the labels `&scene=bright` or `dark`. The states are listed in [`ui-design.md`](ui-design.md) § "Label states" and § "Window states". |
| `npm run build` | Type-checks the pages and writes `dist/`, which the executable embeds. Needed before any `cargo` build of the `expedition-helper` package. |
| `npm test` | The pages' tests, in jsdom. |
| `npm run start` | The app under `tauri dev`. |
| `npm run corner-safety` | Draws every state of both windows in the installed Edge, headless, in both themes and at several scales, and fails when words are cut, a box is out of place, text is under 12 px or content lies over the Exile frame. `-- --only <text>` runs the cases whose name contains the text (`labels`, `window`). |
| `npm run release` | `tauri build --no-bundle`: `target/release/Expedition Helper.exe`. |

The developer tool that writes the reward table, `py -3 -m
tools.expedition_helper.rewards`, is described in [`rewards-data.md`](rewards-data.md)
§ "Refreshing it".

## How a value is made

1. **The list is found by its place and colours.** Seven small patches of the
   panel's art tell whether it is open; the rows are then found by their paper
   ([research](expedition-helper-research.md) § "Telling the open list from
   everything else").
2. **A row's text becomes a quantity and a reward.** Windows' OCR reads it, and
   the name is matched against the 285 rewards of the app's data. A match has to be
   near and clearly nearer than any other name; `Lesser`, `Greater`, `Perfect` and
   every number have to be the same. A row that is not sure is `Can't read this
   one`: another reward's price beside a row would be worse than none.
3. **The reward's exchange id gives its price** in Exalted Orbs, by the same rule
   as Crafting Helper's costs: what was traded for it against Exalted, Chaos and
   Divine Orbs in one hour, pooled
   ([`crafting-cost-spec.md`](../models/crafting-cost-spec.md) § "From the answer
   to a price"). The rule is the shared crate `ep-prices`, so both apps give one
   item one price.
4. **Price times quantity is the value**, written in Divine Orbs from one Divine
   Orb up.

The price is one past hour's average, not an offer. The hour is the one before the
last that ended, so it ended one to two hours before the app started. An app left
open keeps the prices of its start, and the prices line says how old they are;
start it again for newer ones.

**The league** is `Conquerors of Wraeclast` until you pick another. One answer
covers every league, so a change asks for nothing. Private leagues and the two
named `Early Access` are not offered. The app never changes the league by itself:
when the hour holds no trades for it, the prices line says so.

## What a look costs

The app does not compare the whole screen. While the game is not in front, or the
switch is off, it copies nothing. Otherwise it looks twice a second:

- **No list open**: one copy of one small area of the panel's place, 0.8 % of the
  game's window at 2560 × 1440, and no OCR.
- **A list open**: one copy of the list's area, 15 % of the window at that size.
  The OCR runs only when the picture of the list changed, so a list that stays as
  it is gets read once. While labels are up the app also asks Windows for the
  mouse pointer's place ten times a second.

**Measured on the running app** (2026-12-29, one session on the owner's PC, the game
2560 × 1440; [research](expedition-helper-research.md) § "Live 2"):

| What the app was doing | CPU time in a minute | Read from |
|---|---|---|
| Looking twice a second, no list open, the game in front | 0.047 s, 0.08 % of one core | the app's process, from outside, one minute |
| *Label the combinations* off | 0 s | the same, the next minute |
| Looking, no list open | 0 to 0.094 s, 0.047 s on average | its watch thread, 30 minutes of the log |
| A list open and left alone | 0.66 to 0.67 s, 1.1 % of one core, no OCR | the same, 3 minutes |
| A list of 19 rows open and scrolled through | 1.1 s, with 10 OCR calls | the same, one minute |
| Another window in front | 0 to 0.016 s, no copies | the same, 3 minutes |

**Not in these figures**: the WebView2 processes that draw the two windows, and,
where only the watch thread was read, what the OCR and the pages use on the app's
other threads. The whole process was not timed with a list open.

You can read the same of your own PC: `watch: minute:` in the log gives the looks,
the copies and their pixels, the reads and the watch thread's CPU time. Windows
counts that time in steps of 15.6 ms, so for such short work it is a rough figure:
against known busy times it came out between a third too low and three quarters too
high (measured 2026-12-29).

**The parts**, measured on the same PC before the session, outside the running app:

| What | Cost | How |
|---|---|---|
| Copying 380 × 40 px | 0.44 ms of CPU time, 10 ms elapsed | 2026-12-28, a Python script making 600 of the same kind of copy, screen 2560 × 1440; the game was running, whether in front was not noted |
| Copying 700 × 900 px | 2.8 ms of CPU time, 10 ms elapsed | the same |
| Telling from a small copy whether the list is open | 13 µs | optimised test build ([research](expedition-helper-research.md) § "The margins of the reader's limits") |
| Finding the rows in a copy of the list | 1.7 ms | the same |
| Comparing two copies of the list | 2.6 ms | the same |
| OCR of a list of 7 rows | about 190 ms elapsed | 41 pictures through the quest tracker's `ocr.ps1` |

## Privacy

- **One request per start, and no other.** When the app starts it asks GGG's
  public exchange data for one hour: `GET
  https://web.poecdn.com/api/currency-exchange/poe2/<hour>`, where `<hour>` is the
  unix time the hour started at. This happens at every start, also with *Label the
  combinations* off, and there is no setting against it: without prices the app has
  nothing to say. It never asks a second time in the same run, not after a failure
  and not for another league.
- **What the request carries**: `Accept: application/json`, `User-Agent:
  ExilePact2-expedition-helper` and the `Accept-Encoding` (gzip) that Windows adds.
  No version, no machine detail, no cookie and no credential. It goes over HTTPS on
  port 443 through Windows' own WinHTTP and proxy settings, follows no redirect,
  and ends after 20 s or 16 MiB. GGG's server sees your IP address, the hour and
  those headers. The answer stays in memory, as prices, until the app closes.
- **No update check** and no other address: `ep-net`, which the apps share, holds
  the only network code (`tests.test_expedition_helper_guard`). WebView2,
  Microsoft's runtime that draws the windows, connects on its own, as measured for
  the quest tracker ([its guide](../quest-tracker/README.md) § "Known
  limitations").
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
  file and installs no hook.
- **What it writes**: `settings.json`, `diag.log` and `diag.log.1` in its folder
  ([Command reference](#command-reference)). The log names the rewards of the lists
  it read, with their values. WebView2 keeps its own profile in
  `%LOCALAPPDATA%\net.exilepact2.expedition-helper\`.

## Working on the app

| Path | What it holds |
|---|---|
| `apps/expedition-helper/crates/eh-core/` | The rules, with no screen, clock or network: a row's text to a quantity and a reward (`row.rs`), its value and which row is best (`worth.rs`), what is remembered of a list that scrolls (`memory.rs`), the reward table (`rewards.rs`). |
| `apps/expedition-helper/crates/eh-watch/` | The reader: where the panel is in a window of a given size (`layout.rs`), whether it is open (`check.rs`), its rows and their text (`rows.rs`, `reader.rs`). The OCR is given to it. |
| `apps/expedition-helper/crates/eh-app/` | The app without Tauri: settings, league, the one price request and its tables, the watch loop (`watch.rs`), where the labels go (`place.rs`), the log, and every word both windows show (`view.rs`). |
| `apps/expedition-helper/src-tauri/` | The Tauri glue: the two windows, the screen copies and OCR (through the quest tracker's `qt-capture`), the display scales, the request through `ep-net`. |
| `apps/expedition-helper/src/` | The Svelte pages, the main window and the labels, and `ipc.ts`, the view's types. |
| `apps/expedition-helper/theme/` | The family's theme: byte copies of the quest tracker's tokens, Exile palette, fonts, frame and masonry. |
| `apps/expedition-helper/data/rewards.json` | The reward table ([`rewards-data.md`](rewards-data.md)). |
| `apps/expedition-helper/fixtures/views/` | One whole view per state of both windows, shared by the pages' tests and `eh-app`'s. |
| `apps/quest-tracker/crates/qt-screen/`, `qt-capture/` | The quest tracker's screen crates, taken by path and unchanged: the image and the name match, the copies and Windows' OCR. |
| `apps/shared/` | `ep-prices`, the price rule, and `ep-net`, the network code ([`app-updates.md`](../app-updates.md) § "The shared crates"). |
| `tools/expedition_helper/` | Developer-only: the reward table's tool, `rewards.py`. |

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
npm --prefix apps/expedition-helper test                                              # the pages, in jsdom
npm --prefix apps/expedition-helper run corner-safety                                 # both windows, in headless Edge
py -3 -m unittest tests.test_expedition_helper_guard                                  # what the app may do, read off its sources
py -3 -m unittest tests.test_expedition_helper_rewards                                # the reward table's tool
py -3 -m tools.expedition_helper.rewards check                                        # the shipped reward table
cargo test --manifest-path apps/shared/Cargo.toml --locked --workspace                # ep-prices and ep-net, 127.0.0.1 only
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

`tests.test_expedition_helper_guard` reads the sources only: no input, process,
memory or hook call anywhere; one file that asks which window is in front; one
network call, in the glue; a label window that passes every click on and takes no
focus; one version everywhere; every package at the quest tracker's version; and no
picture outside the theme and the icons, so no screenshot is committed.

**Changing the icon**: `src-tauri/icons/source.png` (the owner's own image) is the
one source. Regenerate the icon files with
`npm --prefix apps/expedition-helper exec tauri icon apps/expedition-helper/src-tauri/icons/source.png -- --output apps/expedition-helper/src-tauri/icons`,
delete what it writes beyond the files `src-tauri/tauri.conf.json`'s `bundle.icon`
names (plus `64x64.png` and `icon.png`), then run
`cargo clean --manifest-path apps/expedition-helper/Cargo.toml --release -p expedition-helper`
before a release build: an incremental build can keep the old `icon.ico` in the exe
(seen for the waystone roller).

**Releases**: there is no release tool, workflow, signature or in-app update for
this app yet.

## Known limitations

- **Tried in one session only**, of an hour, on one PC. Not seen there: `Best`
  alone, since every list photographed had a row without a price; a label for more
  than one of an item, which only the log has; and the labels when the switch is
  turned off with a list open. The values were compared with the prices the app had
  loaded, not with what the items sold for.
- **Windows' display scale above 100 %.** The labels grow with it and the game's
  rows do not. When two neighbouring rows both need two lines (a tag, or a reason
  under `No price`) and have no room for them, no label shows at all; the status
  line then says `No room for the labels` and the last list has the values. At
  1920 × 1080 that happens from 125 % on (tested on the rows' measured places), at
  2560 × 1440 from 150 % on (computed). At 1920 × 1080 and 100 % such a list gets
  the smaller labels.
- **A Remnant's own rune bar.** The game can draw it right of the panel, where the
  labels stand, so a label can cover a part of it. Clicks go through the label.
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
  quest items, and uncut gems that name no level have none, so a list with one of
  them never has a plain `Best`. They may be the best choice all the same.
- **`Verisium Pile` is always `Can't read this one`.** The game shows it without a
  quantity, and the app takes no item without one. It would have no price either
  way. In the session three rows of two other lists did not read either, at any
  opening the log has. What they said was not noted, and whether the OCR misread
  them or the app's reward table or row rules turned them away is not established.
- **Rows not seen yet**: a quantity of two digits, a quest reward, a list with one
  row, and a row of five runes or fewer whose name is too long for the room beside
  them. The app expects them as the game's own row templates word them; a row that
  differs is `Can't read this one`.
- **A row of another height.** Every row seen had one of two heights. From reading
  the code, not from the game: a row of a clearly different height counts as cut off, so it
  gets no label. Unless it is the topmost row in view, the rows below it get none
  either. The app also takes it that rows are still unseen, so `More rows: scroll
  the list` stays while that row is in view, and scrolling does not clear it. No
  such row was seen; a long name beside five runes or fewer might make one.
- **`10 black copies in a row`** came up once in the session and went by itself two
  seconds later. What the game showed then was not noted.
- **A failed price request is not repeated.** The reason stands in the window, and
  the next start asks again. `no answer from GGG` is also said when the server
  answered with an error; the log has its status.
- **A list that changes while it is open** was not observed. If the game does that,
  rows remembered from before could count until the list is closed.
- **English client only**, and no labels in exclusive fullscreen.

## Maintenance triggers

- **A game patch that moves, resizes or recolours the panel**: new screenshots, then
  the numbers in `eh-watch`'s `layout.rs`, `check.rs` and `rows.rs`, the research
  doc and `RUNTIME_DATA_MODELS.md` together. The sign of it is `Ready: no list seen.`
  with a list open.
- **New or renamed rewards**: refresh the table ([`rewards-data.md`](rewards-data.md)
  § "Refreshing it"). The sign is `Can't read this one` on a row that reads well.
- **A new league**: the default in `eh-app`'s `league.rs`, with Crafting Helper's.
- **GGG changing the feed**: Crafting Helper's guide lists what to change
  ([Maintenance triggers](../crafting-helper/README.md#maintenance-triggers)); the
  rule is shared, so both apps' tests have to pass.
- **A change to `qt-screen`'s name match or to `qt-capture`** is a change to this
  app: run `eh-core`'s and `eh-watch`'s tests, the latter with `EH_SHOTS`.
- **A dependency bump**: keep the versions equal to the quest tracker's; the guard
  fails on any other.

## Release notes

### 1.0.0

The first version, not released yet.

- A label beside each row of the list an Expedition Remnant opens, with the
  reward's value in your league, in Exalted or Divine Orbs.
- The most valuable row is marked `Best` when every row has a price and the whole
  list was seen, and `Highest known` otherwise, with a note that says what is
  missing.
- A row without a price says why, and a row that did not read says so.
- The labels step aside while the mouse is on the list, and let every click
  through.
- A window with the on/off switch, the league, the hour and age of the prices, and
  the last list in words. Two themes, Exile and Claude.
- Prices from GGG's public Currency Exchange data, asked for once at each start.
- Nothing is sent to the game. While no list is open the app looks at one small
  spot of the game's window twice a second, and at nothing while the game is not in
  front.
