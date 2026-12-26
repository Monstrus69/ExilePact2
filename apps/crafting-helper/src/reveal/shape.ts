// The reveal badges' geometry: a badge's outline, the scale its words are
// drawn at and the page's own zoom. Rust decides where each box is and how
// large; this turns those numbers into what the page draws, with no DOM.
//
// Lengths are the page's pixels at the display's scale: a box's physical
// pixels over `scale_percent` (`RevealView`).

import type { RevealPlace, RevealView } from '../ipc';

export interface Size {
  width: number;
  height: number;
}

/** Clear room at a box's top and bottom, its edge included; the lines fill the rest. */
export const PAD_Y = 5;
/** Clear room at a box's sides, its edge included. */
export const PAD_X = 9;

/** The line of the panel's ground outside the pick's edge, which would vanish over a bright scene without it. */
const RING = 1;
const EDGE = 1;
const PICK_EDGE = 2;

/** One badge's outline, as SVG paths in its own box. */
export interface BadgeShape extends Size {
  /** The drawing's left edge from the box's: past it by the notch, when the notch is on the left. */
  left: number;
  /** The ground: the box and its notch in one piece. */
  ground: string;
  /** The edge's middle line, `line` wide. */
  edge: string;
  line: number;
}

/** The outline of a `width` x `height` drawing whose box starts `notch` from the left, moved in by `by` on every side. */
function outline(width: number, height: number, notch: number, by: number): Array<[number, number]> {
  const left = notch + by;
  const box: Array<[number, number]> = [
    [left, by],
    [width - by, by],
    [width - by, height - by],
    [left, height - by],
  ];
  if (notch === 0) return box;
  // A right-angled notch, as high to each side as it is deep: moved in by
  // `by`, its sloped sides leave the tip by `by` times the diagonal.
  const middle = height / 2;
  const tip = by * Math.SQRT2;
  const half = left - tip;
  return [...box, [left, middle + half], [tip, middle], [left, middle - half]];
}

/** The outline of one badge at its place; `pick` draws the best option's (or each of a tie's) heavier edge. */
export function badgeShape(box: Size, at: Pick<RevealView, 'place' | 'notch' | 'scale_percent'>, pick: boolean): BadgeShape {
  const scale = at.scale_percent / 100;
  /** At least one whole physical pixel, so a line is as sharp at 125 % as at 100 %. */
  const whole = (length: number) => Math.max(1, Math.round(length * scale)) / scale;
  const width = box.width + at.notch;
  const line = whole(pick ? PICK_EDGE : EDGE);
  const inset = (pick ? whole(RING) : 0) + line / 2;
  const mirrored = at.place === 'panel_left';
  const path = (by: number) =>
    `M${outline(width, box.height, at.notch, by)
      .map(([x, y]) => `${mirrored ? width - x : x} ${y}`)
      .join('L')}Z`;
  return { left: mirrored ? 0 : -at.notch, width, height: box.height, ground: path(0), edge: path(inset), line };
}

/** The side of the box the words sit against: the one nearest the option. */
export function wordsSide(place: RevealPlace): 'left' | 'right' {
  return place === 'row_right' || place === 'panel_right' ? 'left' : 'right';
}

/**
 * How much smaller than designed the words of a set are drawn: 1 unless some
 * badge's outgrow its box, which Rust fixed by the kind of words and kept off
 * the game's text. One scale for the whole set, so its badges read alike.
 */
export function fitScale(badges: ReadonlyArray<{ words: Size; box: Size }>): number {
  let scale = 1;
  for (const { words, box } of badges) {
    for (const [need, room] of [
      [words.width, box.width - 2 * PAD_X],
      [words.height, box.height - 2 * PAD_Y],
    ]) {
      // Sizes are read in whole pixels: one over is rounding.
      if (room > 0 && need > room + 1) scale = Math.min(scale, room / need);
    }
  }
  return scale;
}

/**
 * The page's zoom inside the app. A page's pixel is `ratio` physical ones,
 * which in WebView2 is the display's scale times Windows' text size setting
 * (Microsoft's reference, `ICoreWebView2Controller3::RasterizationScale`).
 * The boxes are sized at the display's scale alone, so the page is drawn
 * smaller by the rest and its badges stay on Rust's boxes.
 */
export function pageZoom(scalePercent: number, ratio: number): number {
  return ratio > 0 ? scalePercent / 100 / ratio : 1;
}
