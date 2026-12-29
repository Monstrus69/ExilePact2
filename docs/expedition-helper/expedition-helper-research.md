# Expedition Helper: research

What was measured about the game for the Expedition Helper, how each figure was
read, and what is still open. The facts any mod can use are copied into
[`../RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md)
§ "Runeshape combinations panel (on screen)".

Labels: **measured** (read off the pixels of the owner's screenshots, or
printed by a test or a tool named beside it), **static reading** (read in the
game's files, never watched in the game) and **not established**.

The reader built on this is the crate
`apps/expedition-helper/crates/eh-watch`. Its numbers stand in `src/layout.rs`,
`src/check.rs` and `src/rows.rs`, each beside the figure it rests on.

## The Runeshape Combinations panel

The list of combinations that an Expedition Remnant opens. The evidence is 14
screenshots of the owner's client, taken on 2026-12-28 (§ "Live 1" below). They
stay on the owner's machine, in `%USERPROFILE%/expedition-helper-shots`, and are
never committed. What they hold is written down in
`apps/expedition-helper/crates/eh-watch/tests/shots.txt`: the boxes of the
panel, the list, every row and the tooltip, and the rows' text.

### How it was read, and how to repeat it

- **The figures** come from the PNGs' pixels, read by a throwaway script. An
  edge is where the mean brightness of the pixel lines or columns steps; a
  line's brightness is its median between x 74 and 720. Brightness is
  0.299 red + 0.587 green + 0.114 blue, from 0 to 255.
- **Units**: pixels of a client 1440 high, from the left edge of the game's
  picture and the top of the client, unless a size is named. A box is
  left-right, top-bottom, the end not included.
- **The tests repeat the figures the app uses.** With the folder named they
  read every shot with Windows' OCR and compare places (within 2 pixels) and
  texts. They fail when a listed shot is missing or a PNG there is not listed:

  ```
  EH_SHOTS="$USERPROFILE/expedition-helper-shots" cargo test \
    --manifest-path apps/expedition-helper/Cargo.toml --locked -p eh-watch -- --include-ignored
  ```

  `ocr_reads_the_rows_control` is the positive control: the OCR reads the rows of
  each open shot in the whole client, with none of our code finding them. The
  tests that want no list first read one from a shot that has it.
  `tests/drawn.rs` needs no screenshot: it draws lists at sizes and scroll
  positions that the shots do not have.

### Sizes, scale and the black bars

- **Sizes seen** (measured): 2560x1440 (12 shots), 1920x1080 in a window, and
  3440x1417, a maximised window with a title bar on a 3440x1440 monitor.
- **The client's height sets every length** (measured at the three sizes): the
  boxes at 1080 and 1417 are those at 1440 times the height over 1440, within 3
  pixels at the panel's uneven edge and 1 at the rows.
- **The panel hangs on the left edge of the game's picture, not of the client.**
  At 3440x1417 the game leaves 20 columns black at each side, 0-19 and
  3420-3439 (measured: no pixel in them brighter than 0). The picture is then
  3400 wide, and the panel starts behind the left bar.
- **When there are bars is not established.** 3400 is 2.4 times 1417 (3400.8),
  so a picture that is at most 2.4 times as wide as high would explain it. So
  would a widest picture of 3400 pixels, and one size cannot tell the two apart:
  at 3440x1440 the first has no bars and the second does. The reader goes by the
  first, and checks it on the pixels each time it is used: the small check reads
  as open only when the panel is no more than 3 or 4 pixels to the side of its
  place (measured by moving the area over a shot), and a row counts only with both
  its ends in place. If the rule is wrong for a size, the list reads as closed
  there and no label shows. No label can stand in a wrong place because of it.

### The panel

- **Art** (measured): the same in every list. In the box x 450-700, y 82-186, the
  short and the long list differ in 10 of 26,000 pixels, by 1.
- **Edges** (measured, few-rows against tome, whose worlds behind the panel
  differ): from the client's left edge to an uneven right edge at x 784-793;
  the top at y 44-49, uneven too; the bottom at 1038-1039. The app takes x 794
  as the right edge.
- **Title**: handwritten, and the OCR does not read it (measured: `few-rows`
  gave a jumble; no list shot tried gave the words). So its text is no test for an
  open list.
- The game showed `GAME PAUSED` in every shot of an open list (measured).

### Rows

- **Where** (measured): rows are drawn between y 198 and 918, half the client's
  height, and cut off there. In a list at its start the first row's top is at
  203; in a list at its end the last row's bottom is at 912.
- **Two heights were seen** (measured):

  | | Reward | Height | Next row | Runes in the rows seen | Their rewards' widths |
  |---|---|---|---|---|---|
  | Low | beside the runes | 52 | 63 on | 3 to 5 | 148 to 203 |
  | High | on a line below them | 97 | 108 on | 6 to 9 | 183 to 361 |

  Both reach from x 68 to about 723. At 1080 a low row is 39 high and the next 47
  on. The widths are of the 20 different rows, from the first to the last pixel
  darker than about half the paper, and hold to 2 pixels.
- **What makes a row high is not established.** The rows seen fit at least two
  rules, and the screenshots cannot tell them apart:
  - *The number of runes alone*: five or fewer low, six or more high.
  - *The room beside the runes*: from the last tile to x 715 the low rows have at
    least 182 pixels more than their reward is wide, and the high ones at most 126
    more (measured). So a rule that wants some width between those two to spare
    explains every row as well. By it a row with five runes, which leave 378,
    would be high once its reward is wider than a limit somewhere from 196 to 252.

  No row with five runes or fewer had a reward wider than 203. One that has may be
  low, high or of a third height.
- **Runes** (measured): square tiles 45 wide, the first at x 76-121, each next one
  54 on, from 3 to 47 below the row's top. So the last 4 lines of a low row are
  border and nothing else.
- **Reward** (measured): dark text, right-aligned, ending at about x 715.
- **Brightness** (measured): a row's paper is 128 and more in the median of its
  lines, but for single dark ones: the upper edge of the runes' tiles, the seam in
  the middle of a high row (one or two lines, 47 and 52 below its top, as dark as
  39) and, at 1080, the row's own edge (121). In the Tome's cut seventh row seven
  lines around the seam are at 116-127. The parchment beside the rows
  reaches 115, on the line under the view's upper edge; the single line at a
  row's border is up to 119. The gap between two rows is 9 lines or more. A row's
  ends are 40 or more brighter than the parchment beside them.

### Whole or cut

A row is **whole** when it lacks no more than its lower or upper border. In
`many-rows-top`, `windowed` and `ultrawide` the eighth row is cut off by the
view's edge 3 lines before its end (measured: 49 of 52, 36 of 39 and 48 of 51);
its runes and its text are complete, and the app takes it as whole. The
operator's `.txt` files are stricter and call it cut.

A cut row has to be told by its box, never by its text: one cut through its
letters read as `lx Ex ansive Allo` (measured), close enough to a name to be
mistaken for one. And because half of a high row is about as high as a low one,
the height alone is not enough at the view's edges. There the reader looks at the
runes as well:

- **At the top** a low row must have a tile at its left end. The lower half of a
  high row holds the reward and no tile (measured, every high row seen), so this
  check does not depend on how many runes a row has.
- **At the bottom** a low row must have no sixth tile. This one goes by the number
  of runes, so it rests on the first of the two rules above, which is **not
  established**. It is right for every row seen. If a row with five runes or fewer
  can be high, then one that the view's lower edge cuts near its middle passes as a
  whole low row. Its reward is out of sight and there is no text where the reader
  looks for it, so the app would report a row it could not read instead of a cut
  one (from the reader's code; no such row was seen).

A check at the bottom that needs no count is possible: a low row has its reward at
the right end of the runes' line, and a high row has nothing there. Right of the
last tile the darkest pixel on that line is 0.65 of the paper's brightness or more
in all 11 whole high rows and in the Tome's cut one, and close to 0 in all 9 low
rows (measured at 2560x1440).

### Scrollbar

- It shows only on a list that does not fit (measured: none with 7 low rows, one
  with 14 rows).
- **Track** (measured): x 736-748. The **thumb** is a flat dark bar, x 739-746
  inside its border, brightness 52-74 where the track has 90-141.
- **Thumb's place** (measured): y 213-652 with the long list at its start, about
  325-770 in the middle, 464-904 at its end. In the Tome's far longer list it is
  42 high.
- So a thumb away from an end means hidden rows at that end. The app calls an end
  reached only when the outermost row agrees, since a panel still being drawn may
  not have its scrollbar yet (that it can be missing for a moment is not
  established; the rule costs nothing).

### The row under the mouse, and its tooltip

- Its border is lit and 2 pixels wider on each side; its paper changes by 25 at
  most; its runes and its text do not change, and nor does anything else in the
  list (measured, `hovered` against `many-rows-bottom`, the same scroll position).
- For comparison, a `2` put in place of a `1` in one quantity changes 134 pixels by
  more than 40 (measured on a shot edited for it; 75 with the shot scaled to 1080).
- Its tooltip covered x 774-1866, y 647-874 for a row at y 734-786 (measured, one
  row): it starts at the panel's right edge, above the row, and lies over the
  place of the labels of several rows.

### Telling the open list from everything else

The app looks at one area, x 388-768, y 82-162 (0.8 % of the client), and compares
the mean colour and the spread of seven patches in it with those of the open list:
five in the dark band above the parchment, one in the parchment, one across the
panel's right edge. All seven have to match, each mean within 7. Measured, in
steps of 0-255, the greatest difference of a patch's mean in blue, green or red:

| Shot | The five in the band | Parchment | Right edge | Patches that match |
|---|---|---|---|---|
| The seven open lists | 0.0-1.0 | 0.0-0.6 | 0.0-0.5 | 7 |
| `tome` | 14-31 | 0.0 | 0.0 | 2 |
| `closed`, `after-choice` | 38-45 | 79-80 | 61 | 0 |
| `stash` | 3-160 | 54 | 77 | 0 |
| `character` | 3-130 | 104 | 105 | 0 |
| `options` | 3-156 | 80 | 107 | 0 |
| `inventory` | 4-54 | 94 | 95 | 0 |

The hideout's **Runeshape Tome** is drawn on the same panel: the title `Currency`,
five tabs in the band above the parchment, a search box below the list, a
scrollbar and rows of the same two heights. Only its tabs tell it from a Remnant's
list, which is why five of the patches lie there. Its other four tabs were not
photographed.

### OCR

Windows' OCR (en-US), at twice the size, as `qt-capture` runs it.

- Every whole row's name read right in all seven open shots and in the Tome, at all
  three sizes, in the whole client and through the reader (measured).
- `1x` reads as `lx` every time; `2x` and `3x` read as they are (measured).
- The list's area read as it is also gave stray marks from the panel's uneven edge
  (`(4`, `.4`), and a row cut through its letters moved the boxes of other lines
  (measured). So the reader blanks everything but the names of the whole rows
  before it asks the OCR, once per read.
- **Other heights, on resampled shots only** (measured, but the game draws its text
  anew at each size, so this is no measurement of the game): at 1200, 1600 and
  2160 every row read; at 1000 and 900 every name did; at 720 and 768 a row or two
  lost its `1x` or read it as `tx`, which the app reports as a row it could not
  read. The rows' boxes came out right at 720, 900, 1200 and 2160. Heights below
  1080 are not established in the game.

### The margins of the reader's limits

Each is a brightness from 0 to 255 or a length at 1440, and each was moved, or its
rule switched off, to see the tests fail (measured).

- **A row's line** is one of 118 and more. With any limit from 114 to 122 every
  shot reads right. At 113 the parchment below the short list counts as a row's;
  at 123 the Tome's cut row falls apart in a resampled shot, at 124 in the shot
  itself.
- **A seam of up to 3 dark lines** does not split a row. Without it high rows fall
  apart.
- **A row at the view's edge may lack 4 lines**; with 9, cut rows pass as whole.
- **The runes at the view's edges**: without either check half a high row passes as
  a low one.
- **A changed pixel** differs by more than 40, and up to 12 of them are ignored.
  With a limit of 10 the row under the mouse is another list.
- **What a look costs** (measured on the owner's machine, optimised test build,
  without the screen copy and the OCR): the small check 13 µs, a comparison of two
  list pictures 2.6 ms, finding the rows 1.7 ms.

### Names in the client

Static reading: client strings in the owner's local extraction, files dated
2026-12-13. The panel is named `Runeshape Combinations`; its other captions (the
prompt, the button, the Tome link, the search box and the undiscovered-recipe
notice) are not used by the reader and are not copied here. A row's reward follows
one of four templates: `{0}x {1}`, `Skill: {0}`, `Support: {0}`,
`Skill Level {0}: {1}`. Only the first was seen on screen.

### Not established

- When the game draws black bars (above); 3440x1440 without a title bar.
- Clients narrower than 16:9, where the app does not look at all, and clients
  lower than 1080. Below 720 it does not look either.
- A UI brightness other than the owner's (+0.0), and HDR. The small check goes by
  colour, so another setting may read as closed.
- The Tome's other tabs, and any other panel on the same parchment.
- What makes a row high: the number of runes alone, or also the room its reward
  needs (§ "Rows"). The reader's check at the view's lower edge goes by the number
  (§ "Whole or cut"). A screenshot of a row with five runes and a reward wider
  than 252 would tell the two apart; fewer runes leave more room and need a wider
  one.
- A quantity of two digits, a gem, unique or quest row, a list with one row, a row
  with five runes or fewer and a reward wider than 203, a row with fewer than three
  runes or more than nine.
- A high row under the mouse, and a list that changes while it is open.
- Client languages other than English.

## Live sessions

### Live 1

2026-12-28, the owner's client, no debugger and nothing sent to the game. The
owner took the screenshots; the operator cut each to the game's client and wrote
down its rows before any OCR ran, except the control. All eleven checks passed.

- **Control**: Windows' OCR read all seven names of the short list. The owner
  confirmed the transcriptions of the short and the long list.
- **Shots**: a list of 7 rows; a list of 14 at its start, middle and end; a row
  under the mouse with its tooltip; the long list again at 1920x1080 and at
  3440x1417; the Tome; and six without a list (closed, after a choice, stash,
  character, options, inventory).
- **Choosing a combination closes the list.** Opened again it shows "no visible
  change" (the owner). The shots taken after it show the same first eight rows;
  the later ones were not captured again.
- **Beside the panel** the game draws parts of its world: a Remnant's own bar of
  runes and its button can lie right of the panel, at 1080 across the place of the
  second row's label (measured, one shot).
- **Not captured**: 3440x1440 without a title bar. The window on the wide monitor
  was maximised with a title bar, so its client was 1417 high.
