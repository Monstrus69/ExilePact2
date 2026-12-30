// The label views `scripts/corner-safety.mjs` measures (`scripts/label-cases.mjs`)
// against what Rust sends: its rounding, and the shape of a view.
import { describe, expect, it } from 'vitest';
import { atScale, LONGEST, LONGEST_RUNES, longest } from '../scripts/label-cases.mjs';
import { type Labels, viewProblems } from './ipc';
import { fixtureView, namesOf } from './test-support';

const sets = (): Array<[string, Labels]> =>
  namesOf('labels').flatMap((name) => {
    const { labels } = fixtureView(name);
    return labels ? [[name, labels] as [string, Labels]] : [];
  });

describe('the label views of corner-safety', () => {
  it('at_full_scale_every_fixture_is_its_own', () => {
    expect(sets().length).toBeGreaterThanOrEqual(18);
    expect(sets().filter(([, labels]) => labels.runes.length > 0).length).toBeGreaterThanOrEqual(6);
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

  /** The numbers of `a_rune_label_is_level_with_its_row_and_right_of_its_value` in `place.rs`: 4, 156 and 46 px by 1.25. */
  it('a_scaled_rune_label_is_rounded_as_rust_rounds_it', () => {
    const { labels } = fixtureView('labels-runes-prices-off');
    if (!labels) throw new Error('labels-runes-prices-off has no labels');
    const { items, runes, window } = atScale(labels, 125);
    expect(runes[0]).toMatchObject({ left: 8 + 225 + 5, width: 195, height: 58 });
    expect(window.width).toBe(8 + 225 + 5 + 195);
    // Each is level with the value label of its row; the first item is the note.
    const middle = (box: { top: number; height: number }) => box.top + Math.floor(box.height / 2);
    expect(runes.map(middle)).toEqual(items.slice(1).map(middle));
  });

  /** `the_box_for_every_row_stands_above_the_column_or_below_it_or_not_at_all` in `place.rs`: 8 px from the nearest rune label. */
  it('the_box_for_every_row_keeps_its_distance', () => {
    const { labels } = fixtureView('labels-runes-fixed');
    if (!labels) throw new Error('labels-runes-fixed has no labels');
    const [box, first] = atScale(labels, 125).runes;
    expect([box.top, box.height, first.top]).toEqual([0, 58, 58 + 10]);

    // Alone, above where a label of one line would be, and under the last row.
    const [label] = labels.items;
    const row = { ...label, top: 54 };
    const alone = { ...labels, window: { ...labels.window, height: 82 }, items: [row], runes: [labels.runes[0]] };
    expect(atScale(alone, 100)).toEqual(alone);
    expect(atScale(alone, 125).runes[0]).toMatchObject({ top: 0, height: 58 });
    expect(atScale(alone, 125).items[0].top).toBe(58 + 10);
    const under = { ...alone, items: [{ ...row, top: 0 }], runes: [{ ...labels.runes[0], top: 36 }] };
    expect(atScale(under, 100)).toEqual(under);
    expect(atScale(under, 125).runes[0].top).toBe(35 + 10);
  });

  it('the_longest_words_make_a_view', () => {
    for (const kind of ['narrow', 'wide', 'runes'] as const) {
      for (const size of ['full', 'small'] as const) {
        const labels = longest(kind, size);
        if (kind === 'runes') {
          expect(labels.runes).toHaveLength(LONGEST_RUNES.length);
          expect(labels.items).toHaveLength(LONGEST_RUNES.length - 1);
          expect(labels.runes[0]).toMatchObject(size === 'small' ? { left: 5 + 83 + 4, width: 134, height: 40 } : { left: 106, width: 156, height: 46 });
        } else {
          expect(labels.items).toHaveLength(LONGEST[kind].length);
          expect(labels.runes).toEqual([]);
        }
        expect(viewProblems({ ...fixtureView('labels-best'), labels }), `${kind} ${size}`).toEqual([]);
      }
    }
  });
});
