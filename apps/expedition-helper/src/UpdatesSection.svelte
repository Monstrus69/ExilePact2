<script lang="ts">
  // The section *Updates* (`ui-design.md` § "Updates"): the switch, the lines of
  // the check and the install, the download and the buttons. The lines and the
  // install button's words are Rust's. A button that rests while something runs
  // keeps its place and the focus, and a press of it sends nothing.
  import { tick } from 'svelte';
  import type { Bridge } from './bridge';
  import type { AppSettingsView } from './ipc';
  import { progressText, type UpdateCommand, type Updates } from './updates';

  let { settings, updates, bridge }: { settings: AppSettingsView; updates: Updates; bridge: Bridge } = $props();

  const update = $derived(settings.update);
  const install = $derived(settings.install);
  const checking = $derived(update.state === 'checking');
  const installing = $derived(['downloading', 'verifying', 'restarting'].includes(install.state));
  /** What the install button says; null: there is none. */
  const offer = $derived(install.state === 'ready' ? install.text : install.state === 'failed' ? 'Try again' : null);
  const progress = $derived(install.state === 'downloading' ? install.progress : null);

  let section: HTMLElement;
  let checkNow: HTMLButtonElement;

  // If the button with the focus goes away, *Check now* has it. The page follows
  // only the keyboard there: under a mouse it would move *Cancel* to where the
  // install button was just pressed.
  $effect.pre(() => {
    void install.state;
    const focused = document.activeElement;
    if (!(focused instanceof HTMLButtonElement) || !section?.contains(focused)) return;
    const preventScroll = !focused.matches(':focus-visible');
    void tick().then(() => {
      if (!focused.isConnected) checkNow?.focus({ preventScroll });
    });
  });

  /** Sends a button's command, unless the button rests. */
  function press(command: UpdateCommand, resting = false) {
    if (!resting) void updates.send(command);
  }

  async function onSwitch(event: Event & { currentTarget: HTMLInputElement }) {
    const box = event.currentTarget;
    if (!(await bridge.update({ check_updates: box.checked }))) box.checked = settings.check_updates;
  }
</script>

<section aria-labelledby="updates" bind:this={section}>
  <h2 id="updates">Updates</h2>
  <div class="control">
    <label for="check-updates">Automatically check for updates</label>
    <input id="check-updates" class="switch" type="checkbox" role="switch" checked={settings.check_updates} aria-describedby="check-updates-help" onchange={onSwitch} />
  </div>
  <p class="help" id="check-updates-help">Asks GitHub whether a newer version is out: when turned on, at each start, then once a day. Downloads nothing until you press the install button. Off: contacts GitHub only when you press a button here.</p>

  <div class="lines" role="status">
    <p data-line="check" data-state={update.state} data-warning={update.state === 'failed'}>
      {#if update.state === 'failed'}<span class="mark" aria-hidden="true">!</span>{/if}<span>{update.text}</span>
    </p>
    {#if install.state !== 'none' && install.state !== 'ready'}
      <p data-line="install" data-state={install.state} data-warning={install.state === 'failed'}>
        {#if install.state === 'failed'}<span class="mark" aria-hidden="true">!</span>{/if}<span>{install.text}</span>
      </p>
    {/if}
  </div>

  {#if install.state === 'downloading'}
    <div class="download">
      {#if progress && progress.total !== null}
        <progress aria-label="Download" max={progress.total} value={progress.bytes}></progress>
      {/if}
      {#if progress}<span>{progressText(progress)}</span>{/if}
      <button id="cancel" class="button" type="button" onclick={() => press('cancel_update')}>Cancel</button>
    </div>
  {/if}

  <div class="buttons">
    {#if offer !== null}
      <button id="install" class="button primary" type="button" aria-disabled={checking} onclick={() => press('install_update', checking)}>{offer}</button>
    {/if}
    <button id="check-now" class="button" type="button" aria-disabled={checking || installing} bind:this={checkNow} onclick={() => press('check_for_updates', checking || installing)}>Check now</button>
  </div>
</section>

<style>
  .lines {
    margin-top: calc(var(--space-unit) * 2);
  }

  /* The lines of a failure hang after its mark. */
  .lines p {
    display: flex;
  }

  .lines p,
  .download {
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  .mark {
    flex: none;
    margin-right: calc(var(--space-unit) * 1.5);
    font-weight: 700;
  }

  [data-state='available'] {
    font-weight: 500;
  }

  .download,
  .buttons {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-section-gap);
    margin-top: calc(var(--space-unit) * 2);
  }

  progress {
    flex: 1 1 120px;
    min-width: 0;
  }

  /* Flat and square, with an edge, since Exile's track is as dark as its panel. A
     contrast theme keeps the native bar. */
  @media (forced-colors: none) {
    progress {
      height: 8px;
      border: var(--border-width) solid var(--color-panel-divider);
      appearance: none;
      background: var(--color-panel-sunken);
    }

    progress::-webkit-progress-bar {
      background: var(--color-panel-sunken);
    }

    progress::-webkit-progress-value {
      background: var(--color-edit-accent);
    }
  }
</style>
