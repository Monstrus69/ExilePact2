// The reveal badges (`reveal.html`, `ui-design.md` § "Reveal badges"): one
// small badge per modifier the game's reveal window offers, each as Rust
// wrote and placed it in `view.reveal`. The pick is told by its tag, a filled
// plate and a heavier edge, never by a colour alone; an option the app could
// not read is never the best. The page sends nothing and decides nothing.
//
// jsdom does no layout: that the words stay in their boxes in the real font,
// at every scale and text size, is `npm run corner-safety -- --only reveal`.

import { flushSync } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { DEFAULT_REVEAL_PREVIEW_VIEW, previewBridge } from '../bridge';
import type { RevealBadgeView, RevealView, View } from '../ipc';
import { FIXTURE_NAMES, REVEAL_FIXTURE_NAMES, type Rendered, fakeBridge, fixtureView, readBytes, renderComponent, text } from '../test-support';
import Reveal from './Reveal.svelte';
import { applyPreview, previewScene, rowBands, showRows } from './preview';
import { badgeShape, fitScale, pageZoom } from './shape';

let mounted: Rendered[] = [];

afterEach(() => {
  for (const r of mounted) r.destroy();
  mounted = [];
  vi.restoreAllMocks();
  setPixelRatio(1);
  delete document.documentElement.dataset.revealPreview;
});

function setPixelRatio(ratio: number): void {
  Object.defineProperty(window, 'devicePixelRatio', { configurable: true, value: ratio });
  window.dispatchEvent(new Event('resize'));
}

const drawn = (root: HTMLElement) => root.querySelector('.reveal')?.getAttribute('data-state') !== 'none';

async function render(view: View) {
  const bridge = fakeBridge(view);
  const r = await renderComponent(Reveal, { bridge }, drawn);
  mounted.push(r);
  return { ...r, bridge };
}

const badgesOf = (root: Element): HTMLElement[] => [...root.querySelectorAll<HTMLElement>('.badge')];

/** A badge's lines, top to bottom: the class that says which, and the words. */
const lines = (badge: Element): Array<[string, string]> =>
  [...badge.querySelectorAll('.line')].map((el) => [['pick', 'tier', 'fact'].find((c) => el.classList.contains(c))!, text(el)]);

/** The lines a badge of the view should have: what Rust sent, in order. */
const sent = (b: RevealBadgeView): Array<[string, string]> => [
  ...(b.tag === null ? [] : [['pick', b.tag] as [string, string]]),
  ['tier', b.tier],
  ...(b.fact === null ? [] : [['fact', b.fact] as [string, string]]),
];

const box = (el: HTMLElement) => ['left', 'top', 'width', 'height'].map((side) => parseFloat(el.style.getPropertyValue(side)));

/** The numbers of an SVG path, pair by pair. */
const points = (d: string): Array<[number, number]> => {
  const n = (d.match(/-?[\d.]+/g) ?? []).map(Number);
  return Array.from({ length: n.length / 2 }, (_, i) => [n[2 * i], n[2 * i + 1]]);
};

/** `view` with its badges changed by `edit`. */
function withReveal(name: string, edit: (reveal: RevealView) => void): View {
  const view = fixtureView(name);
  edit(view.reveal!);
  return view;
}

describe('the reveal badges', () => {
  it('every_fixture_renders_its_words', async () => {
    const tags: string[] = [];
    const facts: string[] = [];
    for (const name of REVEAL_FIXTURE_NAMES) {
      const view = fixtureView(name);
      const { root, bridge } = await render(view);
      const badges = badgesOf(root);
      expect(badges.map(lines), name).toEqual(view.reveal!.badges.map(sent));
      expect(badges.map((b) => b.dataset.kind), name).toEqual(view.reveal!.badges.map((b) => b.kind));
      // Nothing but Rust's words: no label, no number of the page's own.
      expect(text(root), name).toBe(view.reveal!.badges.flatMap(sent).map(([, words]) => words).join(' '));
      tags.push(...view.reveal!.badges.flatMap((b) => b.tag ?? []));
      facts.push(...view.reveal!.badges.flatMap((b) => b.fact ?? []));
      expect(bridge.calls, name).toEqual([]);
    }
    // The fixtures hold a pick, a tie and a pick under the reroll advice.
    expect(new Set(tags)).toEqual(new Set(['Best', 'Equal best', 'Best if no reroll']));
    expect(facts).toContain('target');

    // The two facts no fixture has are drawn as sent, and in secondary ink's class.
    const floors = await render(
      withReveal('reveal-best', (r) => {
        r.badges[0].fact = 'below your T2 floor';
        r.badges[2].fact = 'target if T1 or better';
      }),
    );
    expect(badgesOf(floors.root).map((b) => text(b.querySelector('.fact')))).toEqual(['below your T2 floor', 'target', 'target if T1 or better']);
    expect(badgesOf(floors.root).map((b) => b.querySelector('.fact')!.getAttribute('data-target'))).toEqual(['false', 'true', 'false']);
  });

  it('best_and_tied_differ_from_the_rest_without_colour', async () => {
    for (const name of ['reveal-best', 'reveal-tie', 'reveal-reroll']) {
      const view = fixtureView(name);
      const picks = view.reveal!.badges.map((b) => b.kind === 'best' || b.kind === 'tied');
      expect(picks.includes(true) && picks.includes(false), name).toBe(true);
      const { root } = await render(view);
      const badges = badgesOf(root);
      // A word on a filled plate, on the pick alone.
      expect(badges.map((b) => b.querySelector('.pick .plate') !== null), name).toEqual(picks);
      // A heavier edge, and a line of the ground outside it, by their geometry.
      const edges = badges.map((b) => parseFloat(b.querySelector('.edge')!.getAttribute('stroke-width')!));
      expect(edges, name).toEqual(picks.map((pick) => (pick ? 2 : 1)));
      const inset = badges.map((b) => Math.min(...points(b.querySelector('.edge')!.getAttribute('d')!).map(([, y]) => y)));
      expect(inset, name).toEqual(picks.map((pick) => (pick ? 2 : 0.5)));
      expect(badges.map((b) => b.dataset.pick), name).toEqual(picks.map(String));
    }

    // Control: with no pick in the set, no badge has any of it.
    const none = badgesOf((await render(fixtureView('reveal-unread'))).root);
    expect(none.map((b) => b.dataset.pick)).toEqual(['false', 'false', 'false']);
    expect(none.map((b) => b.querySelector('.plate'))).toEqual([null, null, null]);
  });

  it('an_unread_option_never_says_best', async () => {
    const view = fixtureView('reveal-unread');
    const unread = view.reveal!.badges.findIndex((b) => b.kind === 'unread');
    expect(unread).toBeGreaterThanOrEqual(0);
    const { root } = await render(view);
    expect(lines(badgesOf(root)[unread])).toEqual([['tier', "Can't read this one"]]);
    // Nor does any other of its set: with one unread, none is marked.
    expect(text(root)).not.toMatch(/best/i);

    // Whatever a view says, an unread option and one that does not fit the
    // item carry no tag, no plate and no pick's edge.
    for (const kind of ['unread', 'no_fit'] as const) {
      const wrong = await render(
        withReveal('reveal-best', (r) => {
          r.badges[1] = { ...r.badges[1], kind, tier: kind === 'unread' ? "Can't read this one" : "Doesn't fit your item", fact: null, target: false };
        }),
      );
      const badge = badgesOf(wrong.root)[1];
      expect(fixtureView('reveal-best').reveal!.badges[1].tag).toBe('Best');
      expect(text(badge), kind).not.toMatch(/best/i);
      expect(badge.querySelector('.plate'), kind).toBeNull();
      expect(badge.dataset.pick, kind).toBe('false');
      expect(badge.querySelector('.edge')!.getAttribute('stroke-width'), kind).toBe('1');
    }
  });

  it('badges_stand_where_rust_placed_them', async () => {
    for (const name of REVEAL_FIXTURE_NAMES) {
      const reveal = fixtureView(name).reveal!;
      const { root } = await render(fixtureView(name));
      const page = root.querySelector<HTMLElement>('.reveal')!;
      expect(page.dataset.place, name).toBe(reveal.place);
      expect(box(page).slice(2), name).toEqual([reveal.width, reveal.height]);
      expect(badgesOf(root).map(box), name).toEqual(reveal.badges.map((b) => [b.left, b.top, b.width, b.height]));
      // The words sit against the edge nearest the option.
      expect(page.dataset.words, name).toBe(reveal.place.endsWith('_right') ? 'left' : 'right');
      // A notch beside the panel alone, on the side the panel is, out to the window's edge.
      for (const [k, badge] of badgesOf(root).entries()) {
        const svg = badge.querySelector<SVGSVGElement>('.shape')!;
        const left = reveal.badges[k].left + parseFloat(svg.style.left);
        const right = left + parseFloat(svg.style.width);
        expect([left, right], name).toEqual([0, reveal.width]);
        expect(svg.getAttribute('aria-hidden'), name).toBe('true');
        const corners = points(badge.querySelector('.ground')!.getAttribute('d')!);
        expect(corners, name).toHaveLength(reveal.notch === 0 ? 4 : 7);
        const tip = corners.find(([, y]) => y === reveal.badges[k].height / 2);
        expect(tip?.[0], name).toBe(reveal.notch === 0 ? undefined : reveal.place === 'panel_right' ? 0 : reveal.width);
      }
    }
    // All four kinds of place are drawn; a fixture has three of them.
    const left = await render(withReveal('reveal-best', (r) => void (r.place = 'row_left')));
    expect(left.root.querySelector<HTMLElement>('.reveal')!.dataset.words).toBe('right');
    expect(points(badgesOf(left.root)[0].querySelector('.ground')!.getAttribute('d')!)).toHaveLength(4);
  });

  it('boxes_are_physical_pixels_over_the_scale', async () => {
    // Rust sizes the boxes in physical pixels at the display's scale.
    const scaled = withReveal('reveal-tie', (r) => {
      r.scale_percent = 150;
      for (const key of ['width', 'height', 'notch'] as const) r[key] = r[key] * 1.5;
      for (const b of r.badges) for (const key of ['left', 'top', 'width', 'height'] as const) b[key] = b[key] * 1.5;
    });
    setPixelRatio(1.5);
    const { root } = await render(scaled);
    const plain = fixtureView('reveal-tie').reveal!;
    const page = root.querySelector<HTMLElement>('.reveal')!;
    expect(box(page).slice(2)).toEqual([plain.width, plain.height]);
    expect(badgesOf(root).map(box)).toEqual(plain.badges.map((b) => [b.left, b.top, b.width, b.height]));
    expect(page.style.getPropertyValue('--zoom')).toBe('1');

    // Windows' text size setting makes a page's pixel larger than the
    // display's scale does. The box stays Rust's: the page is drawn smaller
    // by as much, and follows the ratio when it changes.
    setPixelRatio(3);
    flushSync();
    expect(page.style.getPropertyValue('--zoom')).toBe('0.5');
    setPixelRatio(1.5);
    flushSync();
    expect(page.style.getPropertyValue('--zoom')).toBe('1');
    expect(pageZoom(125, 1.25)).toBe(1);
    expect(pageZoom(100, 2)).toBe(0.5);

    // In a browser the preview keeps the boxes at scale 1, whatever the display.
    vi.spyOn(console, 'info').mockImplementation(() => {});
    setPixelRatio(2);
    const preview = await renderComponent(Reveal, { bridge: previewBridge('', DEFAULT_REVEAL_PREVIEW_VIEW) }, drawn);
    mounted.push(preview);
    expect(preview.root.querySelector<HTMLElement>('.reveal')!.style.getPropertyValue('--zoom')).toBe('1');
  });

  it('the_shape_keeps_whole_lines_and_one_outline', () => {
    const place = { place: 'panel_right', notch: 6, scale_percent: 100 } as const;
    const plain = badgeShape({ width: 92, height: 28 }, place, false);
    expect([plain.left, plain.width, plain.height, plain.line]).toEqual([-6, 98, 28, 1]);
    expect(points(plain.ground)).toEqual([[6, 0], [98, 0], [98, 28], [6, 28], [6, 20], [0, 14], [6, 8]]);
    // The pick: a line of the ground, then its edge of two, all inside the box.
    const pick = badgeShape({ width: 92, height: 28 }, place, true);
    expect(pick.ground).toBe(plain.ground);
    expect(pick.line).toBe(2);
    expect(points(pick.edge).slice(0, 4)).toEqual([[8, 2], [96, 2], [96, 26], [8, 26]]);
    for (const [x, y] of points(pick.edge)) expect(x > 0 && x < 98 && y > 0 && y < 28).toBe(true);
    // The other side mirrors it.
    const mirrored = badgeShape({ width: 92, height: 28 }, { ...place, place: 'panel_left' }, false);
    expect([mirrored.left, mirrored.width]).toEqual([0, 98]);
    expect(points(mirrored.ground)).toEqual(points(plain.ground).map(([x, y]) => [98 - x, y]));
    // A line is whole physical pixels at every display scale, and the pick's stays the heavier.
    for (const scale of [100, 125, 150, 175, 200, 225, 300]) {
      const at = { ...place, scale_percent: scale };
      const thin = (badgeShape({ width: 92, height: 28 }, at, false).line * scale) / 100;
      const thick = (badgeShape({ width: 92, height: 28 }, at, true).line * scale) / 100;
      expect(Math.abs(thin - Math.round(thin)), String(scale)).toBeLessThan(1e-9);
      expect(Math.abs(thick - Math.round(thick)), String(scale)).toBeLessThan(1e-9);
      expect(thick, String(scale)).toBeGreaterThan(thin);
    }
  });

  it('words_that_outgrow_their_box_are_drawn_smaller', () => {
    // One size for the whole set: the least that fits every badge.
    const room = { width: 92, height: 46 };
    expect(fitScale([])).toBe(1);
    expect(fitScale([{ words: { width: 70, height: 36 }, box: room }])).toBe(1);
    // A rounded pixel is no overflow.
    expect(fitScale([{ words: { width: 75, height: 36 }, box: { width: 92, height: 45.6 } }])).toBe(1);
    expect(fitScale([{ words: { width: 148, height: 36 }, box: room }])).toBe(0.5);
    expect(fitScale([{ words: { width: 70, height: 72 }, box: room }])).toBe(0.5);
    expect(fitScale([{ words: { width: 70, height: 36 }, box: room }, { words: { width: 148, height: 36 }, box: room }])).toBe(0.5);
    // Not laid out: nothing to fit.
    expect(fitScale([{ words: { width: 0, height: 0 }, box: { width: 0, height: 0 } }])).toBe(1);
  });

  it('the_page_follows_the_view_and_sends_nothing', async () => {
    const { root, bridge } = await render(fixtureView('reveal-best'));
    const page = root.querySelector<HTMLElement>('.reveal')!;
    expect(page.dataset.state).toBe('badges');
    expect(document.documentElement.dataset.theme).toBe('exile');

    // Another set replaces the badges, and the theme follows the view.
    bridge.pushView({ ...fixtureView('reveal-tie'), theme: 'claude' });
    expect(badgesOf(root).map(lines)).toEqual(fixtureView('reveal-tie').reveal!.badges.map(sent));
    expect(document.documentElement.dataset.theme).toBe('claude');
    bridge.pushView(fixtureView('reveal-reroll'));
    expect(badgesOf(root)).toHaveLength(2);

    // No reveal in the view: nothing is drawn, and nothing of the last set stays.
    bridge.pushView(fixtureView('craft-guiding'));
    expect(page.dataset.state).toBe('empty');
    expect(badgesOf(root)).toHaveLength(0);
    expect(text(root)).toBe('');

    // Nothing to focus, select or click, no live region, no role.
    bridge.pushView(fixtureView('reveal-best'));
    expect(root.querySelectorAll('button, input, select, a, [tabindex], [role], [aria-live]')).toHaveLength(0);
    expect(bridge.calls).toEqual([]);

    // Every other view fixture is an empty page.
    for (const name of FIXTURE_NAMES) {
      const r = await render(fixtureView(name));
      const labelled = (REVEAL_FIXTURE_NAMES as readonly string[]).includes(name);
      expect(r.root.querySelectorAll('.badge').length > 0, name).toBe(labelled);
      expect(r.bridge.calls, name).toEqual([]);
      r.destroy();
      mounted.pop();
    }

    // Before any view: nothing.
    const silent = await renderComponent(Reveal, { bridge: { ...fakeBridge(fixtureView('empty')), start: () => new Promise(() => {}) } }, () => true);
    mounted.push(silent);
    expect(silent.root.querySelector<HTMLElement>('.reveal')!.dataset.state).toBe('none');
    expect(silent.root.querySelectorAll('.badge')).toHaveLength(0);
  });

  it('no_badge_uses_green_and_the_tokens_carry_the_colours', async () => {
    const decode = async (path: string) => new TextDecoder().decode(await readBytes(path)).replace(/\r/g, '');
    const source = await decode('./reveal/Reveal.svelte');
    const style = source.match(/<style>([\s\S]*)<\/style>/)![1].replace(/\/\*[\s\S]*?\*\//g, '');
    const used = [...style.matchAll(/var\((--color-[a-z-]+|--want|--error)\)/g)].map((m) => m[1]);
    // The game lights a row green, so green never means best here; Claude's `--want` is a green.
    expect(new Set(used)).toEqual(
      new Set(['--color-panel-bg', '--color-panel-border', '--color-text-primary', '--color-text-secondary', '--color-warning']),
    );
    // No colour of its own, and nothing moves over the game.
    expect(style).not.toMatch(/#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(/i);
    expect(style).not.toMatch(/transition|animation|box-shadow|blur|gradient|border-radius/);
    // Alegreya Sans alone: no caps face on a badge, in either theme.
    expect(style).not.toMatch(/font-family/);
  });

  it('the_preview_paints_the_scenes', async () => {
    expect(DEFAULT_REVEAL_PREVIEW_VIEW).toBe('reveal-best');
    expect(previewScene('?scene=bright')).toBe('bright');
    expect(previewScene('?scene=dark')).toBe('dark');
    expect(previewScene('?state=reveal-tie&scene=rows')).toBe('rows');
    expect(previewScene('?scene=grey')).toBeNull();
    applyPreview('?scene=rows');
    expect(document.documentElement.dataset.revealPreview).toBe('rows');
    applyPreview('');
    expect(document.documentElement.dataset.revealPreview).toBe('none');

    // The rows: one band per badge, centred on its middle, from the badge
    // toward the panel's side, the first as a row the game lights.
    for (const name of REVEAL_FIXTURE_NAMES) {
      const reveal = fixtureView(name).reveal!;
      const bands = rowBands(reveal);
      expect(bands.map((b) => b.top + b.height / 2), name).toEqual(reveal.badges.map((b) => b.top + b.height / 2));
      expect(bands.map((b) => b.lit), name).toEqual(reveal.badges.map((_, k) => k === 0));
      for (const [k, band] of bands.entries()) {
        const badge = reveal.badges[k];
        // It never runs into the next row.
        if (k > 0) expect(band.top, name).toBeGreaterThan(bands[k - 1].top + bands[k - 1].height);
        // Toward the panel: the left for a `*_right` place, else the right.
        const towardLeft = reveal.place.endsWith('_right');
        expect(towardLeft ? band.left < badge.left : band.left + band.width > badge.left + badge.width, name).toBe(true);
        // In a row the badge lies on its band; beside the panel it does not.
        const under = band.left < badge.left + badge.width && band.left + band.width > badge.left;
        expect(under, name).toBe(reveal.notch === 0);
      }
    }

    // Drawn as plain boxes with no words, under the page, and only for a view with badges.
    vi.spyOn(console, 'info').mockImplementation(() => {});
    const host = document.createElement('div');
    await showRows(previewBridge('?state=reveal-tie', DEFAULT_REVEAL_PREVIEW_VIEW), host);
    expect(host.querySelectorAll('.scene-row')).toHaveLength(3);
    expect(host.querySelectorAll('.scene-row[data-lit="true"]')).toHaveLength(1);
    expect(text(host)).toBe('');
    const empty = document.createElement('div');
    await showRows(previewBridge('?state=craft-guiding', DEFAULT_REVEAL_PREVIEW_VIEW), empty);
    expect(empty.children).toHaveLength(0);
  });

  it('the_page_is_built', async () => {
    const decode = async (path: string) => new TextDecoder().decode(await readBytes(path));
    expect(await decode('../reveal.html')).toContain('<script type="module" src="/src/reveal/main.ts"></script>');
    expect(await decode('../vite.config.ts')).toMatch(/input: \{[^}]*reveal: 'reveal\.html'/);
  });
});
