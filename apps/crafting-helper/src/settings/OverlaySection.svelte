<script lang="ts">
  // The Overlay section (`ui-design.md` § "Settings window"): where the step
  // panel sits over the game, whether the app reads the hovered item from
  // the screen, whether it labels the options of the game's reveal
  // window, which needs that reading and so comes after it, and whether it
  // does so without a craft, which needs both and so comes last. Each stays
  // enabled when what it needs is off, so the choice is kept. The note under
  // the last is Rust's: why no tiers can be shown though they are asked for.
  // Each control saves itself with one `update_settings`
  // key and shows what the next `ch:app-settings` carries; the section keeps
  // no copy of its own. The select offers only the six places the app
  // takes.
  import type { OverlayPosition } from '../ipc';
  import type { SectionProps } from './sections';

  let { view, send }: SectionProps = $props();

  /** The six places in reading order, with their names. */
  const PLACES: ReadonlyArray<readonly [OverlayPosition, string]> = [
    ['top-left', 'Top left'],
    ['top-center', 'Top center'],
    ['top-right', 'Top right'],
    ['bottom-left', 'Bottom left'],
    ['bottom-center', 'Bottom center'],
    ['bottom-right', 'Bottom right'],
  ];
</script>

<div class="row">
  <label class="label" for="overlay-position">Position</label>
  <select
    id="overlay-position"
    class="field"
    aria-describedby="overlay-position-help"
    value={view.overlay_position}
    onchange={(e) => send('update_settings', { patch: { overlay_position: e.currentTarget.value as OverlayPosition } })}
  >
    {#each PLACES as [value, name] (value)}
      <option {value} selected={value === view.overlay_position}>{name}</option>
    {/each}
  </select>
</div>
<p class="help" id="overlay-position-help">Where the step panel sits in the game's window while a craft is guided.</p>

<label class="row switch-row">
  <span class="label">Read the item from the screen</span>
  <input
    type="checkbox"
    class="toggle"
    role="switch"
    checked={view.screen_watch}
    aria-describedby="screen-watch-help"
    onchange={(e) => send('update_settings', { patch: { screen_watch: e.currentTarget.checked } })}
  />
</label>
<p class="help" id="screen-watch-help">
  After each step, hover the item in the game and the helper reads it. Copies of the screen stay in memory; nothing is saved or sent. Off:
  grab the item after each step.
</p>

<label class="row switch-row">
  <span class="label">Label the reveal options</span>
  <input
    type="checkbox"
    class="toggle"
    role="switch"
    checked={view.reveal_overlay}
    aria-describedby="reveal-overlay-help"
    onchange={(e) => send('update_settings', { patch: { reveal_overlay: e.currentTarget.checked } })}
  />
</label>
<p class="help" id="reveal-overlay-help">
  On a craft's reveal step, each option at the Well of Souls gets its tier, and the best one for your craft is marked. Works only with Read
  the item from the screen on. Off: the options are not read.
</p>

<label class="row switch-row">
  <span class="label">Show tiers without a craft</span>
  <input
    type="checkbox"
    class="toggle"
    role="switch"
    checked={view.reveal_without_craft}
    aria-describedby="reveal-without-craft-help reveal-without-craft-note"
    onchange={(e) => send('update_settings', { patch: { reveal_without_craft: e.currentTarget.checked } })}
  />
</label>
<p class="help last" id="reveal-without-craft-help">
  With no craft started, each option at the Well of Souls still gets its tier, but none is marked best. The tier comes from the options
  alone; when two fit, the label names both. The app then also reads the game's window while no craft runs. Works only with the two switches
  above on.
</p>
<p
  class="status"
  id="reveal-without-craft-note"
  role="status"
  aria-live="polite"
  data-kind={view.reveal_without_craft_note?.kind ?? 'none'}
>
  {#if view.reveal_without_craft_note}
    {#if view.reveal_without_craft_note.kind === 'error'}<span class="mark" aria-hidden="true">!</span>{/if}<span
      >{view.reveal_without_craft_note.text}</span
    >
  {/if}
</p>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-row-pad);
    min-height: 40px;
  }

  .switch-row {
    cursor: pointer;
  }

  .label {
    color: var(--color-text-primary);
    font-size: var(--size-label);
    font-weight: 500;
    line-height: var(--line-caption);
  }

  .field {
    min-width: 152px;
  }

  .help {
    margin: -6px 0 var(--space-section-gap);
    color: var(--color-text-muted);
    font-size: var(--size-label);
    line-height: var(--line-step);
    letter-spacing: 0.2px;
  }

  .help.last {
    margin-bottom: 0;
  }

  /* The Trade section's note: a line kept for it, and a row, so a wrapped line hangs after the "!". */
  .status {
    display: flex;
    align-items: baseline;
    min-height: var(--line-step);
    margin: 0;
    padding: var(--space-unit) 0 calc(var(--space-unit) * 3);
    color: var(--color-text-secondary);
    font-size: var(--size-step);
    line-height: var(--line-step);
  }

  /* An error's words in the primary ink, its "!" in the error colour (ui-design.md § "Emphasis"). */
  .status[data-kind='error'] {
    color: var(--color-text-primary);
    font-weight: 500;
  }

  .status[data-kind='error'] .mark {
    color: var(--error);
  }

  .mark {
    flex: none;
    margin-right: calc(var(--space-unit) * 1.5);
    font-weight: 700;
  }
</style>
