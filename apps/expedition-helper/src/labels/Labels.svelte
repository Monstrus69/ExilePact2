<script lang="ts">
  // The labels over the game (`labels.html`, `ui-design.md` § "Labels"): one
  // box per row and the note, as Rust placed, sized and worded them in
  // `view.labels`. The page draws the boxes and decides nothing; without
  // labels in the view it is empty.
  import { onMount } from 'svelte';
  import type { Bridge } from '../bridge';
  import type { View } from '../ipc';
  import TagPlate from '../TagPlate.svelte';
  import { applyTheme } from '../theme';
  import { pageZoom } from './zoom';

  let { bridge }: { bridge: Bridge } = $props();

  let view = $state<View | null>(null);
  let ratio = $state(1);

  const labels = $derived(view?.labels ?? null);
  /** In a browser the preview keeps the boxes at the fixture's own scale. */
  const zoom = $derived(labels && bridge.kind === 'tauri' ? pageZoom(labels.scale_percent, ratio) : 1);
  /** Physical pixels as the page's, before the zoom. */
  const px = $derived((physical: number) => `${(physical * 100) / (labels?.scale_percent ?? 100)}px`);

  $effect(() => {
    applyTheme(document.documentElement, view?.theme);
  });

  onMount(() => {
    let live = true;
    let stop: (() => void) | null = null;
    const follow = () => {
      ratio = window.devicePixelRatio || 1;
    };
    window.addEventListener('resize', follow);
    follow();
    bridge
      .start((next) => {
        follow();
        view = next;
      })
      .then(
        (off) => {
          if (live) stop = off;
          else off();
        },
        (error) => console.error('expedition-helper labels: the bridge did not start', error),
      );
    return () => {
      live = false;
      stop?.();
      window.removeEventListener('resize', follow);
    };
  });
</script>

{#if labels}
  <div
    class="labels"
    data-type-size={labels.type_size}
    style:width={px(labels.window.width)}
    style:height={px(labels.window.height)}
    style:zoom
  >
    {#each labels.items as item, k (k)}
      <div
        class="label"
        data-tagged={item.tag !== null}
        style:left={px(item.left)}
        style:top={px(item.top)}
        style:width={px(item.width)}
        style:height={px(item.height)}
      >
        {#if item.notch}
          <span class="notch" style:width={px(item.notch.depth)} style:height={px(item.notch.depth * 2)} style:top={px(item.notch.at)}></span>
        {/if}
        {#if item.tag}<p><TagPlate tag={item.tag} /></p>{/if}
        {#each item.lines as line, n (n)}
          <p>{#each line.parts as part, i (i)}<span data-tone={part.tone}>{part.text}</span>{/each}</p>
        {/each}
      </div>
    {/each}
  </div>
{/if}

<style>
  .labels {
    position: relative;
    font-size: 14px;
    line-height: 18px;
    forced-color-adjust: none;
  }

  .labels[data-type-size='small'] {
    font-size: 12px;
    line-height: calc(18px * 6 / 7);
  }

  .label {
    position: absolute;
    display: flex;
    flex-direction: column;
    justify-content: center;
    padding: 0 9px;
    /* The edge, drawn inside the box, so that the notch meets the box itself. */
    box-shadow: inset 0 0 0 1px var(--color-panel-border);
    background: color-mix(in srgb, var(--color-panel-bg) calc(var(--opacity-default) * 100%), transparent);
    color: var(--color-text-primary);
    white-space: nowrap;
  }

  .label[data-tagged='true'] {
    box-shadow: inset 0 0 0 2px var(--color-text-primary);
  }

  p {
    margin: 0;
  }

  .notch {
    position: absolute;
    right: 100%;
    background: var(--color-panel-border);
    clip-path: polygon(100% 0, 100% 100%, 0 50%);
    transform: translateY(-50%);
  }

  .label[data-tagged='true'] .notch {
    background: var(--color-text-primary);
  }

  [data-tone='value'] {
    font-weight: 500;
  }

  [data-tone='aside'] {
    color: var(--color-text-secondary);
  }

  [data-tone='unread'] {
    color: var(--color-warning);
    font-weight: 500;
  }
</style>
