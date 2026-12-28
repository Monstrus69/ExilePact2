<script lang="ts">
  // The main window (`ui-design.md` § "Main window"), with plain controls.
  // Every sentence but the labels of the controls and their help is Rust's.
  import { onMount } from 'svelte';
  import type { Bridge } from './bridge';
  import type { SettingsPatch, Theme, View } from './ipc';
  import TagPlate from './TagPlate.svelte';
  import { applyTheme } from './theme';

  let { bridge }: { bridge: Bridge } = $props();

  let view = $state<View | null>(null);

  $effect(() => {
    applyTheme(document.documentElement, view?.theme);
  });

  onMount(() => {
    let live = true;
    let stop: (() => void) | null = null;
    bridge
      .start((next) => {
        view = next;
      })
      .then(
        (off) => {
          if (live) stop = off;
          else off();
        },
        (error) => console.error('expedition-helper: the bridge did not start', error),
      );
    return () => {
      live = false;
      stop?.();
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
  <header>
    <h1>Expedition Helper</h1>
    <p class="status" role="status" data-warning={view?.status.warning ?? false}>{view?.status.text ?? ''}</p>
  </header>

  {#if view}
    <main>
      <section aria-label="Settings">
        <div class="switch">
          <input id="enabled" type="checkbox" role="switch" checked={view.enabled} aria-describedby="enabled-help" onchange={onSwitch} />
          <label for="enabled">Label the combinations</label>
        </div>
        <p class="help" id="enabled-help">When a list opens at an Expedition Remnant. Off: the app does not look at the screen.</p>

        <div class="pick">
          <label for="league">League</label>
          <select id="league" value={view.league} aria-describedby="prices prices-help" onchange={onLeague}>
            {#each view.leagues as league (league)}
              <option value={league}>{league}</option>
            {/each}
          </select>
        </div>
        <p class="prices" id="prices" data-warning={view.prices.warning}>{view.prices.text}</p>
        <p class="help" id="prices-help">Asked for once, at the start, from GGG's exchange data (web.poecdn.com).</p>
      </section>

      <section aria-labelledby="last">
        <h2 id="last">Last list</h2>
        <div role="status">
          <p class="result" data-warning={view.last.result.warning}>{view.last.result.text}</p>
          {#if view.last.because !== null}<p class="because">{view.last.because}</p>{/if}
        </div>
        {#if view.last.rows.length > 0}
          <table>
            <thead>
              <tr><th scope="col">Reward</th><th scope="col">Value</th></tr>
            </thead>
            <tbody>
              {#each view.last.rows as row, k (k)}
                <tr>
                  <td data-warning={row.reward.warning} colspan={row.value === null ? 2 : 1}>
                    {#if row.tag}<TagPlate tag={row.tag} />{/if}
                    {row.reward.text}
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
      </section>
    </main>

    <footer>
      <div class="pick">
        <label for="theme">Theme</label>
        <select id="theme" value={view.theme} onchange={onTheme}>
          <option value="exile">Exile</option>
          <option value="claude">Claude</option>
        </select>
      </div>
      <span>Version {view.version}</span>
      <span>Created by ST4H</span>
    </footer>
  {/if}
</div>

<style>
  .app {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow-wrap: anywhere;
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
  }

  section {
    padding: calc(var(--space-unit) * 3) 0;
    border-top: var(--border-width) solid var(--color-panel-divider);
  }

  h1,
  h2,
  p {
    margin: 0;
  }

  h1,
  h2 {
    font-family: var(--font-family-caps);
    font-weight: 600;
  }

  h1 {
    font-size: 22px;
    line-height: 30px;
  }

  h2 {
    font-size: var(--size-title);
    line-height: var(--line-title);
  }

  .switch,
  .pick {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: calc(var(--space-unit) * 2);
  }

  section .pick {
    margin-top: calc(var(--space-unit) * 3);
  }

  .prices {
    margin-top: calc(var(--space-unit) * 2);
  }

  .prices,
  .help,
  .because,
  table {
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .help,
  .because,
  .detail,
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
    border-top: var(--border-width) solid var(--color-panel-divider);
    text-align: left;
    vertical-align: top;
  }

  th + th,
  td + td {
    padding-left: calc(var(--space-unit) * 3);
  }

  th {
    color: var(--color-text-secondary);
    font-size: var(--size-caption);
    font-weight: 500;
    line-height: var(--line-caption);
  }

  .detail {
    display: block;
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-unit) calc(var(--space-unit) * 4);
    border-top: var(--border-width) solid var(--color-panel-divider);
    font-size: var(--size-caption);
    line-height: var(--line-caption);
  }
</style>
