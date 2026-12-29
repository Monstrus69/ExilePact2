# Review of the prices switch and the updates section (impeccable critique)

Run: 2026-12-29, `impeccable` 4.7.1, `critique` against
[`../ui-design.md`](../ui-design.md) before any of it was built, with the
app-screen rules of `taste-skill` 2.1.5 (`references/app-screens.md`: settings,
empty and error states, house rules) beside it. It covers what the first release
adds: the switch *Get prices*, everything said while it is off, the lines for a
request that failed, and the section *Updates*. The rest was reviewed in
[`review-direction.md`](review-direction.md) and
[`review-pages.md`](review-pages.md).

**DEGRADED: single-context** (the critique ran inside one implementer session
that has no sub-agent tool and no way to ask the owner; the design review came
first and the detector run after it, in that session).

Questions skipped: the owner could not be asked here. That both switches are off
at first is his decision, and so is that reading and labelling go on without
prices (both 2026-12-29).

**What was looked at.** A **throwaway mock**: a copy of the built pages outside
the repository, with the new controls and words put in, in headless Microsoft
Edge, with the app's own theme files, frame and fonts. The mock is not kept and
no picture is committed. In it:

- the app's own layout check, `corner-safety`, extended to the new states: 384
  cases of the main window (480 × 720 and 400 × 480, at 100 and 150 % and at text
  200 %, both themes) and 18 of the labels with prices off, no failure. Its
  controls were reported, and so was a window made too low for seven rows;
- nine states of the window by eye, in one theme each, and the labels with prices
  off in both, over near-black and over white;
- the length of every help line and of the note in the theme's font.

What the mock settled is marked *mock*. It says nothing about the app's own
windows, about the game behind the labels, or about a real request or install.

**The detector** (`impeccable detect --json`) returned `[]` for the direction,
for the mock's source and for one rendered state in Exile. On two in Claude it gave
`tight-leading` alone, six and eight times: 14 px text on 18 px lines and 16 on 20,
Claude's own tokens, shared by the sister apps. They stay. The run's snapshot was
not saved under `.impeccable/`, which is outside this change's files.

Mode: **Operate**. The window is opened to allow something once, and afterwards to
see whether it works.

## Critique

### Design health (Nielsen, 0 to 4)

Scored on the first outline: a switch for the prices above the league, the sister
apps' updates section taken as it is, and the failure lines with their last
sentence exchanged. `ui-design.md` as committed already holds every change below.

| # | Heuristic | Score | Key issue |
|---|---|---|---|
| 1 | Visibility of system status | 2 | A newer version that a check found was said below the last list alone, out of sight under a long one |
| 2 | Match with the real world | 3 | "Turn on", "prices", GGG and GitHub by name. "The hour to 15:00 UTC" stays: it is what the data is |
| 3 | User control and freedom | 2 | A second click on the install button would have landed on *Cancel* |
| 4 | Consistency and standards | 3 | The sister apps' words and states; one help sentence of theirs would have been false here |
| 5 | Error prevention | 2 | "Off and on asks again", said to a player whom GGG has just asked to wait |
| 6 | Recognition rather than recall | 3 | The line names the switch that turns prices on, and the switch is right above it |
| 7 | Flexibility and efficiency | 3 | Two switches, each set once; *Check now* for who wants no automatic check |
| 8 | Aesthetic and minimalist design | 2 | Help of three and four lines pushed the list down |
| 9 | Error recovery | 3 | Every failure has a reason and a next step |
| 10 | Help and documentation | 2 | "Once a day" hid that a check is also sent at each start |
| **Total** | | **25/40** | Acceptable; the gaps are where the window would have promised something else than the app does |

Cognitive load: low. Three switches in the window, two of them in one section, and
none depends on another.

### Design specificity

The words could not be moved to another app: they name whose data is asked for,
what an hour is, and what a list looks like without prices. The updates section is
the family's on purpose, and is meant to be recognised by who has a sister app.

### What works

- **The permission stands where it is given.** Who is asked, when, and what is not
  sent, under the switch itself and before it is turned on.
- **Off is a state, not a fault.** No warning colour, no `!`, and the same
  sentence tells how to change it.
- **The same answer in three places**, each for another moment: the note beside the
  list, the prices line, and the last list's result. Nobody has to know that the
  main window exists to learn why there is no value.

### Priority issues and what changed

1. **[P1] An app that seems not to work** (heuristics 1, 6). A first-time player
   opens a list and sees `No price` seven times.
   *Changed:* the note gives the reason and the place, `Prices are off:` / `turn on
   in Expedition Helper`; the prices line names the switch; the last list says
   `No row has a price: prices are off.`, and before the first list that it will come
   without values.
2. **[P1] A failure line that sends the player to ask again too soon**
   (heuristic 5). After `GGG asked to wait`, turning prices off and on sends nothing
   within the hour, so the plain sentence would have been untrue, and impolite
   where it was true.
   *Changed:* `in an hour` for that reason, for an answer that was not understood and
   for a league without trades; without it after no answer, where asking again at
   once is right; after a clock that is behind, set the clock first.
3. **[P1] "Once a day" was not the whole truth** (heuristic 10). The shared updater
   keeps no time between runs, so it checks at each start too (read in `ep-update`,
   `updater.rs`).
   *Changed:* "when turned on, at each start, then once a day". The next try an hour
   after a failed check is left to the guide.
4. **[P1] The sister apps' promise, "never connects unless you ask it to"**
   (heuristic 4). With prices on this app connects while the update switch is off.
   *Changed:* the sentence is about GitHub alone.
5. **[P2] An update nobody sees** (heuristic 1). The section is under the last list;
   with seven rows little more than its heading shows. The sister apps mark a newer
   version in the main window's header.
   *Changed:* the foot, which stays in sight, says `Version 1.0.0, 1.1.0 is
   available`.
6. **[P2] Install, then *Cancel* under the same pointer** (heuristic 3). Where the
   sister apps have *Cancel*, the install button was a moment before.
   *Changed:* *Cancel* stands beside the bar it stops. Reasoned, not tried with a
   real download.
7. **[P2] The league select without a choice** (heuristic 6). With prices off it
   offers one league, for as long as they are off, and would look broken.
   *Changed:* the prices line says that the other leagues come with the prices.
8. **[P2] Help that pushed the list out of sight** (heuristic 8). Three lines for the
   prices and four for the updates in Exile (*mock*).
   *Changed:* two and three. "Hourly" went from the first: the prices line names the
   hour. A seven-row list with the line under its result needs 682 px of window
   height all the same, so the default grows from 680 to 720 (*mock*).
9. **[P2] A name that ran into its sentence** (heuristic 2). "When you turn Get prices
   off and on" had to be read twice (*mock*).
   *Changed:* "turn prices off and on"; the one line that has to name the switch puts
   it in quotes.
10. **[P2] Buttons that could not be read while they rest** (accessibility). The
    family's disabled colours have 2.3:1 in Exile and 3.0:1 in Claude (computed), and
    a disabled button loses the keyboard focus (tried in Edge).
    *Changed:* a resting button keeps the focus and has 6.8:1 and 8.4:1.
11. **[P3] A bar that runs back and forth** when a size is unknown would have been the
    window's only motion of that kind.
    *Changed:* the numbers alone.
12. **[P3] `No room for the labels: the values are below.`** is untrue without prices.
    *Changed:* `the last list is below`, true in every state.

### Personas

- **First-timer (Jordan):** meets `No price` and the reason in the same glance, and
  finds the switch as the second control of the window. He may still take the note for
  part of the game's own list; the guide has to say early where values come from.
- **Power user (Alex):** turns both switches on once. He will look for a refresh
  button; off and on is the way, for a newer hour only, and the guide has to say so.
- **The careful one (Riley), who allows nothing unread:** finds host, moment and
  limit under each switch. The address any server sees with a request, and the
  connections of the browser part of Windows that draws the pages, are not the
  switches' to govern: they belong in the guide, plainly.
- **Accessibility (Sam):** hears the prices line change when the switch is turned,
  which a line that is not a live region would not have told.

## Decisions

1. **One window.** *A settings window*, as the sister apps have, was rejected: a third
   window for two switches, and the prices switch would be away from the line it
   explains. *Tabs* hide one half behind the other.
2. **The prices switch between *Label the combinations* and the league.** *At the
   top* was rejected: what the app does on the screen comes first. *Under the prices
   line* puts the cause below its effect.
3. **Its name is *Get prices*.** *Show prices* sounds as if they were there already
   and nothing would be sent; *Use online prices* names a thing no player has asked
   about; *Ask GGG for prices* is the help's part.
4. **Labels go on with prices off**, `No price` on each and the reason once in the
   note (the owner's decision). The shape is the one that a failed request has, so
   nothing new has to be learned.
5. **The league select stays, with the saved league alone.** *Hidden*, the list below
   would jump when the switch is turned; *disabled*, it could not be read as well and
   would not say why.
6. **Failure lines name the two ways that work**, the next start and off and on, and
   `in an hour` where off and on needs it.
7. **Updates below the last list**, with a word in the foot. *Above the list* was
   rejected: it would take a third of the window for something looked at
   rarely. *In the foot* there is no room for its lines at 400 px.
8. **The words and states are `ep-update`'s**, unchanged. What differs from the sister
   apps' section: the help's first and last sentence, the place of *Cancel*, resting
   buttons that can be read, no running bar, no second version line (the foot has
   it), and 500 weight where they use green.
9. **480 × 720 by default**, 760 being the most allowed. At 700 seven priced rows fit
   and their extra line too, but no more; at 720 the heading *Updates* shows under
   seven rows, which tells that the window goes on (*mock*).

### Considered and not done

- **A refresh button**, or prices asked for again by a timer: more requests than the
  player allowed.
- **A question at the first start**, "May the app get prices?". A window in the way of
  an app whose other half works without an answer; the note says it when it matters.
- **The warning colour for prices that are off.** Nothing went wrong, and a colour that
  is always there stops being read.
- **Telling on the prices line that a newer hour is out.** It would invite a request
  every hour. The line gives the age, and that is what matters for the choice.
- **Word of an update beside the game's list.** The game comes first.
- **A link to the release page.** The family has none: a failed install says why and
  offers another try.

## Left for the built pages

- **`corner-safety` has to change with the section.** `window-seven-rows` asks today
  that nothing at all needs scrolling. With *Updates* below the list the page scrolls
  by design, so the case has to ask that the seventh row ends above the edge of the
  part that scrolls, at the window's top, and has to be seen failing in a window too
  low. Its window size, `tauri.conf.json` and `MAIN_WINDOW` in the guard test go to
  480 × 720 together.
- The section in every state at 400 × 480 and at text 200 %, in the real page and not in
  a mock; the focus after a button goes away; the live regions.
- Whether `turn on in Expedition Helper` is understood beside the game's list, and how
  the note looks there: the first session with the switch.
- The restart after an install, which has not been run from a real release in any of
  the four apps.
