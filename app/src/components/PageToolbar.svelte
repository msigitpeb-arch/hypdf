<script lang="ts">
  import type { PageList } from '../lib/pages.svelte';
  import Icon from './Icon.svelte';

  let { list }: { list: PageList } = $props();
  const none = $derived(list.selected.size === 0);
</script>

<div class="bar">
  <button class="secondary" disabled={!list.canUndo} onclick={() => list.undo()}>
    <Icon name="arrow-counter-clockwise" />Undo
  </button>
  <button class="secondary" disabled={none} onclick={() => list.duplicate(list.selected)}>
    <Icon name="copy" />Duplicate
  </button>
  <button class="secondary" disabled={none} onclick={() => list.rotate(list.selected)}>
    <Icon name="arrow-clockwise" />Rotate
  </button>
  <button class="secondary" disabled={none} onclick={() => list.remove(list.selected)}>
    <Icon name="trash" />Delete
  </button>
</div>

<style>
  .bar {
    justify-content: flex-start;
    position: sticky;
    top: 64px;
    z-index: 1;
    background: var(--page);
    padding: 12px 0;
  }
</style>
