<script lang="ts">
  // The reveal badges' root (`reveal.html`, `ui-design.md` § "Reveal
  // badges"): one small badge per modifier the game's reveal window offers,
  // from `view.reveal` in the last `View` the bridge delivered. Rust read the
  // options, chose the words and the pick, sized and placed each box and the
  // window around them, and shows or hides that window; the page draws, and
  // decides nothing. With no badges in the view it is empty.
  //
  // A badge has one to three lines: the tag on the pick (or on each of a
  // tie), the tier or why there is none, the fact. The pick is told by its
  // words, a filled plate and a heavier edge, never by a colour: the game may
  // light any row green. A tag is drawn on a pick alone, so an option the app
  // could not read never says it is the best.
  //
  // The box is what Rust kept off the game's text, so nothing leaves it: a
  // larger text size makes the page's pixel larger than the boxes' and is
  // taken back by the zoom, and words that still outgrow their box are drawn
  // at the size that fits (`shape.ts`). The window is click-through and never
  // takes focus, and nothing on the page moves.
  import { onDestroy, onMount } from 'svelte';
  import type { Bridge } from '../bridge';
  import type { View } from '../ipc';
  import { applyTheme } from '../theme';
  import { PAD_X, badgeShape, fitScale, pageZoom, wordsSide } from './shape';

  let { bridge }: { bridge: Bridge } = $props();

  let view = $state<View | null>(null);
  let stop: (() => void) | null = null;
  let page = $state<HTMLElement | null>(null);
  let ratio = $state(1);
  let fit = $state(1);

  const reveal = $derived(view?.reveal ?? null);
  /** In a browser the preview keeps the boxes at the fixture's own scale. */
  const zoom = $derived(reveal && bridge.kind === 'tauri' ? pageZoom(reveal.scale_percent, ratio) : 1);
  /** The boxes in the page's pixels. */
  const badges = $derived.by(() => {
    if (!reveal) return [];
    const px = (physical: number) => (physical * 100) / reveal.scale_percent;
    const at = { place: reveal.place, notch: px(reveal.notch), scale_percent: reveal.scale_percent };
    return reveal.badges.map((b) => {
      const pick = b.kind === 'best' || b.kind === 'tied';
      const box = { left: px(b.left), top: px(b.top), width: px(b.width), height: px(b.height) };
      return { ...b, ...box, pick, tag: pick ? b.tag : null, shape: badgeShape(box, at, pick) };
    });
  });

  $effect(() => {
    applyTheme(document.documentElement, view?.theme);
  });

  // The words' own size does not depend on the scale they are drawn at, so
  // the observer (which also sees the font arrive) never answers itself.
  $effect(() => {
    const root = page;
    void badges;
    if (!root || typeof ResizeObserver === 'undefined') return;
    const words = [...root.querySelectorAll<HTMLElement>('.words')];
    const measure = () => {
      fit = fitScale(
        words.map((el) => {
          const box = el.parentElement as HTMLElement;
          return { words: { width: el.offsetWidth, height: el.offsetHeight }, box: { width: box.offsetWidth, height: box.offsetHeight } };
        }),
      );
    };
    const observer = new ResizeObserver(measure);
    for (const el of words) observer.observe(el);
    measure();
    return () => observer.disconnect();
  });

  /** Follows the window's pixel ratio: the display it is on, its scale and the text size setting. */
  function followRatio(): () => void {
    let query: MediaQueryList | null = null;
    const read = () => {
      ratio = window.devicePixelRatio || 1;
      query?.removeEventListener('change', read);
      query = window.matchMedia?.(`(resolution: ${ratio}dppx)`) ?? null;
      query?.addEventListener('change', read);
    };
    window.addEventListener('resize', read);
    read();
    return () => {
      window.removeEventListener('resize', read);
      query?.removeEventListener('change', read);
    };
  }

  onMount(() => {
    let live = true;
    const unfollow = followRatio();
    bridge
      .start((next) => {
        view = next;
      })
      .then(
        (unsubscribe) => {
          if (live) stop = unsubscribe;
          else unsubscribe();
        },
        (error) => console.error('crafting-helper reveal: the bridge did not start', error),
      );
    return () => {
      live = false;
      unfollow();
    };
  });

  onDestroy(() => {
    stop?.();
  });
</script>

<div
  class="reveal"
  data-state={view ? (reveal ? 'badges' : 'empty') : 'none'}
  data-place={reveal?.place}
  data-words={reveal ? wordsSide(reveal.place) : null}
  style:width="{reveal ? (reveal.width * 100) / reveal.scale_percent : 0}px"
  style:height="{reveal ? (reveal.height * 100) / reveal.scale_percent : 0}px"
  style:--zoom={zoom}
  style:--fit={fit}
  style:--pad-x="{PAD_X}px"
  bind:this={page}
>
  {#each badges as b, k (k)}
    <div
      class="badge"
      data-kind={b.kind}
      data-pick={String(b.pick)}
      style:left="{b.left}px"
      style:top="{b.top}px"
      style:width="{b.width}px"
      style:height="{b.height}px"
    >
      <svg
        class="shape"
        aria-hidden="true"
        viewBox="0 0 {b.shape.width} {b.shape.height}"
        style:left="{b.shape.left}px"
        style:width="{b.shape.width}px"
        style:height="{b.shape.height}px"
      >
        <path class="ground" d={b.shape.ground} />
        <path class="edge" d={b.shape.edge} stroke-width={b.shape.line} />
      </svg>
      <div class="words">
        {#if b.tag !== null}<p class="line pick"><span class="plate">{b.tag}</span></p>{/if}
        <p class="line tier">{b.tier}</p>
        {#if b.fact !== null}<p class="line fact" data-target={String(b.target)}>{b.fact}</p>{/if}
      </div>
    </div>
  {/each}
</div>

<style>
  /* The window: exactly the box around the badges, the space between them
     empty. The badge's ground is its own drawing, so Windows' contrast
     themes, which would recolour the words alone, leave the page as it is. */
  .reveal {
    position: relative;
    zoom: var(--zoom);
    forced-color-adjust: none;
  }

  .badge {
    position: absolute;
    display: flex;
    align-items: center;
    padding: 0 var(--pad-x);
    color: var(--color-text-primary);
    font-size: var(--size-step);
    /* 18 px in both themes: Rust sized the box by it (Exile's `--line-step` is 20). */
    line-height: 18px;
    font-variant-numeric: lining-nums tabular-nums;
    white-space: nowrap;
  }

  /* The words against the edge nearest the option. */
  .reveal[data-words='right'] .badge {
    justify-content: flex-end;
    text-align: right;
  }

  .shape {
    position: absolute;
    top: 0;
  }

  /* The overlay's ground: the theme's panel at 0.92, box and notch in one piece. */
  .ground {
    fill: color-mix(in srgb, var(--color-panel-bg) calc(var(--opacity-default) * 100%), transparent);
  }

  .edge {
    fill: none;
    stroke: var(--color-panel-border);
  }

  .badge[data-pick='true'] .edge {
    stroke: var(--color-text-primary);
  }

  .words {
    position: relative;
    flex: none;
    transform: scale(var(--fit));
    transform-origin: left center;
  }

  .reveal[data-words='right'] .words {
    transform-origin: right center;
  }

  .line {
    margin: 0;
  }

  /* 16 px high in its 18 px line. */
  .plate {
    display: block;
    width: fit-content;
    margin: 1px 0;
    padding: 0 6px;
    background: var(--color-text-primary);
    color: var(--color-panel-bg);
    font-weight: var(--font-weight-title);
    line-height: 16px;
  }

  .reveal[data-words='right'] .plate {
    margin-left: auto;
  }

  .tier {
    font-weight: 500;
  }

  .badge[data-kind='unread'] .tier,
  .badge[data-kind='no_fit'] .tier {
    color: var(--color-warning);
  }

  .fact {
    color: var(--color-text-secondary);
  }

  .fact[data-target='true'] {
    color: var(--color-text-primary);
    font-weight: var(--font-weight-title);
  }
</style>
