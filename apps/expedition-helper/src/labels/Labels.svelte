<script lang="ts">
  // The labels over the game (`labels.html`, `ui-design.md` § "Labels"): one
  // box per row and the note, and right of them the runes, as Rust placed,
  // sized and worded them in `view.labels`. The page draws the boxes and
  // decides nothing; without labels in the view it is empty. Nothing on it
  // moves.
  import { onMount } from 'svelte';
  import type { Bridge } from '../bridge';
  import type { LabelLine, View } from '../ipc';
  import TagPlate from '../TagPlate.svelte';
  import { applyTheme } from '../theme';
  import { fitScale, labelShape, PAD_X, pageZoom, unitOf } from './shape';

  let { bridge }: { bridge: Bridge } = $props();

  let view = $state<View | null>(null);
  let sheet = $state<HTMLElement | null>(null);
  let ratio = $state(1);
  /** Each column's own, so that long words of the runes never shrink a value. */
  let fit = $state({ label: 1, rune: 1 });

  const labels = $derived(view?.labels ?? null);
  const unit = $derived(unitOf(labels?.type_size ?? 'full'));
  /** In a browser the preview keeps the boxes at the fixture's own scale. */
  const zoom = $derived(labels && bridge.kind === 'tauri' ? pageZoom(labels.scale_percent, ratio) : 1);
  /** Physical pixels as the page's, before the zoom. */
  const px = $derived((physical: number) => `${(physical * 100) / (labels?.scale_percent ?? 100)}px`);

  $effect(() => {
    applyTheme(document.documentElement, view?.theme);
  });

  // The words' own width does not depend on the scale they are drawn at, so
  // the observer (which also sees the font arrive) never answers itself.
  $effect(() => {
    if (!sheet || !labels || typeof ResizeObserver === 'undefined') return;
    const wordsOf = (column: string) => [...(sheet?.querySelectorAll<HTMLElement>(`${column} .words`) ?? [])];
    const roomIn = (width: number) => (width * 100) / labels.scale_percent - 2 * PAD_X * unit;
    const fitOf = (words: HTMLElement[], room: number) => fitScale(Math.max(0, ...words.map((el) => el.offsetWidth)), room);
    const [values, runes] = [wordsOf('.label'), wordsOf('.rune')];
    const measure = () => {
      fit = { label: fitOf(values, roomIn(labels.items[0].width)), rune: fitOf(runes, roomIn(labels.runes[0]?.width ?? 0)) };
    };
    const observer = new ResizeObserver(measure);
    for (const el of [...values, ...runes]) observer.observe(el);
    measure();
    return () => observer.disconnect();
  });

  /**
   * Follows the window's pixel ratio: the display it is on, that display's
   * scale and the text size setting. The page's own size says nothing: on
   * another display Rust sizes the window anew, so it can stay the same.
   */
  function followRatio(): () => void {
    let query: MediaQueryList | null = null;
    const read = () => {
      ratio = window.devicePixelRatio || 1;
      query?.removeEventListener('change', read);
      query = window.matchMedia?.(`(resolution: ${ratio}dppx)`) ?? null;
      query?.addEventListener('change', read);
    };
    read();
    return () => query?.removeEventListener('change', read);
  }

  onMount(() => {
    let live = true;
    let stop: (() => void) | null = null;
    const unfollow = followRatio();
    bridge
      .start((next) => {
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
      unfollow();
    };
  });
</script>

{#snippet text(lines: LabelLine[])}
  {#each lines as line, n (n)}
    <p>{#each line.parts as part, i (i)}<span data-tone={part.tone}>{part.text}</span>{/each}</p>
  {/each}
{/snippet}

{#if labels}
  <div
    class="labels"
    style:width={px(labels.window.width)}
    style:height={px(labels.window.height)}
    style:--unit="{unit}px"
    style:--pad-x={PAD_X}
    style:zoom
    bind:this={sheet}
  >
    {#each labels.items as item, k (k)}
      {@const shape = labelShape(item, labels.scale_percent)}
      <div
        class="label"
        data-tagged={item.tag !== null}
        data-row={item.notch !== null}
        style:left={px(item.left)}
        style:top={px(item.top)}
        style:width={px(item.width)}
        style:height={px(item.height)}
        style:--fit={fit.label}
      >
        <svg
          class="shape"
          aria-hidden="true"
          viewBox="0 0 {shape.width} {shape.height}"
          style:left="{shape.left}px"
          style:width="{shape.width}px"
          style:height="{shape.height}px"
        >
          <path class="ground" d={shape.ground} />
          <path class="edge" d={shape.edge} stroke-width={shape.line} />
        </svg>
        <div class="words">
          {#if item.tag}<p><TagPlate tag={item.tag} /></p>{/if}
          {@render text(item.lines)}
        </div>
      </div>
    {/each}
    {#each labels.runes as rune, k (k)}
      <div
        class="rune"
        style:left={px(rune.left)}
        style:top={px(rune.top)}
        style:width={px(rune.width)}
        style:height={px(rune.height)}
        style:--fit={fit.rune}
      >
        <div class="words">{@render text(rune.lines)}</div>
      </div>
    {/each}
  </div>
{/if}

<style>
  /* The window: exactly the box around the labels, the space between them
     empty. A label's ground is its own drawing, so Windows' contrast themes,
     which would recolour the words alone, leave the page as it is. Every
     length is in `--unit`: a pixel of the full set, 6/7 of one in the small. */
  .labels {
    --ground: color-mix(in srgb, var(--color-panel-bg) calc(var(--opacity-default) * 100%), transparent);
    position: relative;
    /* 18 px in both themes: Rust sized the box by it (Exile's `--line-step` is 20). */
    font-size: calc(14 * var(--unit));
    line-height: calc(18 * var(--unit));
    forced-color-adjust: none;
  }

  .label,
  .rune {
    position: absolute;
    display: flex;
    align-items: center;
    padding: 0 calc(var(--pad-x) * var(--unit));
    color: var(--color-text-primary);
    white-space: nowrap;
  }

  /* The labels' ground and no edge, so that a rune comes after its row's value. */
  .rune {
    background: var(--ground);
  }

  .shape {
    position: absolute;
    top: 0;
  }

  .ground {
    fill: var(--ground);
  }

  .edge {
    fill: none;
    stroke: var(--color-panel-border);
  }

  .label[data-tagged='true'] .edge {
    stroke: var(--color-text-primary);
  }

  .words {
    position: relative;
    flex: none;
    transform: scale(var(--fit));
    transform-origin: left center;
  }

  p {
    margin: 0;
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
