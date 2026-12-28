import { afterEach, describe, expect, it } from 'vitest';
import './app.css';
import App from './App.svelte';
import { type FakeBridge, fakeBridge, fixtureView, namesOf, render, words } from './test-support';

const nextTurn = () => new Promise((resolve) => setTimeout(resolve));
let close: (() => void) | null = null;

function open(state: string): { root: HTMLElement; bridge: FakeBridge } {
  const bridge = fakeBridge(fixtureView(`window-${state}`));
  const page = render(App, bridge);
  close = page.close;
  return { root: page.root, bridge };
}

afterEach(() => {
  close?.();
  close = null;
});

/** Picks `value` in a select, as a person does. */
function pick(select: HTMLSelectElement, value: string) {
  select.value = value;
  select.dispatchEvent(new Event('change', { bubbles: true }));
}

const get = <T extends Element>(root: Element, selector: string): T => {
  const el = root.querySelector<T>(selector);
  if (!el) throw new Error(`nothing matches ${selector}`);
  return el;
};

describe('the main window', () => {
  it('every_state_shows_every_word_of_its_view', () => {
    for (const name of namesOf('window')) {
      const view = fixtureView(name);
      const { root } = open(name.slice('window-'.length));
      const status = get(root, '.status');
      expect(words(status), name).toBe(view.status.text);
      expect(status.getAttribute('data-warning'), name).toBe(String(view.status.warning));
      expect(words(get(root, '.prices')), name).toBe(view.prices.text);
      expect(get(root, '.prices').getAttribute('data-warning'), name).toBe(String(view.prices.warning));
      expect(words(get(root, '.result')), name).toBe(view.last.result.text);
      expect(words(root.querySelector('.because')), name).toBe(view.last.because ?? '');

      const rows = [...root.querySelectorAll('tbody tr')].map((tr) => [...tr.querySelectorAll('td')].map(words));
      const want = view.last.rows.map((r) =>
        [[r.tag?.text, r.reward.text], r.value === null ? [] : [r.value, r.detail]]
          .map((cell) => cell.filter(Boolean).join(' '))
          .filter((cell) => cell !== ''),
      );
      expect(rows, name).toEqual(want);
      expect(root.querySelectorAll('tbody [data-plate="filled"]').length, name).toBe(view.last.rows.filter((r) => r.tag?.plate === 'filled').length);

      expect(get<HTMLInputElement>(root, '#enabled').checked, name).toBe(view.enabled);
      expect(get<HTMLSelectElement>(root, '#league').value, name).toBe(view.league);
      expect([...root.querySelectorAll('#league option')].map(words), name).toEqual(view.leagues);
      expect(words(get(root, 'footer')), name).toContain(`Version ${view.version}`);
      close?.();
    }
  });

  it('each_control_sends_its_own_change', () => {
    const { root, bridge } = open('best');
    get<HTMLInputElement>(root, '#enabled').click();
    const league = get<HTMLSelectElement>(root, '#league');
    pick(league, 'Standard');
    const theme = get<HTMLSelectElement>(root, '#theme');
    pick(theme, 'claude');
    expect(bridge.updates).toEqual([{ enabled: false }, { league: 'Standard' }, { theme: 'claude' }]);
  });

  it('a_refused_change_puts_the_control_back', async () => {
    const { root, bridge } = open('best');
    const [box, league, theme] = [get<HTMLInputElement>(root, '#enabled'), get<HTMLSelectElement>(root, '#league'), get<HTMLSelectElement>(root, '#theme')];
    // The control: an accepted change is left to the next view.
    pick(league, 'Standard');
    await nextTurn();
    expect(league.value).toBe('Standard');

    bridge.accepts = false;
    box.click();
    pick(league, 'Standard');
    pick(theme, 'claude');
    await nextTurn();
    expect([box.checked, league.value, theme.value]).toEqual([true, 'Conquerors of Wraeclast', 'exile']);
  });

  it('a_new_view_is_drawn_and_sets_the_theme', () => {
    const { root, bridge } = open('best');
    expect(document.documentElement.dataset.theme).toBe('exile');
    bridge.push({ ...fixtureView('window-off'), theme: 'claude' });
    expect(document.documentElement.dataset.theme).toBe('claude');
    expect(get<HTMLInputElement>(root, '#enabled').checked).toBe(false);
    expect(words(get(root, '.status'))).toBe('Off: the app is not looking at the screen.');
  });

  it('the_controls_are_native_and_named', () => {
    const { root } = open('best');
    expect(get(root, '#enabled').getAttribute('role')).toBe('switch');
    for (const id of ['enabled', 'league', 'theme']) {
      expect(words(get(root, `label[for="${id}"]`)), id).not.toBe('');
      const { height, minHeight } = getComputedStyle(get(root, `#${id}`));
      expect([height, minHeight], id).toContain('28px');
    }
    expect(root.querySelectorAll('[role="status"]')).toHaveLength(2);
  });

  it('before_the_first_view_there_is_only_the_title', () => {
    const page = render(App, fakeBridge(null));
    close = page.close;
    expect(words(page.root)).toBe('Expedition Helper');
  });
});
