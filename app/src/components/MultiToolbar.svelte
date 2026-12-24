<script lang="ts">
  import { blankItem, type PageList } from '../lib/pages.svelte';
  import Icon from './Icon.svelte';

  interface Props {
    list: PageList;
    /** Displayed size of the page an empty page goes after. */
    paper: [number, number];
  }
  let { list, paper }: Props = $props();

  const none = $derived(list.selected.size === 0);
  const empty = $derived(list.items.length === 0);
  const actions = $derived([
    { name: 'Undo', icon: 'arrow-counter-clockwise', off: !list.canUndo, run: () => list.undo() },
    { name: 'Redo', icon: 'arrow-clockwise', off: !list.canRedo, run: () => list.redo() },
    { name: 'Duplicate', icon: 'copy', off: none, run: () => list.duplicate(list.selected) },
    { name: 'Turn left', icon: 'arrow-counter-clockwise', off: none, run: () => list.rotate(list.selected, 270) },
    { name: 'Turn right', icon: 'arrow-clockwise', off: none, run: () => list.rotate(list.selected) },
    { name: 'Delete', icon: 'trash', off: none, run: () => list.remove(list.selected) },
    { name: 'New file here', icon: 'scissors', off: none, run: () => list.toggleCut(list.selected) },
    { name: 'Empty page', icon: 'file-dashed', off: false, run: () => list.insert([blankItem(paper)]) },
    { name: 'Reverse order', icon: 'arrows-down-up', off: empty, run: () => list.reverse() },
  ]);
</script>

<div class="bar">
  {#each actions as { name, icon, off, run } (name)}
    <button class="secondary" disabled={off} onclick={run}><Icon name={icon} />{name}</button>
  {/each}
</div>

<style>
  .bar {
    justify-content: flex-start;
    gap: 8px;
    position: sticky;
    top: 64px;
    z-index: 1;
    background: var(--page);
    padding: 12px 0;
  }

  button {
    padding: 8px 12px;
  }
</style>
