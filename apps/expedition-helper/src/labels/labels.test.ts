import { flushSync } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Label } from '../ipc';
import { fakeBridge, fixtureView, namesOf, render, words } from '../test-support';
import Labels from './Labels.svelte';
import { fitScale, labelShape, pageZoom, unitOf } from './shape';

let close: (() => void) | null = null;
afterEach(() => {
  close?.();
  close = null;
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe('the labels', () => {
  it('every_state_draws_each_box_with_its_words', () => {
    let drawn = 0;
    for (const name of namesOf('labels')) {
      const view = fixtureView(name);
      const page = render(Labels, { bridge: fakeBridge(view) });
      const boxes = [...page.root.querySelectorAll<HTMLElement>('.label')];
      const items = view.labels?.items ?? [];
      expect(boxes.length, name).toBe(items.length);
      drawn += boxes.length;
      boxes.forEach((box, k) => {
        const item = items[k];
        const lines = [...(item.tag ? [item.tag.text] : []), ...item.lines.map((l) => l.parts.map((p) => p.text).join(''))];
        expect([...box.querySelectorAll('p')].map(words), `${name} ${k}`).toEqual(lines);
        expect([box.style.left, box.style.top, box.style.width, box.style.height], `${name} ${k}`).toEqual(
          [item.left, item.top, item.width, item.height].map((n) => `${n}px`),
        );
        expect([box.dataset.tagged, box.dataset.row], `${name} ${k}`).toEqual([String(item.tag !== null), String(item.notch !== null)]);
        const tones = item.lines.flatMap((l) => l.parts.map((p) => p.tone));
        expect([...box.querySelectorAll('[data-tone]')].map((el) => el.getAttribute('data-tone')), `${name} ${k}`).toEqual(tones);
        expect(box.querySelector('[data-plate]')?.getAttribute('data-plate') ?? null, `${name} ${k}`).toBe(item.tag?.plate ?? null);
      });
      page.close();
    }
    expect(drawn).toBeGreaterThan(30);
  });

  it('a_rune_label_is_a_plain_box_with_its_words', () => {
    let drawn = 0;
    for (const name of namesOf('labels')) {
      const view = fixtureView(name);
      const page = render(Labels, { bridge: fakeBridge(view) });
      const boxes = [...page.root.querySelectorAll<HTMLElement>('.rune')];
      const runes = view.labels?.runes ?? [];
      expect(boxes.length, name).toBe(runes.length);
      drawn += boxes.length;
      boxes.forEach((box, k) => {
        const rune = runes[k];
        expect([...box.querySelectorAll('p')].map(words), `${name} ${k}`).toEqual(rune.lines.map((l) => l.parts.map((p) => p.text).join('')));
        expect([box.style.left, box.style.top, box.style.width, box.style.height], `${name} ${k}`).toEqual(
          [rune.left, rune.top, rune.width, rune.height].map((n) => `${n}px`),
        );
        const tones = rune.lines.flatMap((l) => l.parts.map((p) => p.tone));
        expect([...box.querySelectorAll('[data-tone]')].map((el) => el.getAttribute('data-tone')), `${name} ${k}`).toEqual(tones);
        // Nothing of what marks a price: no edge, no notch, no plate.
        expect(box.querySelector('svg, [data-plate]'), `${name} ${k}`).toBeNull();
      });
      page.close();
    }
    expect(drawn).toBeGreaterThan(30);
  });

  it('the_value_labels_are_drawn_the_same_with_runes_and_without', () => {
    const drawn = (runes: boolean) => {
      const view = fixtureView('labels-runes');
      if (view.labels && !runes) view.labels.runes = [];
      const page = render(Labels, { bridge: fakeBridge(view) });
      const labels = [...page.root.querySelectorAll('.label')].map((el) => el.outerHTML);
      const count = page.root.querySelectorAll('.rune').length;
      page.close();
      return { labels, count };
    };
    const [without, withRunes] = [drawn(false), drawn(true)];
    expect([without.count, withRunes.count, withRunes.labels.length]).toEqual([0, 7, 7]);
    expect(withRunes.labels).toEqual(without.labels);
  });

  it('each_column_is_fitted_by_its_own_words', () => {
    // jsdom lays nothing out, so the words get their widths here.
    const widths = { label: 0, rune: 0 };
    vi.stubGlobal(
      'ResizeObserver',
      class {
        observe() {}
        disconnect() {}
      },
    );
    vi.spyOn(HTMLElement.prototype, 'offsetWidth', 'get').mockImplementation(function (this: HTMLElement) {
      return this.closest('.rune') ? widths.rune : widths.label;
    });
    const fits = (label: number, rune: number) => {
      Object.assign(widths, { label, rune });
      const page = render(Labels, { bridge: fakeBridge(fixtureView('labels-runes')) });
      flushSync();
      const fitOf = (selector: string) => [...new Set([...page.root.querySelectorAll<HTMLElement>(selector)].map((el) => el.style.getPropertyValue('--fit')))];
      const out = [fitOf('.label'), fitOf('.rune')];
      page.close();
      return out;
    };
    // The rooms are 96 and 156 px wide, less 9 at each side.
    expect(fits(78, 138)).toEqual([['1'], ['1']]);
    expect(fits(78, 276)).toEqual([['1'], ['0.5']]);
    expect(fits(156, 138)).toEqual([['0.5'], ['1']]);
  });

  it('without_labels_the_page_is_empty', () => {
    const bridge = fakeBridge(fixtureView('labels-best'));
    const page = render(Labels, { bridge });
    close = page.close;
    expect(page.root.querySelectorAll('.label')).toHaveLength(4);
    bridge.push(fixtureView('labels-away'));
    expect(words(page.root)).toBe('');
    expect(page.root.querySelector('.label, .rune')).toBeNull();
  });

  it('a_box_is_its_physical_pixels_over_the_scale', () => {
    const view = fixtureView('labels-one-row');
    if (!view.labels) throw new Error('labels-one-row has no labels');
    view.labels.scale_percent = 125;
    view.labels.items[0].width = 120;
    view.labels.runes = [{ left: 133, top: 0, width: 195, height: 35, lines: [{ parts: [{ text: 'Tidal', tone: 'note' }] }] }];
    const page = render(Labels, { bridge: fakeBridge(view) });
    close = page.close;
    expect(page.root.querySelector<HTMLElement>('.label')?.style.width).toBe('96px');
    expect(page.root.querySelector<HTMLElement>('.rune')?.style.width).toBe('156px');
  });

  it('a_label_and_its_notch_are_one_shape', () => {
    const label: Label = { left: 6, top: 0, width: 96, height: 28, notch: { depth: 6, at: 14 }, tag: null, lines: [] };
    const plain = labelShape(label, 100);
    expect([plain.left, plain.width, plain.height, plain.line]).toEqual([-6, 102, 28, 1]);
    expect(plain.ground).toBe('M6 0L102 0L102 28L6 28L6 20L0 14L6 8Z');
    // The edge runs inside the ground, half its width from the rim.
    expect(plain.edge.startsWith('M6.5 0.5L101.5 0.5L101.5 27.5L6.5 27.5L')).toBe(true);

    // The tagged one's is twice as heavy, with a pixel of the ground around it.
    const tagged = labelShape({ ...label, tag: { text: 'Best', plate: 'filled' } }, 100);
    expect([tagged.line, tagged.ground]).toEqual([2, plain.ground]);
    expect(tagged.edge.startsWith('M8 2L100 2L100 26L8 26L')).toBe(true);

    // The note belongs to no row.
    const note = labelShape({ ...label, notch: null }, 100);
    expect([note.left, note.width, note.ground]).toEqual([0, 96, 'M0 0L96 0L96 28L0 28Z']);
  });

  it('an_edge_is_whole_pixels_at_every_scale', () => {
    const label: Label = { left: 8, top: 0, width: 120, height: 35, notch: { depth: 8, at: 17 }, tag: null, lines: [] };
    const tagged: Label = { ...label, tag: { text: 'Best', plate: 'filled' } };
    for (const [percent, one, two] of [
      [75, 1, 2],
      [100, 1, 2],
      [125, 1, 3],
      [150, 2, 3],
      [200, 2, 4],
    ]) {
      expect(labelShape(label, percent).line * (percent / 100), `${percent}`).toBeCloseTo(one);
      expect(labelShape(tagged, percent).line * (percent / 100), `${percent}`).toBeCloseTo(two);
    }
  });

  it('words_wider_than_their_box_make_the_whole_set_smaller', () => {
    expect(fitScale(157, 162)).toBe(1);
    expect(fitScale(163, 162)).toBe(1);
    expect(fitScale(324, 162)).toBe(0.5);
    // Before the page is laid out there is nothing to fit.
    expect(fitScale(0, 162)).toBe(1);
    expect([unitOf('full'), unitOf('small') * 14]).toEqual([1, 12]);
  });

  it('the_text_size_setting_is_taken_back', () => {
    expect(pageZoom(125, 1.25)).toBe(1);
    expect(pageZoom(100, 2)).toBe(0.5);
    expect(pageZoom(150, 0)).toBe(1);
  });
});
