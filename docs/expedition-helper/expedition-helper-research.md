# Expedition Helper: research

What was measured about the game for the Expedition Helper, how each figure was
read, and what is still open. The facts any mod can use are copied into
[`../RUNTIME_DATA_MODELS.md`](../RUNTIME_DATA_MODELS.md)
§ "Runeshape combinations panel (on screen)".

Labels: **measured** (read off the pixels of the owner's screenshots, printed by
a test or a tool named beside it, or written in the app's log), **static
reading** (read in the game's files, never watched in the game) and **not
established**.

The reader built on this is the crate
`apps/expedition-helper/crates/eh-watch`. Its numbers stand in `src/layout.rs`,
`src/check.rs`, `src/rows.rs` and `src/marks.rs`, each beside the figure it rests on.

## The Runeshape Combinations panel

The list of combinations that an Expedition Remnant opens. The evidence is 14
screenshots of the owner's client, taken on 2026-12-28 (§ "Live 1" below). They
stay on the owner's machine, in `%USERPROFILE%/expedition-helper-shots`, and are
never committed. What they hold is written down in
`apps/expedition-helper/crates/eh-watch/tests/shots.txt`: the boxes of the
panel, the list, every row and the tooltip, and the rows' text.

Seven more were taken on 2026-12-29 with the app running (§ "Live 2"). A figure
from them says so. They stay on the owner's machine too, and those figures come from
throwaway scripts that follow the same rules, those of the tiles and the ink from the
reader's own code run over the shots. No figure here comes from the one screenshot of
§ "Live 3".

Four of those seven and three that the owner took on 2026-12-30 joined the folder on that
day, for the runes: rows of two runes, gems, a list with one gold frame in eleven rows,
gold and blue on one tile, and two gold frames in a row. The tests read them since, so they
have 14 shots of an open list, with 108 whole rows, and the Tome with 6. The app's own
labels stand beside the panel in some of them, outside of what the reader copies.

One more of 2026-12-30, 2560x1440, is in the subfolder `later`, as `uncut-gem.png`: a list of
five rows with an `Uncut Skill Gem` that has no quantity. It is not in `shots.txt` and in none
of the figures below; the test `the_row_without_a_quantity_reads_in_the_session_shot` has its
rows, their marks and their runes.

A second one of that day, 2560x1440 too, is beside it as `gem-level-unread.png`: a list of
eleven whole rows and a cut one, in which `Skill Level 20: Verisium Manifestations` did not
read in the app. It is the game's screen out of a screenshot of § "Live 5", pixel for pixel. A
figure from it says so. The test
`the_rows_beside_the_last_tile_read_in_the_session_shot` has its rows, their marks and their
runes.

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
  3440x1417, a maximised window with a title bar on a 3440x1440 monitor. In
  Live 2 also 3440x1440 without a title bar (one shot).
- **The client's height sets every length** (measured at the three sizes): the
  boxes at 1080 and 1417 are those at 1440 times the height over 1440, within 3
  pixels at the panel's uneven edge and 1 at the rows.
- **The panel hangs on the left edge of the game's picture, not of the client.**
  At 3440x1417 the game leaves 20 columns black at each side, 0-19 and
  3420-3439 (measured: no pixel in them brighter than 0). The picture is then
  3400 wide, and the panel starts behind the left bar.
- **At 3440x1440 there are none** (measured, Live 2, one shot): every one of the
  20 columns at each side has bright pixels, and the panel starts at the client's
  left edge.
- **When there are bars is not established.** 3400 is 2.4 times 1417 (3400.8),
  so a picture that is at most 2.4 times as wide as high explains both sizes:
  3440 is less than 2.4 times 1440. A widest picture of 3400 pixels is ruled out,
  since it would have bars at 3440x1440 as well. But two sizes are no rule, and
  no wider one was seen. The reader goes by the 2.4, and checks it on the pixels
  each time it is used: the small check reads as open only when the panel is no
  more than 3 or 4 pixels to the side of its place (measured by moving the area
  over a shot), and a row counts only with both its ends in place. If the rule is
  wrong for a size, the list reads as closed there and no label shows. No label
  can stand in a wrong place because of it.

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
- The game showed `GAME PAUSED` in every shot of an open list (measured, both
  sessions). Where the words stand (measured on 2026-12-30, by the colour of the
  letters): at 1920 × 1080 (`windowed`) x 841 to 1079, y 142 to 167; at 2560 × 1440
  x 1123 to 1437, y 189 to 222, the same in `few-rows`, `many-rows-top` and
  `carried-one`. At 1440 the first row's middle is at y 229.

### Rows

- **Where** (measured): rows are drawn between y 198 and 918, half the client's
  height, and cut off there. In a list at its start the first row's top is at
  203; in a list at its end the last row's bottom is at 912.
- **Two heights were seen** (measured, both sessions):

  | | Reward | Height | Next row | Runes in the rows seen | Their rewards' widths |
  |---|---|---|---|---|---|
  | Low | beside the runes | 52 | 63 on | 2 to 5 | 146 to 338 |
  | High | on a line below them | 97 | 108 on | 6 to 9 | 183 to 435 |

  Both reach from x 68 to about 723. At 1080 a low row is 39 high and the next 47
  on. The widths are of 45 different rows, 20 of Live 1 and 25 of Live 2, from the
  first to the last pixel darker than about half the paper, and hold to 2 pixels.
- **What makes a row high**: one rule fits every row seen, and that it is the
  game's is not established.
  - *The number of runes* fits all 45 rows: five or fewer low, six or more high.
  - *The room beside the runes*, the other rule that the shots of Live 1 allowed,
    does not (measured, Live 2). `1x Saqawal's Rune of Memory` has five runes, which
    leave 378 pixels to x 715, and a reward 333 wide. It is low with 45 to spare,
    where a high row of Live 1 had 126.
- **A long reward after five runes stays beside them, in smaller letters** (measured
  on three rows of `gem-level-unread.png`, which are not among the 45). The last tile
  ends at x 337. `Skill Level 20: Verisium Manifestations`, `Skill Level 20: Powered by
  Verisium` and `Skill Level 20: Remnants of Kalguur` start at 340, 340 and 343 and are
  374, 374 and 372 wide. Their letters are 18 high and the word `Skill` is 36, 40 and 40
  wide; in the two shorter skill gems below them it is 19 and 42. All three rows are low.
  - **Not seen**: a reward that has no room beside fewer than five runes; the widest seen
    was 338 after three. Nor one so long that these smaller letters would not do. Such a
    row may be low, high or of a third height, so the reader does not take the number of
    runes for the game's rule.
- **Runes** (measured): square tiles 45 wide, the first at x 76-121, each next one
  54 on, from 3 to 47 below the row's top. So the last 4 lines of a low row are
  border and nothing else.
- **Reward** (measured): dark text, right-aligned, ending at about x 715. So were
  alloys and orbs in Live 1, and runes, skill gems, support gems and
  `Verisium Pile` in Live 2. No unique's or quest item's row was photographed.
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
- **At the bottom** a low row must have its reward on the line of its runes. A high
  row has it below that line and nothing at the line's right end, so this check
  does not depend on the number of runes either. The reader looks at x 640-716
  (`REWARD_END` in `rows.rs`), from 8 to 44 below the row's top. A pixel there is
  ink when it is darker than half the area's mean brightness (`INK`), and a low
  row needs ink in 3 % of the area (`INK_SHARE`).
- **A sixth tile** still counts against a low row at the bottom, beside that check.
  No low row with six runes was seen. If the game has one, it counts as cut there.

Measured with the reader's own code, at the three sizes of Live 1:

| | Ink in that area | Its darkest pixel, of the area's mean |
|---|---|---|
| Low rows, whole | 10.0 to 11.1 % | 0 |
| High rows, whole, all of six runes and more | none | 0.57 and more |

With those shots scaled to heights from 720 to 2160 the low rows have 9.5 to 12.0 %.
In the shots of Live 2 at 2560x1440 the 19 whole low rows, with runes, gems and
`Verisium Pile` among them, have 10.2 to 12.1 % and the six high ones none.

Two limits, both on the cautious side: a row that is whole can count as cut, and
then gets no label until it is scrolled further in.

- **The ink is measured on dark text**, the only kind seen. A complete low row
  whose reward is drawn lighter or in a colour may have too little of it, and would
  count as cut at the lower edge.
- **The first tile is not always told** (measured, with the low rows of the shots at
  1440 moved to the view's upper edge, where they lack 0 to 4 lines). The `1x Swift
  Alloy` of `many-rows-top` counts as cut there when it lacks 2 to 4. `1x Rune of
  Renown` counted as cut at all five places while the reader took the mean brightness
  right of a tile for the paper: the right side of its first tile was dark enough on 30
  of 36 lines, where nine in ten are wanted. With the upper quartile in its place
  (§ "OCR") it counts as whole. Every other row did both ways. Away from that edge the
  check has no say in whether a row is whole.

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
  place of the labels of several rows. A second one, in Live 2, covered about
  x 775-1368, y 709-1045 for a row at y 851-903: the same place, and about half as
  wide.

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
scrollbar and rows of the high kind; no low row was seen in the one tab
photographed. Only its tabs tell it from a Remnant's list, which is why five of the
patches lie there. Its other four tabs were not photographed.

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

**The first letter beside the last tile.** On 2026-12-30 the owner found `Skill Level 20:
Verisium Manifestations` unread in the app until he scrolled (§ "Live 5"); the picture is
`gem-level-unread.png`. Measured on it with the reader, Windows' OCR and the reward table:

- **The cause.** The reader started a name's place 7 px right of the last tile, at x 344
  after five runes. The long rewards start at 340 and 343 (§ "Rows"), so it cut 4 px off
  the first letter in two rows and 1 px in the third. No tile reached into the text.
- **What came of it.** The first row read as `5kill Level 20: ...`, and a word with a digit
  has to match exactly, so the row was refused. The second lost its `S` and was still near
  enough to its name. The third read whole.
- **Why a scroll could clear it.** What the OCR makes of half a letter goes by the row's
  height in the picture. Moved up by 0 to 69 px, that row read at 17 of the 70 places and
  not at the other 53. How far one step of the game's list scrolls was not measured.
- **Version 1.0.0 has the same error**: its reader gave the same text and the same 17 places.
- **The place starts 4 px right of the tile now.** The three rows at 64 heights each, 192
  readings at each size, those at 1080 and 1200 on the shot resampled:

  | Start, right of the tile | 1440 | 1080 | 1200 | What else |
  |---|---|---|---|---|
  | 1 to 3 | all read | all read | all read | a gold frame's band and dark line stand there |
  | 4 | all read | all read | all read | clear of the frame at 1440, 1417 and 1080 |
  | 5, 6 | all read | all read | all read | 5 lost the `3x` of a quantity at 1080 |
  | 7, as it was | 48 unread | 112 unread | all read | a `3x` read as `Bx` |

  Rows with a `1x` or a `3x`, moved left to start at 340, read right with 4 at all 32
  heights tried at 1440 and 1080. No start gave a wrong reward or quantity. At the shots'
  own sizes no other row reads otherwise than before.
- **The letter could hide the tile too.** To find a tile the reader compares its sides with
  the paper 3 to 7 px right of it, where such a letter stands. It took that strip's mean, which
  the letter darkens; a tile missed that way goes to the OCR with the name. It takes the upper
  quartile now. Measured on the 14 shots, **with letters of `gem-level-unread.png` put beside
  the last tile of their low rows**, not as the game drew them there; at 1080 and 1200 the
  shots are resampled as well. Rows whose name's place started a tile or more too far left:

  | Letter put in | Height | Rows | With the mean | With the quartile |
  |---|---|---|---|---|
  | `S` | the shots' own | 76 | 2 | 0 |
  | `S` | 1080 | 70 | 30 | 2 |
  | `S` | 1200 | 70 | 15 | 0 |
  | `1` | the shots' own | 76 | 3 | 0 |
  | `1` | 1080 | 70 | 49 | 0 |
  | `1` | 1200 | 70 | 10 | 0 |

  With the whole text of the three rows put on the rows of five runes, 72 of 72 read both ways
  at the shots' own sizes, and 57 of 60 with the mean and 60 of 60 with the quartile at 1080
  and at 1200; none read as another reward.
- **Not seen**: such a row with the gold frame on its last tile, where the frame stands
  where the letter begins.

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
- **The runes and the reward at the view's edges**: without the check at the top,
  or without both at the bottom, half a high row passes as a low one. Without the
  sixth tile alone every test still passes.
- **The reward's ink** (`INK_SHARE` 0.03, `INK` 0.5). With no ink asked for, half of
  a drawn high row with few runes passes as a low one. Every test passes with a
  share from 0.0001 to 0.08; at 0.09 a test fails on drawn low rows, and at 0.11
  eight more fail on the shots. Every test passes with `INK` from 0.15 to 0.75; at 0.05
  drawn and resampled rows fail.
- **A changed pixel** differs by more than 40, and up to 12 of them are ignored.
  With a limit of 10 the row under the mouse is another list.
- **What a look costs** (measured on the owner's machine, optimised test build,
  without the screen copy and the OCR): the small check 13 µs, a comparison of two
  list pictures 2.6 ms, finding the rows 1.7 ms. Measured again on 2026-12-30, the reader
  as it was before the runes and as it is now, in one throwaway program with that
  optimisation, over four lists of 7 to 12 rows at 2560x1440, the median of 200 calls, twice:

  | | Before the runes | With them |
  |---|---|---|
  | The small check | 11 µs | 11 µs |
  | Two pictures compared, alike but not byte for byte | 2.4 to 2.5 ms | 2.7 to 2.9 ms; 3.8 once |
  | A list read, without the OCR | 1.5 to 1.6 ms | 3.7 to 7.5 ms, more with more tiles |

  Naming the runes and the running app were not timed. Since then a picture that is not the
  same is compared once more without the marks, to tell whether its rows are.

  Timed once more that day in the same way, on six lists of 7 to 12 rows, with the reader
  right before the first letter's fix (§ "OCR") and with it, twice each. A read took 3.9 to
  8.3 ms before and 4.0 to 8.2 with it, a comparison 2.9 to 3.4 and 2.8 to 3.3, and the
  second comparison, without the marks, 2.5 to 3.0 and 2.4 to 2.9. So no cost of the fix
  shows in these figures. They reach a little higher than the table's, also for the reader
  before the fix. The lists were others, six against four; whether that is all of it is not
  established.

### The marks on the runes

In a Remnant's list some tiles have a **gold frame** and some **blue corners**. What they
mean is the owner's word and the guides': gold, the rune is passed on to monsters unearthed
later; blue, it is the Remnant's fixed one. How far a rune is passed on, the game says
itself. That rests on two observations and what joins them (§ "Live 4"):

1. With the list closed and the mouse on the lit rune in slot 2 of the Remnant's own bar, the
   game's text said that the modifier in this slot is added to all monsters unearthed after
   this Remnant (one screenshot).
2. In that Remnant's list, slot 2 of every row had the gold frame and the blue corners.
3. That both are the same slot is an inference, from its number and its glyph, `Fire` in both.

The text does not say which of the two marks means that, and the effect was not watched. Three
guides agree with it, and aoeah.com says the next Remnant only.

**What they look like** (measured on the pixels, 2026-12-30):

- *Gold frame*: a band of about 4 pixels just outside of the tile, with three spikes on top
  that rise above the row's box. The tile's own edge stays as it was inside of it.
- *Blue corners*: the tile's own edge, 2 pixels wide, is blue instead of red-brown, with a
  small square in each corner. All of it is inside the tile.
- So the two lie on different pixels, and a tile with both shows each of them whole. Nor does
  a frame reach the next tile: tiles stand 54 apart and are 45 wide.
- The colour of a glyph (black, purple, yellow, grey) says nothing of either mark: gold was
  seen around black and purple ones.

**How the reader tells them** (`marks.rs`): for each slot, over the lines between the tile's
corners, the share of lines that have a gold pixel in the 5 columns left of the tile and in
the 4 right of it, and a blue one at its left and at its right edge. Gold is red over blue by
more than 50, green over blue by more than 35, and red over 140; blue is blue over red by more
than 10. Top and bottom are left out: the view cuts the frame's bottom in a last row, and the
light under the mouse touches both. A mark is there when both sides have 0.6 or more, missing
when neither has more than 0.18, and **unsure** in between.

**The margins**, by the reader's own code over the 114 whole rows, ten slots a row
(`every_mark_in_the_shots_is_where_the_list_file_says` prints them):

| | With it, the weaker side at the lowest | Without it, the stronger side at the highest |
|---|---|---|
| Gold frame: 109 tiles, 1,031 other slots | 0.92 | 0.12 |
| Blue corners: 108 tiles, 1,032 other slots | 1.00 | 0.00 |
| A tile at all: 546, 594 empty slots | 1.00 | 0.00 |

No mark and no pair of tiles was unsure. That includes both rows under the mouse, the 14
tiles with both marks, 11 rows with two gold frames and ten rows with none. A throwaway script,
written before the reader, had looked at eleven slots a row. It found the same 0.92 for gold
and, taking the weaker side, 0.00 in each of its 1,145 slots without gold; blue was as clear.

- **The limits can move.** Beside each in `marks.rs` stands what happens. With 70 and 45 for
  gold the frames keep 0.78; with 45 and 30 one side alone of a slot without a frame reaches
  0.44, and with 40 and 25 bare paper passes. Blue holds from 5 to 20.
- **Other heights, on resampled shots only** (`resampled_marks_fade_and_never_appear`; no
  measurement of the game): at 900, 1200 and 2160 no mark was unsure, gold 0.80 or more and
  blue 0.90 or more. At 720 gold has 0.69 or more and blue 0.25, and 40 marks were unsure.
  Without a mark no side has more than 0.12 at any of them: marks fade and none appears.
- **In every one of the 14 screenshots**, which show 7 different lists, the fixed tile stood
  in one slot in all whole rows, with the same glyph, and the gold frame in the same slot or
  slots of every row long enough to have them. That the game keeps to this in rows out of view
  is not established.
- **The Tome** has neither mark (one tab, one shot).

### How a rune gets its name

**From a table: reward and quantity give the runes in order, and the marked slot picks
one.** The table is `combinations.json`, from poe2db's page as cached on 2026-12-28. So the
names are a **static reading** of poe2db. That the game calls a glyph so is **measured** for
one of the 34, `Fire` (§ "Live 4"), and not established for the others.

- **No ambiguity** (measured on that page): 324 combinations have 324 different pairs of
  reward and quantity. A row worded without a quantity names its combination when its
  reward has just one.
- **The table fits the pictures** (measured, `the_table_agrees_with_every_glyph_in_the_shots`):
  all 108 whole rows read, and their 109 gold tiles got a name. Until the app read
  rewards without a price id from their name alone, two rows of `Verisium Pile` were left out.
  In each picture two tiles with one name look alike and two with different
  names do not, over 500 tiles and 33 of the 34 names. The 34th, `Bait`, is in one combination
  alone, that of `Krillson's Bay Key`, which was not photographed.
- **How alike** (the same test run, inner part of a tile, grey, best of shifts by one pixel):
  pairs that count as alike correlate at 0.817 or more within one picture, and the others at
  0.547 or less. The limits are 0.70 and 0.62, and between them the answer is unsure.
  Resampled to 720 to 2160: 0.741 and 0.585.

**A patch can change a combination, and then the app must refuse.** Four checks, none of
which needs a stored picture (`eh-core`'s `runes.rs`):

1. The row has as many tiles as its combination has runes.
2. Every row has exactly one fixed tile, in one slot, and the table has one rune there for
   all of them. If not, no rune of the list is named.
3. No tile of the picture contradicts the name of the carried one: by looking like it under
   another name, or unlike it under the same one.
4. The row has a gold frame in every slot where another row has one, as far as it is long
   enough.

**What that catches** (measured 2026-12-30, a throwaway program over the reader, the app's
table and its rules). In the table one carried rune at a time was given each of the 33 wrong
names, and the row was read again. That was before `Verisium Pile` read, so the figures leave
out its row in `carried-two` and in `gems-bottom`; they were not measured again:

| List | Rows that read | Refused |
|---|---|---|
| `carried-fixed`, the carried rune is the fixed one | 3 | 99 of 99 |
| `many-rows-top`, `windowed`, `ultrawide` | 8 each | 94 % |
| `carried-two` | 10 | 92 % |
| `many-rows-middle` | 8 | 91 % |
| `gems-top`, `gems-hovered` | 7 each | 90 % |
| `many-rows-bottom`, `hovered` | 10 each | 83 % |
| `few-rows` | 7 | 74 % |
| `runes-short`, rows of four runes and of two | 7 | 57 % |
| `gems-bottom`, one carried rune in the list | 10 | 15 of 33 |
| `carried-one` | 3 | 30 of 99 |
| all | | 3,000 of 3,531, 85 % |

The rest got the wrong name: **the checks see a contradiction, and a rune that no other tile of
the list shows contradicts nothing.** The fewer tiles a list has, the less there is to
contradict. As a control, the test above also gives two rows of a list each other's names: seen 156
times, and not seen the 6 times that no third row could tell. So a changed combination of the
same length, with the same fixed rune and a new rune that nothing in view speaks against, is
named wrongly. For a maintainer the signs are the reasons of checks 1 to 3 in the log.

### How long a refusal lasts

The checks above look at one picture; the app remembers a list over many (`eh-core`'s
`memory.rs`). These are the app's rules, chosen and held by tests, not something seen in
the game:

- **What counts.** A picture contradicts the table when a row has another number of tiles,
  a glyph speaks against a name, a gold frame is missing where another row has one, or the
  fixed tiles or their runes disagree. A row, a mark or a tile that was not seen or is
  unsure, a reward without a combination, and a list with no row to name the fixed rune by
  contradict nothing: a name given before stays.
- **What goes.** A contradiction about a row takes that row's name; one about the fixed
  tiles takes every name in the list, with the rows out of view and those seen later.
- **Any read can refuse**, also one that was not seen twice. While a list is scrolled a view
  is often read once, and a contradiction seen only there would be lost.
- **It stays**, and names in later reads are not taken. Otherwise scrolling the contradicting
  row out of view would bring the wrong name back.
- **What lifts it**: one read whose runes settled (seen twice alike), that shows every row
  remembered, reads each one that ever read, names runes, and contradicts nothing itself. A
  row's own refusal goes only when that read names the row. The runes settle on their own, and
  not with the rewards: those can have settled, and the value labels be up, while the refusal
  stands. A half drawn first look is put right by this, as nothing is remembered yet beyond its
  rows.
- **It ends with the memory of the list**: the panel closed, another window in front, two
  seconds without a look, a jump with fewer than two rows in common, or a list that showed
  no scrollbar at first and then does.
- **Runes that differ are no contradiction with the table.** When a row in view passes on
  other runes than remembered of it, all remembered names go as if not seen, and the newer ones
  stand. Refusals stay, and so do the rows and their rewards.

**Not measured:**

- What this adds to the 85 % above. That share was measured on single pictures; over a
  scrolled list more views are compared, each within itself, and two rows never in view
  together are not compared at all.
- Whether a look can meet a half drawn panel or list. If one does and the list is scrolled
  before its runes settled, the refusal stays until the list is opened again.
- How often a contradiction shows in the game at all. In the 14 screenshots, of 7 different
  lists, there was none: every row that read got its name.

### Names in the client

Static reading: client strings in the owner's local extraction, files dated
2026-12-13. The panel is named `Runeshape Combinations`; its other captions (the
prompt, the button, the Tome link, the search box and the undiscovered-recipe
notice) are not used by the reader and are not copied here. A row's reward follows
one of four templates: `{0}x {1}`, `Skill: {0}`, `Support: {0}`,
`Skill Level {0}: {1}`. All four were seen on screen (measured; the last three in
Live 2, with the level 20). `Verisium Pile` stands there as its name alone, without
a quantity (measured, Live 2). So does `Uncut Skill Gem` (measured on 2026-12-30, one
screenshot), while `1x Uncut Skill Gem (Level 19)` in the same list has one. The two other
uncut gems without a level read without a quantity too, by the app's log alone (§ "Live 5");
they are on no screenshot.

### Not established

- When the game draws black bars, beyond the two wide sizes seen (above).
- Clients narrower than 16:9, where the app does not look at all, and clients
  lower than 1080. Below 720 it does not look either.
- A UI brightness other than the owner's (+0.0), and HDR. The small check goes by
  colour, so another setting may read as closed.
- The Tome's other tabs, and any other panel on the same parchment.
- What a row looks like whose reward has no room beside fewer than five runes, or is
  longer still than the three seen after five (§ "Rows"), and one of those three with the
  gold frame on its last tile (§ "OCR"). The reader's checks at the view's edges do not go
  by the number of runes, but for the sixth tile at the lower one (§ "Whole or cut").
- What a Remnant's list looks like in which no row has a gold frame, and whether there is one.
  None is among the 14 screenshots or in the lists written down from the live sessions.
- Whether every reward is drawn in dark text. The check at the lower edge wants it
  (§ "Whole or cut").
- A quantity of two digits, a quest row, a list with one row, a row with one rune or
  with more than nine. Rows of uniques read in Live 2, by the app's log; what they
  look like was not photographed.
- Whether the game calls the runes other than Fire what poe2db calls them, whether a rune
  passed on does reach every later monster, as the game's text says, and whether the marks stand
  in the same slots in rows out of view (§ "The marks on the runes").
- A row with three gold frames or more, and the marks at heights below 1080 in the game.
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
  was maximised with a title bar, so its client was 1417 high. Live 2 has it.

### Live 2

2026-12-29, the built app, version 1.0.0, over the owner's client for an hour. No
debugger on the game and nothing sent to it. The owner opened the lists, changed
the display settings and took seven screenshots; the operator read the app's log,
and its CPU time from outside. All sixteen checks passed and none was left out.
The game's settings file was neither backed up nor touched, at the owner's wish.

- **Control**: the log line of the first list names seven rewards, the seven in its
  screenshot.
- **Values**: in that list each label is the log's price times the quantity on
  screen, `Highest known` stands on the dearest, 89 Exalted, and the row without a
  price says why. Every priced row photographed was `1x`; `2x` and `3x` rows are in
  the log alone. The values were compared with the app's own prices, and the owner
  did not confirm the league they are for.
- **Place**: at 2560x1440, in a 1920x1080 window and at 3440x1440 every label stood
  beside its own row, clear of the list, its runes and the game's text. One lay
  over a part of a Remnant's own rune bar, which was expected. At 1080 the labels of
  two lines stood on neighbouring rows in the small type without touching. The owner
  saw nothing wrong.
- **Giving way**: with the mouse on a row and its tooltip open there was no label and
  no note.
- **Scrolling** a list of 19 rows took about 4 seconds from the first row to the last.
  The labels were back about a second after the last step, each beside its row, and
  the note gave the value of the dearest row, by then out of view above.
- **Going**: the labels left when the list closed, within about a second by the
  owner's word, and when another window came to the front, by the owner's word and a
  screenshot. The log has no copy in a whole minute with another window in front.
- **CPU of the app's process**, read from outside with the game in front and no list
  open: 0.047 s in a minute of looking (three of Windows' steps of 15.6 ms), 0 s in
  the next minute with the switch off. The WebView2 processes that draw the windows
  were not counted.
- **CPU of the watch's thread**, from the log's minute lines:

  | Minutes | Copies | OCR calls | CPU time in a minute |
  |---|---|---|---|
  | 30 with no list open | 117 or 118 small | 0 | 0 to 0.094 s, 0.047 s on average |
  | 3 with one list open and left alone | 117 or 118 of the list | 0 | 0.656 to 0.672 s |
  | 1 with the 19 rows scrolled through | 115 of the list, 3 small | 10 | 1.125 s |
  | 3 with another window in front | 0 | 0 | 0 to 0.016 s |

- **Rows that did not read**: `Verisium Pile`, at all three sizes. Windows' OCR reads
  the name right in the screenshot (measured); the game shows it without a quantity,
  and that version read no item without one. Since version 1.0.1 a reward without a price id
  reads from its name alone (`eh-core`'s `row.rs`). Three
  rows in two other lists did not read either: one in a list of nine, at both
  openings the log has, and two in a list of four, at all three. They were not
  photographed, so what they said is not known, nor whether the OCR misread them or
  the app's reward table or row rules turned them away: that session's log says only
  that a row did not read. Since then the log gives a reason for each such row; `no
  name near enough` still leaves open whether the OCR misread the row or the table
  lacks the reward. The first letter that the reader cut off long rewards beside five runes
  (§ "OCR") may be what kept these three from reading: that version had the error. Nothing
  shows it.
- **A list opened again stood where it had been left**, at its end: the first look
  at each of three openings found it there (the log). The app had not seen the rows
  above since it opened, said so, and put `Highest known` on a row of 8.9 Exalted
  with one of 31 above it.
- **Once each**, in the log: ten black copies in a row, with the game seen again two
  seconds later, and what was on the screen not noted; a list that fits read as `more
  rows not seen`, a second before it was closed; and a window size without a known
  place, 1936x1119, for less than a second while the owner changed the size.
- **Not seen**: `Best` alone over the game, since every list photographed had a row
  without a price; the labels when the switch is turned off with a list open; a list
  that changes while it is open.

### Live 3

2026-12-29, the built app, version 1.0.0, with *Get prices* and the section
*Updates* in it, for six and a half minutes over the owner's client at 2560x1440.
The app started with an empty folder, so on its defaults. No debugger on the game
and nothing sent to it; the owner's game and app settings were not touched. The
owner opened the list and took one screenshot. The operator moved the app's own
switches, read its log and the text of its two windows, and listed the TCP connections
of the app's process from outside (Windows' `Get-NetTCPConnection`, loopback left out)
about five times a second, from before its window was up until it ended. All eleven
checks passed.

- **Control**: the log's first list names two rewards, `3x Perfect Orb of
  Augmentation` and `1x Thrud's Might`, the two in the screenshot.
- **With prices off and automatic checks off**, as the app starts, nothing was asked:
  the log has no request, and the poll no TCP connection, in the 3 minutes 50 seconds
  before *Get prices* was turned on. The list was open for the last two of them. That
  the poll can see a TCP connection is shown by the two below, caught in the same run.
- **What the labels say with prices off**: `No price` on both rows, and the note
  `Prices are off:` / `turn on in Expedition Helper` (the screenshot).
- **Prices on, with the list open**: one request, answered in 356 ms with status 200
  and 4,869 markets. The labels then said `247 Exalted`, with `Best`, and `18
  Exalted`, and the main window named the hour, `14:00 UTC`, and its age.
- **Off, and on again 22 seconds later**: `No price` and the note came back, then the
  values. The second turning on sent nothing, since the answer held was the latest
  there is (the log). The owner confirmed that the values appeared, went and came back
  while the list stayed open.
- ***Check now***: one request, and the window said `No Expedition Helper release is
  published yet.`
- **TCP connections**: two in all, both to port 443. One was there from the second of
  the price request and stayed open for 60 seconds, long after its answer; the other
  from the second after *Check now*, open for about 8 seconds and closing for about 19
  more. The log has one request for each.
- **Closing the main window** ended the process by itself, with the log's `stop`
  line, in this run and in a second one of 6 seconds.
- **The label window was closed from outside**, by a mistake of the operator's: a
  close request meant for the main window reached it. The app logged that the window
  was gone, its status line said `! Can't show the labels: get_webview_window
  failed.`, and it did not bring the window back in the 31 seconds until it was closed
  itself. Labels were shown again after a new start. Whether a player can close that
  window is not established, nor whether the app would have brought it back later.
- **CPU of the watch's thread** with this list open and left alone: 0.906, 1.000 and
  0.953 s in three minutes, each with 117 copies of the list and no OCR. That is more
  than the 0.656 to 0.672 s of Live 2; why is not established. The switches were moved
  in the last two of the three.

**Limits of the instruments.** The poll lists TCP connections only, so a name lookup or
anything else over UDP (QUIC, for one) could not appear in it: that it saw nothing does
not mean no traffic of any kind. It sees the app's own process and not WebView2's,
whose connections were not measured for this app, and could miss a connection shorter
than its step of about a fifth of a second. The values, and what the labels said after the first screenshot,
are from the log, the label window's text and the owner's word; no screenshot has them.
The second run was not polled.

**Not tried**: another hour, so no second price request was seen; a price request at a
start; an automatic check; an install; a failed request; a list of another length;
another size of the game's window; another league.

### Live 4

2026-12-30, the rune labels over the owner's client at 2560x1440, for 412 seconds. The build
was the one of commit 53e7548, which called itself 1.1.0; the version was set to 1.0.1 after the
session. The app started with an empty folder, so on its defaults. The owner opened the lists,
moved the app's switches and took six screenshots; the operator read those and the app's log.
There were two lists: one of two rows, and one of five. Of eleven checks eight passed and
three failed. They are named here as the procedure named them.

**Passed:**

- `build` and `control`: the exe run was the one built, by its SHA-256, and the first list in
  the log has the two rewards on the screen, `1x Farrul's Rune of Grace` and `1x Farrul's Rune
  of the Hunt`. The procedure wanted that list with prices off first. The owner had turned
  on *Get prices* and the automatic update check before he opened it, so the shot with prices
  off came later, of the same list.
- `runes-named`: with prices off, `Life` with the words `guides disagree` under it and `Rage`
  stood beside the two labels that said `No price`. The log named the same two.
- `runes-match`: five names in the two lists, Life, Rage, Fire, Cold and Electrocuting, and five
  glyphs that differ. Fire was named on four rows, each time for the same glyph.
- `two-gold`: the first two rows of the second list have two gold frames each, and their labels
  a line for each rune, `Fire` and `Cold`, `Fire` and `Electrocuting`.
- `gives-way`: with the mouse on a row there was no label of either column (one shot). That
  they came back is the owner's word.
- `name-in-game`: with the list closed and the mouse on the lit rune in slot 2 of the second
  Remnant's own bar, the game opened a text that begins "Fire Rune", with the glyph beside it.
  It is the glyph the app had named `Fire`. Below, the text says that monsters gain extra fire
  damage, and that the modifier in this slot is added to all monsters unearthed after this
  Remnant. The session's notes have only the beginning; the rest was read on the same screenshot
  afterwards: the owner's screenshot 50, kept with his others and not in the repository. In the
  list, slot 2 of every row had the gold frame and the blue corners. That it is the same slot
  follows from its number and its glyph, and the text does not say which of the two marks means it.
- `stop-clean`: closing the window ended the process, with the log's `stop` line.

**Failed:**

- `values-as-before`: the values, `Best` and the count in the status line were right, but the
  check also wanted the rune labels to stay where they were when the prices came. They stood
  about 84 px further left with prices on than off, at the same height. The cause is the
  design, not a fault in the build: the column starts 4 px right of the value labels, which were
  180 px wide with prices off and 96 px with these values
  ([`ui-design.md`](ui-design.md) § "Rune labels"). What the procedure expected was wrong. It
  was left as it is; the owner was told of it and neither objected nor decided.
- `second-list`: rows 1 to 4 were right, and row 5, `Uncut Skill Gem`, said `Can't read this one`
  and `Rune not read` in all six reads of the list. The game writes that row without a
  quantity, and that build read no such reward without one (the log: `no quantity`). A row
  without a reward gets no rune. The glyph and the price had nothing to do with it: the tile
  was whole, and with prices off the first list had named its runes. Since then a reward
  without a price id reads from its name alone (`eh-core`'s `row.rs`), and a test reads this very
  screenshot. Over the game such a row was seen in § "Live 5".
- `gold-and-blue`: the same row and the same cause. Slot 2 had both marks on all five rows,
  and its rune was named on four.

**What changed after it**, besides the version, the documents and the rows without a quantity:
the owner read `guides disagree` and wanted the app to be the final voice. The verdicts have
their own words since, and Life is a name alone. What of this was seen over the game is in
§ "Live 5".

**Also in the shots and the log:**

- In three shots, two of the first list and one of the second, each rune label stood level with
  its own row, right of the value label, and could be read. None lay over a Remnant's rune bar.
  Beside narrow value labels the column was clear of `GAME PAUSED`; beside wide ones its first
  label lay over a part of the first letter, as computed.
- `Best` alone, on 14 Exalted, a `3x` row with its value for all three, and `few trades` were
  photographed for the first time.
- One request for prices, answered with status 200 and 5,000 markets. Turning the switch off
  and on again asked nothing. One automatic update check, at the moment its switch was turned
  on, found nothing newer.
- Once the status line said `Can't read the list: something like it is open, but no rows were
  found in it.`; the list was read again four seconds later. What was on the screen then was
  not seen.
- No line `runes not named:` and none that the runes `did not read alike twice`.

**Limits.** *Blinking was not measured.* The owner said "done, all good" after about six seconds
in one piece with prices on, where ten were asked for. The second list stood for 40 seconds
without a new line in the log, but the log has no line for a blink. Asked again, he did not
answer that part. The small `i` beside a Remnant's rune bar was not observed. The game's name
was seen for one rune of 34. What a rune does to later monsters was not watched.

**Not tried**: another size of the game's window; a list that scrolls; a list with a row that
passes on none, or with a rune that every row passes on and that reads on all of them; any
rune with a verdict other than Life.

### Live 5

2026-12-30, 17:41 to 19:03 UTC, the rune labels over the owner's client at 2560x1440 for 4919
seconds, while he played. The build called itself 1.0.1 and was the one of commit 614e62e. It
was **built before** the fix for the first letter beside the last tile (§ "OCR"), so that fix
was not seen over the game. It was the first session with the verdicts in the app's own words
and with a reader that takes a reward without a quantity. The app started with an empty folder,
so on its defaults. The owner turned *Get prices* on, opened the lists and took four screenshots;
the operator read those and the app's log. The log had 36 openings of a list and 78 lines of one.
It was not kept: what stands here is from the lines in the session's notes, which hold 11
different lists. The six checks, named as the procedure named them:

- `build`: passed. The exe run was the one built, by its SHA-256.
- `control`: passed. The log starts with `Expedition Helper 1.0.1`, and its rows are those on
  the first two screenshots, the second of them after a scroll.
- `unnumbered-row`: passed. `Verisium Pile`, which the game writes without a quantity, said `No
  price` / `not in the app's data` and `Sky`, on two screenshots. The gold frame was on the second
  of its three tiles, where the table has Sky. The log named the reward and had no line with `no
  quantity`. It also has `Uncut Spirit Gem`, `Uncut Support Gem` and `Uncut Skill Gem` read
  without one; those are on no screenshot.
- `no-blink`: passed, by the owner's word. Asked whether any price or rune name had vanished or
  blinked in ten seconds with the mouse off the list, he answered "prices and runes didnt
  blink", and said nothing apart of vanishing. The log has no line at all for 52 seconds around
  then, with the game in front. It has no line for a blink either, so nothing but his eye
  measured it.
- `verdict-words`: **not observed so far**: the screenshots show one verdict, `Prismatic` / `avoid if
  elemental`, in the app's words, but neither Bond, Life or Rebirth, which should have their name
  alone, nor the lower part of the app's window with the reasons.
- `stop-clean`: passed. The owner closed the window, `stop: after 4919 s` is the log's last line,
  and the process was gone.

**The row that did not read.** The owner reported a row with an error that cleared after
scrolling down and back up. It was row 2 of a list of 14 with `1x Thaumaturgic Flux (Level 19)`
first: `Skill Level 20: Verisium Manifestations` said `Can't read this one` and `Rune not read`,
and the ten other rows in view had both labels.

- *The log*: the row did not read when that list was opened, all three times. Six lines have it,
  each with `a number that does not fit` and the list at its top. In two of the openings it read
  after a scroll that made it the topmost whole row, and stayed read at the list's top too, until
  the list or the game's window was left. One scroll to rows 4 to 14 and back did not clear it.
- *The two pictures*, one before and one after: at the same scroll position the row said first
  what is above, then `No price` / `not in the app's data` and `Lightning`. The list's area is the
  same in both, pixel for pixel, so the game drew nothing different.
- *The cause* is the reader's: it cut off the first letter of such a long reward. It was measured
  on the first of the two pictures, and the reader with the fix reads the row there (§ "OCR").
  **That fix has not been seen over the game.**

**One look without text, not explained.** In a list of four rows with `1x Blazing Flux` first,
which had read whole at 18:47:33 UTC, the look of 18:47:39 gave three rows: rows 1 and 2 did not
read, with `no text`, and the third was the list's last reward. The log also counted a row 18 px
high as cut, away from the view's edges. Two seconds later all four rows read again. This is from
the log only, there is no screenshot, and the cause is not established. It is another reason than
that of the row above.

**Also in the log:**

- No line `runes not named:` and none that the runes `did not read alike twice`.
- Each of the 11 lists has a row that passes on a rune. In one all six rows pass on `Prismatic`,
  the Remnant's fixed one, and nothing else; in others single rows pass on none. What the labels
  said there was not photographed.
- CPU time of the watch's thread, now with the runes, from the three minute lines in the notes:

  | The minute | Copies | OCR calls | CPU time |
  |---|---|---|---|
  | A list open, most of it left alone, then scrolled | 118 of the list | 4 | 1.234 s |
  | Lists opened and scrolled, another window in front at times | 80 of the list, 12 small | 5 | 1.016 s |
  | No list open | 117 small | 0 | 0.234 s |

  The last is more than any of the 30 such minutes of § "Live 2" (0.094 s at most). It is one
  minute, and why is not established.

**Not tried or not photographed**: another size of the game's window; the labels `Passes on none`
and `No other rune`, and the box `Every row passes on`.
