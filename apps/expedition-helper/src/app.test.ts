import { afterEach, describe, expect, it } from 'vitest';
import './app.css';
import App from './App.svelte';
import { type FakeBridge, fakeBridge, fakeUpdates, fixtureView, namesOf, render, words } from './test-support';

const nextTurn = () => new Promise((resolve) => setTimeout(resolve));
let close: (() => void) | null = null;

function open(state: string): { root: HTMLElement; bridge: FakeBridge } {
  const bridge = fakeBridge(fixtureView(`window-${state}`));
  const page = render(App, { bridge, updates: fakeUpdates() });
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
        [[r.tag?.text, r.reward.text, ...r.runes], r.value === null ? [] : [r.value, r.detail]]
          .map((cell) => cell.filter(Boolean).join(' '))
          .filter((cell) => cell !== ''),
      );
      expect(rows, name).toEqual(want);
      expect(root.querySelectorAll('tbody [data-plate="filled"]').length, name).toBe(view.last.rows.filter((r) => r.tag?.plate === 'filled').length);

      const { runes } = view.last;
      expect(words(root.querySelector('.every-row')), name).toBe(runes?.every_row ?? '');
      expect([...root.querySelectorAll('.reasons li')].map(words), name).toEqual(runes?.reasons ?? []);
      // The app speaks for itself: no word on the page names a guide.
      expect(words(root), name).not.toMatch(/guide/i);

      expect(get<HTMLInputElement>(root, '#enabled').checked, name).toBe(view.enabled);
      expect(get<HTMLInputElement>(root, '#get-prices').checked, name).toBe(view.prices_on);
      expect(get<HTMLSelectElement>(root, '#league').value, name).toBe(view.league);
      expect([...root.querySelectorAll('#league option')].map(words), name).toEqual(view.leagues);
      expect(words(get(root, 'footer')), name).toContain(`Version ${view.version}`);
      close?.();
    }
  });

  it('a_list_says_what_each_row_passes_on_and_why', () => {
    const headsOf = (root: HTMLElement) => [...root.querySelectorAll('thead th')].map(words);
    // The baseline: a list of which nothing is said of the runes.
    const before = open('best');
    expect(headsOf(before.root)).toEqual(['Reward', 'Value']);
    expect(before.root.querySelector('.runes, .every-row, .reasons')).toBeNull();
    close?.();

    const { root, bridge } = open('runes');
    expect(headsOf(root)).toEqual(['Reward, and what it passes on', 'Value']);
    // The rune of every row above the table; why, under it, and nothing after that.
    const order = [...get(root, '[aria-labelledby="last"]').querySelectorAll(':scope > :is(p, ul, table), .result')];
    expect(order.map((el) => (el.localName === 'table' ? 'table' : el.classList[0]))).toEqual(['result', 'every-row', 'table', 'reasons']);
    // None of it is announced.
    expect(root.querySelectorAll('[role="status"] :is(.every-row, .runes, .reasons)')).toHaveLength(0);

    // Each rune has a line of its own.
    const view = fixtureView('window-runes');
    view.last.rows[1].runes = ['Oath: good to pass on', 'Tidal', 'Moon: risky'];
    bridge.push(view);
    expect([...root.querySelectorAll('tbody tr')[1].querySelectorAll('.runes')].map(words)).toEqual(view.last.rows[1].runes);

    // Every row passes on one rune and nothing else: the rows have no line to announce.
    for (const row of view.last.rows) row.runes = [];
    bridge.push(view);
    expect(headsOf(root)).toEqual(['Reward', 'Value']);
    expect(words(root.querySelector('.every-row'))).toBe(view.last.runes?.every_row);
  });

  it('each_control_sends_its_own_change', () => {
    const { root, bridge } = open('best');
    get<HTMLInputElement>(root, '#enabled').click();
    get<HTMLInputElement>(root, '#get-prices').click();
    const league = get<HTMLSelectElement>(root, '#league');
    pick(league, 'Standard');
    const theme = get<HTMLSelectElement>(root, '#theme');
    pick(theme, 'claude');
    expect(bridge.updates).toEqual([{ enabled: false }, { prices: false }, { league: 'Standard' }, { theme: 'claude' }]);
  });

  it('prices_are_off_until_the_player_turns_them_on', () => {
    const { root, bridge } = open('prices-off');
    const box = get<HTMLInputElement>(root, '#get-prices');
    expect(box.checked).toBe(false);
    expect(bridge.updates).toEqual([]);
    // Nothing went wrong, and the line names the switch as its label does.
    expect(get(root, '.prices').getAttribute('data-warning')).toBe('false');
    const label = words(get(root, 'label[for="get-prices"]'));
    expect(words(get(root, '.prices'))).toContain(`"${label}"`);
    // What it sends, to whom and when, is said before it is turned on.
    const help = words(get(root, `#${box.getAttribute('aria-describedby')}`));
    for (const said of ['web.poecdn.com', 'when turned on, then once at each start', 'Sends nothing about you']) expect(help).toContain(said);
    box.click();
    expect(bridge.updates).toEqual([{ prices: true }]);
  });

  it('a_refused_change_puts_the_control_back', async () => {
    const { root, bridge } = open('best');
    const [box, prices] = [get<HTMLInputElement>(root, '#enabled'), get<HTMLInputElement>(root, '#get-prices')];
    const [league, theme] = [get<HTMLSelectElement>(root, '#league'), get<HTMLSelectElement>(root, '#theme')];
    // The control: an accepted change is left to the next view.
    pick(league, 'Standard');
    await nextTurn();
    expect(league.value).toBe('Standard');

    bridge.accepts = false;
    box.click();
    prices.click();
    pick(league, 'Standard');
    pick(theme, 'claude');
    await nextTurn();
    expect([box.checked, prices.checked, league.value, theme.value]).toEqual([true, true, 'Conquerors of Wraeclast', 'exile']);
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
    for (const id of ['enabled', 'get-prices']) {
      expect(get(root, `#${id}`).getAttribute('role'), id).toBe('switch');
      expect(words(get(root, `#${id}-help`)), id).not.toBe('');
      expect(get(root, `#${id}`).getAttribute('aria-describedby'), id).toBe(`${id}-help`);
    }
    for (const id of ['enabled', 'get-prices', 'league', 'theme']) {
      expect(words(get(root, `label[for="${id}"]`)), id).not.toBe('');
      const { height, minHeight } = getComputedStyle(get(root, `#${id}`));
      expect([height, minHeight], id).toContain('28px');
    }
    // The status line, the prices line, the last list's result and the update lines.
    expect(root.querySelectorAll('[role="status"]')).toHaveLength(4);
    expect(get(root, '.prices').getAttribute('role')).toBe('status');
  });

  it('before_the_first_view_there_is_only_the_title', () => {
    const page = render(App, { bridge: fakeBridge(null), updates: fakeUpdates() });
    close = page.close;
    expect(words(page.root)).toBe('Expedition Helper');
  });
});
