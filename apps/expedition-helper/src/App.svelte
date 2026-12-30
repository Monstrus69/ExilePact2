<script lang="ts">
  // The main window (`ui-design.md` § "Main window"): the two switches, the
  // league and where the prices are from, then the last list in words, then the
  // updates (`UpdatesSection.svelte`). Every sentence but the labels of the
  // controls and their help is Rust's. Exile's look, its frame and masonry
  // included, is `steel.css`; the rules here are Claude's and the layout both
  // share.
  import { onMount } from 'svelte';
  import type { Bridge } from './bridge';
  import type { AppSettingsView, SettingsPatch, Theme, View } from './ipc';
  import TagPlate from './TagPlate.svelte';
  import { applyTheme } from './theme';
  import type { Updates } from './updates';
  import UpdatesSection from './UpdatesSection.svelte';

  let { bridge, updates }: { bridge: Bridge; updates: Updates } = $props();

  let view = $state<View | null>(null);
  let appSettings = $state<AppSettingsView | null>(null);

  /** What the last list says of the runes, but for the rows' own lines. */
  const runes = $derived(view?.last.runes ?? null);

  $effect(() => {
    applyTheme(document.documentElement, view?.theme);
  });

  onMount(() => {
    let live = true;
    const stops: Array<() => void> = [];
    for (const started of [bridge.start((next) => (view = next)), updates.start((next) => (appSettings = next))]) {
      started.then(
        (off) => {
          if (live) stops.push(off);
          else off();
        },
        (error) => console.error('expedition-helper: the bridge did not start', error),
      );
    }
    return () => {
      live = false;
      for (const stop of stops) stop();
    };
  });

  /** Sends a control's change; a refused one puts the control back to what holds. */
  async function change(patch: SettingsPatch, putBack: (view: View) => void) {
    if (!(await bridge.update(patch)) && view) putBack(view);
  }

  function onSwitch(event: Event & { currentTarget: HTMLInputElement }) {
    const box = event.currentTarget;
    void change({ enabled: box.checked }, (v) => (box.checked = v.enabled));
  }

  function onPrices(event: Event & { currentTarget: HTMLInputElement }) {
    const box = event.currentTarget;
    void change({ prices: box.checked }, (v) => (box.checked = v.prices_on));
  }

  function onLeague(event: Event & { currentTarget: HTMLSelectElement }) {
    const select = event.currentTarget;
    void change({ league: select.value }, (v) => (select.value = v.league));
  }

  function onTheme(event: Event & { currentTarget: HTMLSelectElement }) {
    const select = event.currentTarget;
    void change({ theme: select.value as Theme }, (v) => (select.value = v.theme));
  }
</script>

<div class="app">
  <div class="frame" aria-hidden="true"></div>
  <div class="body">
    <header>
      <h1>Expedition Helper</h1>
      <p class="status" role="status" data-warning={view?.status.warning ?? false}>{view?.status.text ?? ''}</p>
    </header>

    {#if view}
      <main>
        <section aria-label="Settings">
          <div class="control">
            <label for="enabled">Label the combinations</label>
            <input id="enabled" class="switch" type="checkbox" role="switch" checked={view.enabled} aria-describedby="enabled-help" onchange={onSwitch} />
          </div>
          <p class="help" id="enabled-help">When a list opens at an Expedition Remnant. Off: the app does not look at the screen.</p>

          <div class="control">
            <label for="get-prices">Get prices</label>
            <input id="get-prices" class="switch" type="checkbox" role="switch" checked={view.prices_on} aria-describedby="get-prices-help" onchange={onPrices} />
          </div>
          <p class="help" id="get-prices-help">Asks GGG's public exchange data (web.poecdn.com) when turned on, then once at each start. Sends nothing about you, the game or the screen.</p>

          <div class="control">
            <label for="league">League</label>
            <select id="league" value={view.league} aria-describedby="prices" onchange={onLeague}>
              {#each view.leagues as league (league)}
                <option value={league}>{league}</option>
              {/each}
            </select>
          </div>
          <p class="prices" id="prices" role="status" data-warning={view.prices.warning}>{view.prices.text}</p>
        </section>

        <section aria-labelledby="last">
          <h2 id="last">Last list</h2>
          <div role="status">
            <p class="result" data-warning={view.last.result.warning}>{view.last.result.text}</p>
            {#if view.last.because !== null}<p class="because">{view.last.because}</p>{/if}
          </div>
          {#if runes !== null && runes.every_row !== null}<p class="every-row">{runes.every_row}</p>{/if}
          {#if view.last.rows.length > 0}
            <table>
              <thead>
                <tr><th scope="col">{view.last.rows.some((row) => row.runes.length > 0) ? 'Reward, and what it passes on' : 'Reward'}</th><th scope="col">Value</th></tr>
              </thead>
              <tbody>
                {#each view.last.rows as row, k (k)}
                  <tr>
                    <td data-warning={row.reward.warning} colspan={row.value === null ? 2 : 1}>
                      {#if row.tag}<TagPlate tag={row.tag} />{/if}
                      {row.reward.text}
                      {#each row.runes as rune, i (i)}<span class="runes">{rune}</span>{' '}{/each}
                    </td>
                    {#if row.value !== null}
                      <td>
                        {row.value}
                        {#if row.detail !== null}<span class="detail">{row.detail}</span>{/if}
                      </td>
                    {/if}
                  </tr>
                {/each}
              </tbody>
            </table>
          {/if}
          {#if runes !== null && runes.reasons.length > 0}
            <ul class="reasons">
              {#each runes.reasons as reason, i (i)}<li>{reason}</li>{/each}
            </ul>
          {/if}
          {#if runes !== null && runes.advice !== null}<p class="advice">{runes.advice}</p>{/if}
        </section>

        {#if appSettings}<UpdatesSection settings={appSettings} {updates} {bridge} />{/if}
      </main>

      <footer>
        <div class="control">
          <label for="theme">Theme</label>
          <select id="theme" value={view.theme} onchange={onTheme}>
            <option value="exile">Exile</option>
            <option value="claude">Claude</option>
          </select>
        </div>
        <span>Version {view.version}{appSettings?.update.newer ? `, ${appSettings.update.newer} is available` : ''}</span>
        <span>Created by ST4H</span>
      </footer>
    {/if}
  </div>
</div>

<style>
  .app {
    height: 100%;
    overflow-wrap: anywhere;
  }

  /* Exile's alone. */
  .frame {
    display: none;
  }

  .body {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  header,
  footer {
    flex: none;
    padding: calc(var(--space-unit) * 3) calc(var(--space-unit) * 4);
  }

  /* The one part that scrolls. */
  main {
    flex: 1 1 auto;
    min-height: 0;
    padding: 0 calc(var(--space-unit) * 4);
    overflow-y: auto;
    scroll-padding: var(--space-unit);
  }

  /* What is global from here on is for `UpdatesSection.svelte` too. */
  :global(section) {
    padding: calc(var(--space-unit) * 3) 0;
    border-top: var(--border-width) solid var(--color-panel-divider);
  }

  :global(:is(h1, h2, p)) {
    margin: 0;
    text-wrap: pretty;
  }

  :global(:is(h1, h2)) {
    font-family: var(--font-family-caps);
    font-weight: 700;
    letter-spacing: 0.02em;
  }

  h1 {
    font-size: 22px;
    line-height: 28px;
  }

  :global(h2) {
    margin-bottom: var(--space-unit);
    font-size: var(--size-title);
    line-height: var(--line-title);
  }

  /* A control's label at the left, the control at the right end; at a large
     text size the control goes under its label. */
  :global(.control) {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0 calc(var(--space-unit) * 3);
  }

  :global(.control label) {
    font-weight: 500;
  }

  /* Under the help of the one above it. */
  :global(.help + .control) {
    margin-top: calc(var(--space-unit) * 3);
  }

  .prices {
    margin-top: calc(var(--space-unit) * 1.5);
  }

  .prices,
  :global(.help),
  .because,
  .every-row,
  .reasons,
  .advice,
  table {
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  :global(.help),
  .because,
  .detail,
  .runes,
  .advice,
  footer {
    color: var(--color-text-secondary);
  }

  .result {
    font-weight: 500;
  }

  table {
    width: 100%;
    margin-top: calc(var(--space-unit) * 2);
    border-collapse: collapse;
  }

  th,
  td {
    padding: var(--space-unit) 0;
    text-align: left;
    vertical-align: top;
  }

  td {
    border-top: var(--border-width) solid var(--color-panel-divider);
  }

  /* The value's column is as wide as its words, and the reward has the rest. */
  :is(th, td):nth-child(2) {
    width: 1%;
    padding-left: calc(var(--space-unit) * 4);
    white-space: nowrap;
  }

  th {
    padding-top: 0;
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    font-weight: 500;
    line-height: var(--line-caption);
  }

  td > :global([data-plate]) {
    margin-right: 2px;
  }

  .detail,
  .runes {
    display: block;
  }

  .reasons {
    margin: calc(var(--space-unit) * 2) 0 0;
    padding: 0;
    list-style: none;
  }

  .reasons li + li,
  .advice {
    margin-top: var(--space-unit);
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0 calc(var(--space-unit) * 4);
    border-top: var(--border-width) solid var(--color-panel-divider);
    font-size: var(--size-caption);
    line-height: var(--line-caption);
  }

  footer select {
    font-size: var(--size-step);
  }

  /* Too low for a fixed title and foot (a large text size makes the page's
     pixel larger): everything scrolls as one. */
  @media (max-height: 420px) {
    .body {
      display: block;
      overflow-y: auto;
      scroll-padding: var(--space-unit);
    }

    main {
      overflow: visible;
    }
  }

  @media (max-width: 300px) {
    :is(th, td):nth-child(2) {
      width: 45%;
      white-space: normal;
    }
  }
</style>
