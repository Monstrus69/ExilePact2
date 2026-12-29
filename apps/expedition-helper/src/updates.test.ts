import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import App from './App.svelte';
import type { AppSettingsView } from './ipc';
import { fakeBridge, fakeUpdates, type FakeBridge, type FakeUpdates, fixtureUpdates, fixtureView, render, UPDATE_FIXTURES, words } from './test-support';

type Listener = (event: { payload: AppSettingsView }) => void;
const tauri = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: tauri.invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: tauri.listen }));

const { APP_SETTINGS_EVENT, previewUpdates, progressText, tauriUpdates } = await import('./updates');

const nextTurn = () => new Promise((resolve) => setTimeout(resolve));
let close: (() => void) | null = null;

/** The main window of a first start, its section *Updates* in that state. */
function open(settings: AppSettingsView): { root: HTMLElement; bridge: FakeBridge; updates: FakeUpdates } {
  const [bridge, updates] = [fakeBridge(fixtureView('window-prices-off')), fakeUpdates(settings)];
  const page = render(App, { bridge, updates });
  close = page.close;
  return { root: page.root, bridge, updates };
}

afterEach(() => {
  close?.();
  close = null;
});

const get = <T extends Element = HTMLElement>(root: Element, selector: string): T => {
  const el = root.querySelector<T>(selector);
  if (!el) throw new Error(`nothing matches ${selector}`);
  return el;
};
const buttons = (root: Element) => [...root.querySelectorAll('button')].map((b) => `${words(b)}${b.getAttribute('aria-disabled') === 'true' ? ' (rests)' : ''}`);

describe('the section Updates', () => {
  it('every_state_shows_its_lines_and_its_buttons', () => {
    const install = 'Install 1.3.0 and restart';
    const want: Record<string, string[]> = {
      idle: ['Check now'],
      checking: ['Check now (rests)'],
      'up-to-date': ['Check now'],
      available: [install, 'Check now'],
      'no-release': ['Check now'],
      failed: [install, 'Check now'],
      'install-unsigned': ['Check now'],
      'install-downloading': ['Cancel', 'Check now (rests)'],
      'install-verifying': ['Check now (rests)'],
      'install-restarting': ['Check now (rests)'],
      'install-failed': ['Try again', 'Check now'],
    };
    expect(Object.keys(want).sort()).toEqual(Object.keys(UPDATE_FIXTURES).sort());
    for (const name of Object.keys(want)) {
      const settings = fixtureUpdates(name);
      const { root } = open(settings);
      const lines = [...get(root, '[role="status"].lines').querySelectorAll('p')];
      const mark = (failed: boolean) => (failed ? '! ' : '');
      const said = [mark(name === 'failed') + settings.update.text];
      if (name.startsWith('install-')) said.push(mark(name === 'install-failed') + settings.install.text);
      expect(lines.map((p) => words(p).replace(/^!\s*/, '! ')), name).toEqual(said);
      expect(lines.map((p) => p.dataset.warning === 'true'), name).toEqual(said.map((line) => line.startsWith('! ')));
      expect(buttons(root), name).toEqual(want[name]);
      expect(root.querySelectorAll('.button.primary').length, name).toBe(want[name].some((b) => /Install|Try/.test(b)) ? 1 : 0);
      expect(get<HTMLInputElement>(root, '#check-updates').checked, name).toBe(settings.check_updates);
      const newer = settings.update.newer === null ? '' : ', 1.3.0 is available';
      expect(words(get(root, 'footer')), name).toContain(`Version 1.0.0${newer} Created by`);
      close?.();
    }
  });

  it('checks_are_off_until_the_player_turns_them_on', async () => {
    const { root, bridge, updates } = open(fixtureUpdates('idle'));
    const box = get<HTMLInputElement>(root, '#check-updates');
    expect(box.checked).toBe(false);
    expect([box.getAttribute('role'), words(get(root, 'label[for="check-updates"]'))]).toEqual(['switch', 'Automatically check for updates']);
    // Whom it asks, when, and what it does not do is said before.
    const help = words(get(root, `#${box.getAttribute('aria-describedby')}`));
    for (const said of ['GitHub', 'when turned on, at each start, then once a day', 'Downloads nothing until you press', 'only when you press a button here']) {
      expect(help).toContain(said);
    }
    expect([bridge.updates, updates.sent]).toEqual([[], []]);
    box.click();
    expect(bridge.updates).toEqual([{ check_updates: true }]);
    await nextTurn();
    expect(box.checked).toBe(true);
    // Refused: back to what holds.
    updates.push({ ...fixtureUpdates('idle'), check_updates: true });
    bridge.accepts = false;
    box.click();
    await nextTurn();
    expect(box.checked).toBe(true);
    expect(updates.sent).toEqual([]);
  });

  it('each_button_sends_its_command_and_a_resting_one_nothing', () => {
    const { root, updates } = open(fixtureUpdates('available'));
    const press = (name: string) => {
      const button = [...root.querySelectorAll('button')].find((b) => words(b) === name);
      if (!button) throw new Error(`no button ${name}`);
      button.click();
    };
    press('Install 1.3.0 and restart');
    press('Check now');
    updates.push(fixtureUpdates('install-downloading'));
    press('Cancel');
    updates.push(fixtureUpdates('install-failed'));
    press('Try again');
    const sent = ['install_update', 'check_for_updates', 'cancel_update', 'install_update'];
    expect(updates.sent).toEqual(sent);

    // A check with a newer version known: both rest, and neither is `disabled`,
    // which would take the focus away.
    const checking = { ...fixtureUpdates('available'), update: { ...fixtureUpdates('checking').update, newer: '1.3.0' } };
    updates.push(checking);
    expect(buttons(root)).toEqual(['Install 1.3.0 and restart (rests)', 'Check now (rests)']);
    press('Install 1.3.0 and restart');
    press('Check now');
    for (const name of ['install-downloading', 'install-verifying', 'install-restarting']) {
      updates.push(fixtureUpdates(name));
      press('Check now');
    }
    expect(updates.sent).toEqual(sent);
    expect(root.querySelectorAll('button:disabled')).toHaveLength(0);
  });

  it('the_download_shows_its_numbers_and_a_bar_only_with_a_size', () => {
    const downloading = fixtureUpdates('install-downloading');
    const { root, updates } = open(downloading);
    const bar = get<HTMLProgressElement>(root, 'progress');
    expect([bar.value, bar.max, bar.getAttribute('aria-label')]).toEqual([24576, 40067, 'Download']);
    expect(words(get(root, '.download'))).toBe('24 KB of 39 KB Cancel');
    // The numbers run on and are not announced.
    expect(bar.closest('[role="status"]')).toBeNull();
    updates.push({ ...downloading, install: { ...downloading.install, progress: { bytes: 3_460_301, total: null } } });
    expect(root.querySelector('progress')).toBeNull();
    expect(words(get(root, '.download'))).toBe('3.3 MB Cancel');
    expect(progressText({ bytes: 7_025_459, total: 12_897_485 })).toBe('6.7 MB of 12.3 MB');
  });

  it('the_focus_of_a_button_that_goes_away_moves_to_check_now', async () => {
    const { root, updates } = open(fixtureUpdates('available'));
    const checkNow = get<HTMLButtonElement>(root, '#check-now');
    const steps: Array<[string, string, string]> = [
      ['#install', 'install-downloading', '#check-now'],
      ['#cancel', 'available', '#check-now'],
      // The control: one that stays keeps it.
      ['#install', 'failed', '#install'],
      ['#check-now', 'install-verifying', '#check-now'],
    ];
    for (const [from, next, to] of steps) {
      get<HTMLButtonElement>(root, from).focus();
      updates.push(fixtureUpdates(next));
      await nextTurn();
      expect(document.activeElement, `${from}, then ${next}`).toBe(get(root, to));
    }
    expect(checkNow.isConnected).toBe(true);
    // Nor is it taken from anything else on the page.
    updates.push(fixtureUpdates('available'));
    get<HTMLSelectElement>(root, '#theme').focus();
    updates.push(fixtureUpdates('install-downloading'));
    await nextTurn();
    expect(document.activeElement).toBe(get(root, '#theme'));
  });
});

describe('the door of the updates', () => {
  let push: Listener;
  beforeEach(() => {
    vi.resetAllMocks();
    tauri.listen.mockImplementation(async (_event: string, listener: Listener) => {
      push = listener;
      return () => {};
    });
  });

  it('it_delivers_the_answer_then_every_push_and_says_what_drifted', async () => {
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    const seen: string[] = [];
    tauri.invoke.mockResolvedValue(fixtureUpdates('idle'));
    await tauriUpdates().start((v) => seen.push(v.update.state));
    expect(tauri.listen.mock.calls[0][0]).toBe(APP_SETTINGS_EVENT);
    expect(tauri.invoke).toHaveBeenCalledWith('get_app_settings');
    push({ payload: fixtureUpdates('checking') });
    expect(seen).toEqual(['idle', 'checking']);
    expect(warn).not.toHaveBeenCalled();
    push({ payload: { ...fixtureUpdates('idle'), more: 1 } as AppSettingsView });
    expect(warn).toHaveBeenCalledOnce();
    warn.mockRestore();
  });

  it('it_sends_commands_and_logs_a_refusal', async () => {
    const error = vi.spyOn(console, 'error').mockImplementation(() => {});
    tauri.invoke.mockResolvedValueOnce(null).mockRejectedValueOnce('an install is running');
    await tauriUpdates().send('check_for_updates');
    expect(tauri.invoke).toHaveBeenLastCalledWith('check_for_updates');
    expect(error).not.toHaveBeenCalled();
    await tauriUpdates().send('install_update');
    expect(error).toHaveBeenCalledOnce();
    error.mockRestore();
  });

  it('a_preview_shows_the_state_its_query_names', async () => {
    const shown = async (search: string) => {
      let view: AppSettingsView | null = null;
      await previewUpdates(search).start((v) => (view = v));
      return view;
    };
    expect(await shown('?state=updates-install-failed')).toEqual(fixtureUpdates('install-failed'));
    for (const search of ['', '?state=best', '?state=updates-nothing']) expect(await shown(search), search).toEqual(fixtureUpdates('idle'));
  });
});
