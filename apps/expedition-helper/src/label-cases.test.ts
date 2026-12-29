// The label views `scripts/corner-safety.mjs` measures (`scripts/label-cases.mjs`)
// against what Rust sends: its rounding, and the shape of a view.
import { describe, expect, it } from 'vitest';
import { atScale, LONGEST, longest } from '../scripts/label-cases.mjs';
import { type Labels, viewProblems } from './ipc';
import { fixtureView, namesOf } from './test-support';

const sets = (): Array<[string, Labels]> =>
  namesOf('labels').flatMap((name) => {
    const { labels } = fixtureView(name);
    return labels ? [[name, labels] as [string, Labels]] : [];
  });

describe('the label views of corner-safety', () => {
  it('at_full_scale_every_fixture_is_its_own', () => {
    expect(sets().length).toBeGreaterThanOrEqual(12);
    for (const [name, labels] of sets()) expect(atScale(labels, 100), name).toEqual(labels);
  });

  /** The numbers of `lengths_follow_the_displays_scale` in `place.rs`: 180, 28 and 46 px, the notch's 6 and the gap's 8, by 1.25. */
  it('a_scaled_set_is_rounded_as_rust_rounds_it', () => {
    const { labels } = fixtureView('labels-highest-known');
    if (!labels) throw new Error('labels-highest-known has no labels');
    const [note, tagged, row] = atScale(labels, 125).items;
    expect([row.width, note.height, row.height, tagged.height]).toEqual([225, 35, 35, 58]);
    expect(row.notch).toEqual({ depth: 8, at: 17 });
    expect(tagged.top - note.top).toBe(35 + 10);
  });

  /** The numbers of `rows_too_close_together_get_the_small_set_or_none` in `place.rs`. */
  it('the_small_set_is_six_sevenths', () => {
    const { items, window } = longest('wide', 'small');
    expect(items[0]).toMatchObject({ left: 5, width: 155, height: 40, notch: { depth: 5, at: 20 } });
    expect(items[5]).toMatchObject({ height: 24 });
    expect(window.width).toBe(160);
  });

  it('the_longest_words_make_a_view', () => {
    for (const width of ['narrow', 'wide'] as const) {
      for (const size of ['full', 'small'] as const) {
        const labels = longest(width, size);
        expect(labels.items).toHaveLength(LONGEST[width].length);
        expect(viewProblems({ ...fixtureView('labels-best'), labels }), `${width} ${size}`).toEqual([]);
      }
    }
  });
});
