// The label views `corner-safety` draws: every `labels-*` fixture as Rust would
// send it at a display's scale, and one set of each width, and one for the rune
// column, that says the longest words such a set can hold.
//
// Rust places and rounds the boxes (`crates/eh-app/src/place.rs`); `atScale`
// follows its rounding, and `src/label-cases.test.ts` holds it to that file's
// own numbers and to every fixture.

/** @typedef {import('../src/ipc').Labels} Labels */
/** @typedef {import('../src/ipc').Label} Label */
/** @typedef {import('../src/ipc').Tone} Tone */

/** @typedef {import('../src/ipc').RuneLabel} RuneLabel */

/**
 * `place.rs`: the two widths, a label's height without its lines, a line, the
 * gap to the note, a notch; the rune column's distance from the value labels,
 * the same for both type sizes, and its width.
 */
const NARROW = 96;
const WIDE = 180;
const PADDING = 10;
const LINE = 18;
const NOTE_GAP = 8;
const NOTCH = 6;
const RUNES_GAP = 4;
const RUNES_WIDE = 156;

/** How many lines a label has, its tag counted. */
export const lineCount = (/** @type {Label} */ label) => label.lines.length + (label.tag ? 1 : 0);

/**
 * `labels`, a set at 100 %, at another scale of the display: the boxes sized
 * and rounded as Rust does, their rows as much further apart.
 * @param {Labels} labels
 * @param {number} percent
 * @returns {Labels}
 */
export function atScale(labels, percent) {
  const scale = percent / 100;
  const set = labels.type_size === 'small' ? (scale * 6) / 7 : scale;
  const size = (/** @type {number} */ n) => Math.ceil(n * set - 1e-6);
  const distance = (/** @type {number} */ n) => Math.round(n * set);

  const width = size(labels.items[0].width > NARROW ? WIDE : NARROW);
  const notch = distance(NOTCH);
  const heightOf = (/** @type {number} */ lines) => size(PADDING + LINE * lines);
  const middleOf = (/** @type {Label | RuneLabel} */ box) => box.top + Math.floor(box.height / 2);
  /** A box of `lines` lines, its middle where `middle` of the set at 100 % is. */
  const beside = (/** @type {number} */ middle, /** @type {number} */ lines) => {
    const height = heightOf(lines);
    return { top: Math.round(middle * scale) - Math.floor(height / 2), height };
  };

  const boxes = labels.items.map((item) => beside(middleOf(item), lineCount(item)));
  // The note keeps its distance to the nearest label, on the side it stands on.
  const note = labels.items.findIndex((item) => !item.notch);
  if (note === 0) boxes[0].top = boxes[1].top - distance(NOTE_GAP) - boxes[0].height;
  if (note > 0) boxes[note].top = boxes[note - 1].top + boxes[note - 1].height + distance(NOTE_GAP);

  // A rune label is level with its row's value label. The box that is level with
  // none, for what every row passes on, keeps its distance as the note does:
  // from the nearest rune label or, alone, from where one of one line would be.
  const rows = labels.items.filter((item) => item.notch).map(middleOf);
  const runes = labels.runes.map((rune) => beside(middleOf(rune), rune.lines.length));
  const every = labels.runes.findIndex((rune) => !rows.includes(middleOf(rune)));
  if (every >= 0) {
    const above = middleOf(labels.runes[every]) < rows[0];
    const near = runes[above ? every + 1 : every - 1] ?? beside(above ? rows[0] : rows[rows.length - 1], 1);
    runes[every].top = above ? near.top - distance(NOTE_GAP) - runes[every].height : near.top + near.height + distance(NOTE_GAP);
  }
  const runesLeft = notch + width + Math.round(RUNES_GAP * scale);
  const runesWidth = size(RUNES_WIDE);

  const all = [...boxes, ...runes];
  const top = Math.min(...all.map((b) => b.top));
  const bottom = Math.max(...all.map((b) => b.top + b.height));
  return {
    ...labels,
    scale_percent: percent,
    window: { ...labels.window, width: runes.length > 0 ? runesLeft + runesWidth : notch + width, height: bottom - top },
    items: labels.items.map((item, k) => ({
      ...item,
      left: notch,
      top: boxes[k].top - top,
      width,
      height: boxes[k].height,
      notch: item.notch && { depth: notch, at: Math.floor(boxes[k].height / 2) },
    })),
    runes: labels.runes.map((rune, k) => ({ ...rune, left: runesLeft, top: runes[k].top - top, width: runesWidth, height: runes[k].height })),
  };
}

/** @typedef {{ tag?: string, lines: Array<Array<[string, Tone]>> }} Words */

/** @type {(text: string, tone?: Tone) => Words} */
const one = (text, tone = 'value') => ({ lines: [[[text, tone]]] });

/**
 * The longest words of each kind (`ui-design.md` § "What a label says" and
 * § "The note", worded in `crates/eh-app/src/view.rs`), by the width of the
 * set they stand in. An amount in Exalted Orbs has five figures only in an
 * hour without a Divine Orb price.
 * @type {Record<'narrow' | 'wide', Words[]>}
 */
export const LONGEST = {
  narrow: [
    { tag: 'Equal best', lines: [[['12500 Exalted', 'value']]] },
    { tag: 'Best', lines: [[['1250 Divine', 'value']]] },
    one('9.99 Divine'),
    one('0.4 Exalted'),
    one('No price yet'),
  ],
  wide: [
    { tag: 'Equal highest known', lines: [[['under 0.1 Exalted', 'value'], [', few trades', 'aside']]] },
    { tag: 'Highest known', lines: [[['12500 Exalted', 'value'], [', few trades', 'aside']]] },
    ...["none in the hour's data", "not in the app's data", 'depends on the item'].map(
      (/** @type {string} */ why) => /** @type {Words} */ ({ lines: [[['No price', 'value']], [[why, 'aside']]] }),
    ),
    one("Can't read this one", 'unread'),
    {
      lines: ['Highest known is below:', '12500 Exalted, scroll down', '10 no price, 10 not read', 'More rows: scroll the list'].map((text) => [[text, 'note']]),
    },
    { lines: ['Prices are off:', 'turn on in Expedition Helper'].map((text) => [[text, 'note']]) },
    { lines: ['No prices this time:', 'answer not understood', '10 rows have no price', 'There may be more rows'].map((text) => [[text, 'note']]) },
  ],
};

/**
 * The longest words of the rune column (`ui-design.md` § "Rune labels", worded
 * in the same file), a label each: the box above, the full words, the short
 * ones, two runes, and what is said without a name.
 * @type {Array<Array<Array<[string, Tone]>>>}
 */
export const LONGEST_RUNES = [
  [[['Every row passes on', 'aside']], [['Bloodletting: ', 'note'], ['not if leech', 'note']]],
  [[['Adaptive', 'note']], [['avoid if one element', 'note']]],
  [[['Death', 'note']], [['good to pass on', 'aside']]],
  [[['Protective: ', 'note'], ['not if ranged', 'note']], [['Bloodletting: ', 'note'], ['not if leech', 'note']]],
  [[['Toxic: ', 'note'], ['risky', 'aside']]],
  [[['3 runes: see the app', 'note']]],
  [[['Passes on none', 'aside']]],
];

/**
 * A set at 100 % that says `LONGEST`, one label under the other, or for `runes`
 * `LONGEST_RUNES`, the first of them above the column and each other one beside
 * a value. Not a list the app would send: it is there for the words alone.
 * @param {'narrow' | 'wide' | 'runes'} kind
 * @param {Labels['type_size']} size
 * @returns {Labels}
 */
export function longest(kind, size) {
  const ofRunes = kind === 'runes';
  const toLines = (/** @type {Array<Array<[string, Tone]>>} */ lines) => lines.map((parts) => ({ parts: parts.map(([text, tone]) => ({ text, tone })) }));
  const heightOf = (/** @type {number} */ lines) => PADDING + LINE * lines;

  /** @type {RuneLabel[]} */
  const runes = [];
  let top = 0;
  /** Under the box before it. */
  const addRune = (/** @type {Array<Array<[string, Tone]>>} */ lines) => {
    const height = heightOf(lines.length);
    runes.push({ left: 0, top, width: RUNES_WIDE, height, lines: toLines(lines) });
    top += height + NOTE_GAP;
    return top - NOTE_GAP - height / 2;
  };
  const [everyRow, ...ofRows] = LONGEST_RUNES;
  if (ofRunes) addRune(everyRow);

  const items = (ofRunes ? ofRows.map(() => one('9.99 Divine')) : LONGEST[kind]).map(({ tag, lines }, k) => {
    /** @type {Label} */
    const label = {
      left: NOTCH,
      top,
      width: kind === 'wide' ? WIDE : NARROW,
      height: 0,
      notch: { depth: NOTCH, at: 0 },
      tag: tag === undefined ? null : { text: tag, plate: tag.endsWith('known') ? 'outlined' : 'filled' },
      lines: toLines(lines),
    };
    label.height = heightOf(lineCount(label));
    if (ofRunes) label.top = addRune(ofRows[k]) - label.height / 2;
    else top += label.height + NOTE_GAP;
    return label;
  });
  return atScale({ scale_percent: 100, type_size: size, window: { left: 0, top: 0, width: 0, height: 0 }, items, runes }, 100);
}
