// The labels' geometry: a label's outline with its notch, the scale its words
// are drawn at, and the page's own zoom. Rust decides where each box is and
// how large; this turns those numbers into what the page draws, with no DOM.

import type { Label, Labels } from '../ipc';

/** Clear room at a box's left and right, its edge included, at the full size. */
export const PAD_X = 9;

/** One pixel of the full-size set, in this set's: the small one is 6/7 in every length. */
export const unitOf = (size: Labels['type_size']): number => (size === 'small' ? 6 / 7 : 1);

/** The panel's dark ground outside a tagged label's light edge, which would vanish over a bright scene without it. */
const RING = 1;
const EDGE = 1;
const TAGGED_EDGE = 2;

/** One label's outline, as SVG paths in the box around the label and its notch. */
export interface LabelShape {
  /** That box's left edge, from the label's own. */
  left: number;
  width: number;
  height: number;
  /** The label and its notch in one piece. */
  ground: string;
  /** The edge's middle line, `line` wide. */
  edge: string;
  line: number;
}

/** A `width` x `height` label with a notch `notch` deep at `at`, moved in by `by` on every side. */
function outline(width: number, height: number, notch: number, at: number, by: number): string {
  const left = notch + by;
  const points = [
    [left, by],
    [width - by, by],
    [width - by, height - by],
    [left, height - by],
  ];
  if (notch > 0) {
    // As high to each side as it is deep, so its tip has a right angle: moved
    // in by `by`, the sloped sides leave the tip by `by` times the diagonal.
    const tip = by * Math.SQRT2;
    const half = left - tip;
    points.push([left, at + half], [tip, at], [left, at - half]);
  }
  return `M${points.map((p) => p.join(' ')).join('L')}Z`;
}

/** The outline of one label, in the page's pixels at the display's scale. */
export function labelShape(label: Label, scalePercent: number): LabelShape {
  const scale = scalePercent / 100;
  /** At least one whole physical pixel, so a line is as sharp at 125 % as at 100 %. */
  const whole = (length: number) => Math.max(1, Math.round(length * scale)) / scale;
  const notch = (label.notch?.depth ?? 0) / scale;
  const width = label.width / scale + notch;
  const height = label.height / scale;
  const line = whole(label.tag ? TAGGED_EDGE : EDGE);
  const inset = (label.tag ? whole(RING) : 0) + line / 2;
  const path = (by: number) => outline(width, height, notch, (label.notch?.at ?? 0) / scale, by);
  return { left: 0 - notch, width, height, ground: path(0), edge: path(inset), line };
}

/**
 * How much smaller than designed the words of a column are drawn, the value
 * labels' or the runes': 1 unless its widest outgrow the box, whose width Rust
 * chose by the kind of words. One scale for the whole column, so its labels
 * read alike.
 */
export function fitScale(widest: number, room: number): number {
  // Widths are read in whole pixels: one over is rounding.
  return room > 0 && widest > room + 1 ? room / widest : 1;
}

/**
 * The page's zoom inside the app. A page's pixel is `ratio` physical ones,
 * which in WebView2 is the display's scale times Windows' text size setting
 * (Microsoft's reference, `ICoreWebView2Controller3::RasterizationScale`).
 * Rust sized the boxes by the display's scale alone, so the page is drawn
 * smaller by the rest and its labels stay on Rust's boxes.
 */
export function pageZoom(scalePercent: number, ratio: number): number {
  return ratio > 0 ? scalePercent / 100 / ratio : 1;
}
