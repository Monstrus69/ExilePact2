import { describe, expect, it } from 'vitest';
import { appSettingsProblems, INSTALL_STATES, UPDATE_STATES, viewProblems } from './ipc';
import { FIXTURES, fixtureUpdates, fixtureView, namesOf, UPDATE_FIXTURES } from './test-support';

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

describe('what the section Updates shows', () => {
  it('every_fixture_is_an_app_settings_view', () => {
    // One for each state of the check, and of the install but for none and ready.
    const installs = INSTALL_STATES.filter((s) => s !== 'none' && s !== 'ready').map((s) => `install-${s}`);
    expect(Object.keys(UPDATE_FIXTURES).sort()).toEqual([...UPDATE_STATES, ...installs].sort());
    for (const [name, json] of Object.entries(UPDATE_FIXTURES)) {
      expect(appSettingsProblems(json), `${name}.json`).toEqual([]);
    }
  });

  it('a_field_too_many_too_few_or_of_another_kind_is_seen', () => {
    const drift = (change: (v: Record<string, any>) => void): string[] => {
      const v = fixtureUpdates('install-downloading') as unknown as Record<string, any>;
      change(v);
      return appSettingsProblems(v);
    };
    expect(drift(() => {})).toEqual([]);
    // A download of unknown size is no fault.
    expect(drift((v) => (v.install.progress.total = null))).toEqual([]);
    expect(drift((v) => delete v.check_updates)).toEqual(['appSettings.check_updates: missing']);
    expect(drift((v) => (v.theme = 'exile'))).toEqual(['appSettings.theme: not in the TypeScript types']);
    expect(drift((v) => (v.update.state = 'done'))).toHaveLength(1);
    expect(drift((v) => (v.update.newer = 2))).toHaveLength(1);
    expect(drift((v) => (v.install.state = 'failing'))).toHaveLength(1);
    expect(drift((v) => (v.install.progress.bytes = -1))).toEqual(['appSettings.install.progress.bytes: expected a whole number from 0']);
  });
});
