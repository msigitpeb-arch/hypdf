<script lang="ts">
  import { redo, undo, type History } from '../lib/edits';
  import { withShortcut } from '../lib/keys';
  import Icon from './Icon.svelte';

  let { history = $bindable(), disabled }: { history: History; disabled: boolean } = $props();

  function press(event: KeyboardEvent) {
    const typing = event.target instanceof Element && event.target.closest('input, textarea');
    if (!withShortcut(event) || typing || disabled) return;
    const key = event.key.toLowerCase();
    if (key === 'z' && !event.shiftKey) history = undo(history);
    else if (key === 'y' || key === 'z') history = redo(history);
    else return;
    event.preventDefault();
  }
</script>

<svelte:window onkeydown={press} />

<div>
  <button class="secondary" disabled={history.past.length === 0} onclick={() => (history = undo(history))}>
    <Icon name="arrow-counter-clockwise" />Undo
  </button>
  <button class="secondary" disabled={history.future.length === 0} onclick={() => (history = redo(history))}>
    <Icon name="arrow-clockwise" />Redo
  </button>
</div>

<style>
  div {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
</style>
