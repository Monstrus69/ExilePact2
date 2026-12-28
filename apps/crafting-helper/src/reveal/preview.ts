// The reveal badges' browser preview (`ui-design.md` § "Browser preview"):
// the page renders a view fixture through `../bridge.ts`'s preview bridge,
// inside a dashed outline of the window's own size. `scene=bright` and
// `scene=dark` paint a flat white or near-black stand-in for the game, and
// `scene=rows` one for the options behind the badges, the one thing neither
// flat scene shows: which row a badge is for, and whether the pick is still
// the pick when another row is lit green. The bands are plain boxes; no game
// art and no text from the game is in the preview. Never used inside the app.

import type { Bridge } from '../bridge';
import type { RevealView } from '../ipc';

export const PREVIEW_SCENES = ['bright', 'dark', 'rows'] as const;
export type PreviewScene = (typeof PREVIEW_SCENES)[number];

/** The stand-in scene a query asks for, or null for none or an unknown one. */
export function previewScene(search: string): PreviewScene | null {
  const scene = new URLSearchParams(search).get('scene');
  return scene && (PREVIEW_SCENES as readonly string[]).includes(scene) ? (scene as PreviewScene) : null;
}

/** Marks the page as the preview, over the scene asked for (`reveal.css`). */
export function applyPreview(search: string, root: HTMLElement = document.documentElement): void {
  root.dataset.revealPreview = previewScene(search) ?? 'none';
}

/** One stand-in row, in the page's pixels from the window's top left corner. */
export interface RowBand {
  left: number;
  top: number;
  width: number;
  height: number;
  /** Drawn green, as a row the game lights. */
  lit: boolean;
}

/** How far a band runs from its badge toward the panel's side. */
const BAND_REACH = 224;
/** Between two rows. */
const BAND_GAP = 4;
/** A row's edge past a badge in it, and the panel's edge from one beside it (`ui-design.md` § "Reveal badges"). */
const ROW_EDGE = 4;
const PANEL_GAP = 8;

/** The bands behind a set's badges: each centred on its badge's middle, as high as the rows stand apart, the first one lit. */
export function rowBands(reveal: RevealView): RowBand[] {
  const px = (physical: number) => (physical * 100) / reveal.scale_percent;
  const boxes = reveal.badges.map((b) => ({ left: px(b.left), right: px(b.left + b.width), middle: px(b.top + b.height / 2), height: px(b.height) }));
  const apart = boxes.slice(1).map((b, k) => b.middle - boxes[k].middle);
  const height = Math.min(...apart, 108) - BAND_GAP;
  return boxes.map((b, k) => {
    const [left, right] = {
      row_right: [b.left - BAND_REACH, b.right + ROW_EDGE],
      row_left: [b.left - ROW_EDGE, b.right + BAND_REACH],
      panel_right: [b.left - PANEL_GAP - BAND_REACH, b.left - PANEL_GAP],
      panel_left: [b.right + PANEL_GAP, b.right + PANEL_GAP + BAND_REACH],
    }[reveal.place];
    return { left, top: b.middle - height / 2, width: right - left, height, lit: k === 0 };
  });
}

/** Draws the bands of the previewed view into `host`, before what it holds. */
export async function showRows(bridge: Bridge, host: HTMLElement): Promise<void> {
  await bridge.start((view) => {
    const bands = (view.reveal ? rowBands(view.reveal) : []).map((band) => {
      const el = document.createElement('div');
      el.className = 'scene-row';
      el.dataset.lit = String(band.lit);
      for (const side of ['left', 'top', 'width', 'height'] as const) el.style[side] = `${band[side]}px`;
      return el;
    });
    host.prepend(...bands);
  });
}
