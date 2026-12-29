import { describe, expect, it } from 'vitest';
import { viewProblems } from './ipc';
import { FIXTURES, fixtureView, namesOf } from './test-support';

describe('the TypeScript view', () => {
  it('every_fixture_is_a_view', () => {
    expect(namesOf('window').length).toBeGreaterThanOrEqual(20);
    expect(namesOf('labels').length).toBeGreaterThanOrEqual(13);
    expect(namesOf('window').length + namesOf('labels').length).toBe(Object.keys(FIXTURES).length);
    for (const [name, json] of Object.entries(FIXTURES)) {
      expect(viewProblems(json), `${name}.json`).toEqual([]);
    }
  });

  it('a_field_too_many_too_few_or_of_another_kind_is_seen', () => {
    const drift = (change: (v: Record<string, any>) => void): string[] => {
      const v = fixtureView('labels-highest-known') as unknown as Record<string, any>;
      change(v);
      return viewProblems(v);
    };
    expect(drift(() => {})).toEqual([]);
    expect(drift((v) => delete v.league)).toEqual(['view.league: missing']);
    expect(drift((v) => delete v.prices_on)).toEqual(['view.prices_on: missing']);
    expect(drift((v) => (v.prices_on = 'true'))).toEqual(['view.prices_on: expected a boolean']);
    expect(drift((v) => (v.hotkey = 'Ctrl+D'))).toEqual(['view.hotkey: not in the TypeScript types']);
    expect(drift((v) => (v.theme = 'steel'))).toEqual(['view.theme: expected exile or claude']);
    expect(drift((v) => (v.labels.items[1].tag.plate = 'gold'))).toEqual(['view.labels.items[1].tag.plate: expected filled or outlined']);
    expect(drift((v) => (v.labels.items[0].lines[0].parts[0].tone = 'loud'))).toHaveLength(1);
    expect(drift((v) => (v.labels.items[0].top = -1))).toHaveLength(1);
    // A window left of the main display is no fault.
    expect(drift((v) => (v.labels.window.left = -3440))).toEqual([]);
    expect(drift((v) => (v.last.rows[0].value = 3))).toHaveLength(1);
    expect(viewProblems(null)).toEqual(['view: expected an object']);
  });
});
