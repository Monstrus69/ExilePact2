# Review of the built pages (impeccable audit)

Run: 2026-12-29, `impeccable` 4.7.1, `audit` of the rendered previews of both
pages, the labels (`labels.html`, `src/labels/`) and the main window
(`index.html`, `src/App.svelte`), against [`../ui-design.md`](../ui-design.md)
and what [`review-direction.md`](review-direction.md) left for the built pages.
The app-screen rules of `taste-skill` 2.1.5 (`references/app-screens.md`) were
read beside it; where they and the design differ, the design holds.

**DEGRADED: single-context** (the audit ran in the implementer session that
built the pages, with no sub-agent tool and no way to ask the owner).

## What was looked at

- **Every state of the two state lists has a preview**, one view fixture each:
  under `npm run dev`, `http://127.0.0.1:1423/labels.html?state=<state>` and
  `http://127.0.0.1:1423/?state=<state>`, with `theme=claude` for the other
  look. The labels stand beside flat bands in place of the rows;
  `scene=bright` and `scene=dark` put them over white and near-black instead.
  All thirty were looked at by eye in headless Microsoft Edge, each in one theme
  at least. No picture is committed.
- **`npm run corner-safety`: 516 cases, 0 failures.** 288 are the labels: the
  twelve states and four sets of the longest words, in both themes, at display
  scales of 75, 100, 125, 133, 150, 175 and 200 %, and with Windows' text size
  at 225 % (display 100 %) and at 150 % (display 150 %). Each is drawn as the app
  draws it, from a view whose boxes are rounded as Rust rounds them, in a page
  as large as the label window. 228 are the main window: 480 × 680 and
  400 × 480, at 100 and 150 % and at text 200 %. All twelve controls were
  reported (words at twice their size, one for each page and scale), and so was
  each of five faults put in on purpose: words that need more room, a notch
  moved off its label, the text size setting left in, content over the frame,
  and a list too tall for seven rows.
- **Contrast**, measured on the pixels behind each text run of every state, the
  labels over white and over near-black: 6.4:1 at the least on a label
  (`Can't read this one`, Claude, over white) and 7.6:1 in the main window
  (secondary text over Exile's masonry). The labels agree with the design's
  computed figures within 0.2.
- **The frame's art**, measured from the pixels at both window sizes: it stays
  inside the edges and corners `steel.css` keeps clear, but for a single pixel.
- **Keyboard and names:** Tab goes switch, league, theme; each control has its
  visible label as its name, the two live regions and the table's heads are
  there, and a long list scrolls from the keyboard.
- **A Windows contrast theme**, as Edge emulates one, in both themes.
- **The detector** (`impeccable detect --json`) returned `[]` for the sources
  and for six rendered previews, three of each page.

## The longest words

The design asked for the 180 px label to be measured again. In the theme's font,
at 14 px type, padding of 9 px a side not counted:

| Set | Longest words | Width | Room |
|---|---|---|---|
| 96 px | `12500 Exalted` | 76.8 px | 78 px |
| 180 px | `under 0.1 Exalted, few trades` | 157.0 px | 162 px |
| 96 px, 12 px type | `12500 Exalted` | 65.8 px | 67.2 px |
| 180 px, 12 px type | `under 0.1 Exalted, few trades` | 134.6 px | 139.2 px |

So both widths hold, and 160 px would not have. `corner-safety` prints these
figures at the end of each run.

## Audit health

| # | Dimension | Score | Key finding |
|---|---|---|---|
| 1 | Accessibility | 2 → 3 | Exile's switch and select lost their marks in a contrast theme (finding 1). The labels are not announced, as the design states; the last list says all they say |
| 2 | Performance | 4 | Seven or eight small shapes at most in a state, no image on the label page, no motion on it; words are measured when they change, not in a loop |
| 3 | Theming | 4 | Colours from the copied tokens and, in Exile's controls, the kit's own, which `src/steel.test.ts` holds; the only others are the preview's flat scenes |
| 4 | Responsive | 3 → 4 | The boxes are Rust's at every scale; the window holds from 400 × 480 and at text 200 % (findings 2 and 4) |
| 5 | Implementation integrity | 4 | The pages draw what Rust sends and hold no word but headings, control labels and help |
| **Total** | | **17/20 → 19/20** | **Excellent** |

The look holds together: the filled plate is the first thing read in every
state with a certain best, and the outlined one is not taken for it over the
grey, white or near-black scene.

## Findings and what changed

1. **[P2] A contrast theme took Exile's controls apart** (Accessibility). The
   select lost its arrow, the switch kept steel colours beside Windows' own, and
   the masonry turned the page grey behind text on white patches.
   *Changed:* masonry, select and switch are painted only without such a theme;
   with one, the plain controls stand in, and the switch is drawn in Windows'
   colours.
2. **[P2] At text 200 % the fixed title and foot left little to scroll**
   (Responsive). The default window is then 340 of the page's pixels high, and
   title, status line and foot took 161 to 244 of them, by theme and status line.
   *Changed:* in a page under 420 px high everything scrolls as one, clear of
   the frame's corners.
3. **[P3] The tag stood against the reward's name** in the last list, a hair's
   breadth from it.
   *Changed:* a little more room after the plate.
4. **[P3] Exile's scrollbar touched the panels** (Responsive), so their right
   edge and the bar read as one line.
   *Changed:* the bar stands 6 px off them, still inside the rail.

## Where the pages depart from `ui-design.md`

| The design | The pages | Why |
|---|---|---|
| Title, status line and foot stay; only the middle scrolls | Under 420 px of page height all of it scrolls | Finding 2. At 100 % text no allowed window size is that low |
| Exile: frame, masonry, panels | In a Windows contrast theme the masonry and the kit's controls are left out | Finding 1 |
| No text under 12 px, and words that outgrow their box are drawn at the size that fits | In the 12 px set both cannot hold for such words | It takes an amount of six figures in Exalted Orbs, so an hour without a Divine Orb price, in a narrow set: `125000 Exalted` is drawn at 11.4 px rather than cut. None of the words measured above does it |

The dark line around a tagged label's edge is the label's own ground, so it has
the ground's opacity of 0.92, as on the reveal badges.

## Checked and left as is

- **The labels keep their size at a larger text size setting.** Rust placed them
  by the rows; the last list is what grows.
- **Exile's switch differs between on and off by its knob's place and a shade of
  steel**, not by a bright colour. It is the family's switch, and the status
  line says `Off` in words.
- **The table's columns are both left-aligned.** Amounts in two units would not
  line up by their digits, and the reasons under them read better from the left.
- **An empty *Last list* is a sentence and no table.** It says what will be
  there.

## Not established

- How the labels look over the game: the bands are flat stand-ins, and the
  panel's own sizes and colours come from the research doc and Live procedure 2.
- The pages in the app's own windows: Edge with a set pixel ratio stood in for
  the transparent window, for displays that are not at 100 % and for the text
  size setting. That the setting multiplies the page's pixel is read in
  Microsoft's reference, not measured here.
- What a screen reader says: the names and live regions were read from the
  browser's accessibility tree, not heard.
