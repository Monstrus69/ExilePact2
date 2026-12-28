<script lang="ts">
  // The mark on the most valuable row, on its label and in the last list: a
  // filled plate when that is certain, an outlined one when it is not.
  import type { Tag } from './ipc';

  let { tag }: { tag: Tag } = $props();
</script>

<span class="plate" data-plate={tag.plate}>{tag.text}</span>

<style>
  /* 16 px high in the label's 18 px line, at the full size. */
  .plate {
    display: inline-block;
    padding: 0 0.43em;
    border: 1px solid var(--color-text-primary);
    color: var(--color-text-primary);
    font-weight: var(--font-weight-title);
    line-height: 1;
    white-space: nowrap;
  }

  .plate[data-plate='filled'] {
    background: var(--color-text-primary);
    color: var(--color-panel-bg);
  }
</style>
