import { afterEach, describe, expect, it } from 'vitest';
import { fakeBridge, fixtureView, namesOf, render, words } from '../test-support';
import Labels from './Labels.svelte';
import { pageZoom } from './zoom';

let close: (() => void) | null = null;
afterEach(() => {
  close?.();
  close = null;
});

describe('the labels', () => {
  it('every_state_draws_each_box_with_its_words', () => {
    let drawn = 0;
    for (const name of namesOf('labels')) {
      const view = fixtureView(name);
      const page = render(Labels, fakeBridge(view));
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
        expect(box.querySelector('.notch') !== null, `${name} ${k}`).toBe(item.notch !== null);
        expect(box.querySelector('[data-plate]')?.getAttribute('data-plate') ?? null, `${name} ${k}`).toBe(item.tag?.plate ?? null);
      });
      page.close();
    }
    expect(drawn).toBeGreaterThan(30);
  });

  it('without_labels_the_page_is_empty', () => {
    const bridge = fakeBridge(fixtureView('labels-best'));
    const page = render(Labels, bridge);
    close = page.close;
    expect(page.root.querySelectorAll('.label')).toHaveLength(4);
    bridge.push(fixtureView('labels-away'));
    expect(words(page.root)).toBe('');
    expect(page.root.querySelector('.label')).toBeNull();
  });

  it('a_box_is_its_physical_pixels_over_the_scale', () => {
    const view = fixtureView('labels-one-row');
    if (!view.labels) throw new Error('labels-one-row has no labels');
    view.labels.scale_percent = 125;
    view.labels.items[0].width = 120;
    const page = render(Labels, fakeBridge(view));
    close = page.close;
    expect(page.root.querySelector<HTMLElement>('.label')?.style.width).toBe('96px');
  });

  it('the_text_size_setting_is_taken_back', () => {
    expect(pageZoom(125, 1.25)).toBe(1);
    expect(pageZoom(100, 2)).toBe(0.5);
    expect(pageZoom(150, 0)).toBe(1);
  });
});
