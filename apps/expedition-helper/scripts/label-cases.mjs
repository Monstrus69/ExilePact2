// The label views `corner-safety` draws: every `labels-*` fixture as Rust would
// send it at a display's scale, and one set of each width that says the longest
// words such a set can hold.
//
// Rust places and rounds the boxes (`crates/eh-app/src/place.rs`); `atScale`
// follows its rounding, and `src/label-cases.test.ts` holds it to that file's
// own numbers and to every fixture.

/** @typedef {import('../src/ipc').Labels} Labels */
/** @typedef {import('../src/ipc').Label} Label */
/** @typedef {import('../src/ipc').Tone} Tone */

/** `place.rs`: the two widths, a label's height without its lines, a line, the gap to the note, a notch. */
const NARROW = 96;
const WIDE = 180;
const PADDING = 10;
const LINE = 18;
const NOTE_GAP = 8;
const NOTCH = 6;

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
  const boxes = labels.items.map((item) => {
    const height = size(PADDING + LINE * lineCount(item));
    const middle = Math.round((item.top + Math.floor(item.height / 2)) * scale);
    return { top: middle - Math.floor(height / 2), height };
  });
  // The note keeps its distance to the nearest label, on the side it stands on.
  const note = labels.items.findIndex((item) => !item.notch);
  if (note === 0) boxes[0].top = boxes[1].top - distance(NOTE_GAP) - boxes[0].height;
  if (note > 0) boxes[note].top = boxes[note - 1].top + boxes[note - 1].height + distance(NOTE_GAP);

  const top = Math.min(...boxes.map((b) => b.top));
  const bottom = Math.max(...boxes.map((b) => b.top + b.height));
  return {
    ...labels,
    scale_percent: percent,
    window: { ...labels.window, width: notch + width, height: bottom - top },
    items: labels.items.map((item, k) => ({
      ...item,
      left: notch,
      top: boxes[k].top - top,
      width,
      height: boxes[k].height,
      notch: item.notch && { depth: notch, at: Math.floor(boxes[k].height / 2) },
    })),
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
 * A set at 100 % that says `LONGEST`, one label under the other. Not a list
 * the app would send: it is there for the words alone.
 * @param {'narrow' | 'wide'} width
 * @param {Labels['type_size']} size
 * @returns {Labels}
 */
export function longest(width, size) {
  let top = 0;
  const items = LONGEST[width].map(({ tag, lines }) => {
    /** @type {Label} */
    const label = {
      left: NOTCH,
      top,
      width: width === 'wide' ? WIDE : NARROW,
      height: 0,
      notch: { depth: NOTCH, at: 0 },
      tag: tag === undefined ? null : { text: tag, plate: tag.endsWith('known') ? 'outlined' : 'filled' },
      lines: lines.map((parts) => ({ parts: parts.map(([text, tone]) => ({ text, tone })) })),
    };
    label.height = PADDING + LINE * lineCount(label);
    top += label.height + NOTE_GAP;
    return label;
  });
  const labels = /** @type {Labels} */ ({ scale_percent: 100, type_size: size, window: { left: 0, top: 0, width: 0, height: 0 }, items });
  return atScale(labels, 100);
}
