<script lang="ts">
  import { openFromHome } from '../lib/quickdrop.svelte';
  import type { Tool } from '../lib/tools';
  import Icon from './Icon.svelte';
  import ToolTile from './ToolTile.svelte';

  let { tool }: { tool: Tool } = $props();
</script>

<button type="button" class="row" onclick={() => openFromHome(tool.id)}>
  <ToolTile toolId={tool.id} />
  <span class="text">
    <b>{tool.name}</b>
    <span>{tool.summary}</span>
  </span>
  <span class="go" aria-hidden="true">
    <Icon name="arrow-up-right" size={18} />
  </span>
</button>

<style>
  .row {
    position: relative;
    width: 100%;
    min-height: 70px;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    background: var(--row);
    border: 1px solid var(--line);
    border-radius: 16px;
    text-align: left;
    transition: background-color 150ms, border-color 150ms;
  }

  .row:hover {
    background: var(--card);
    border-color: var(--control);
  }

  .row:active {
    background: var(--raised);
  }

  .text {
    min-width: 0;
    flex: 1;
    display: grid;
    gap: 2px;
  }

  .text b {
    font-family: var(--font-heading);
    font-weight: 600;
    font-size: 16px;
    line-height: 22px;
    color: var(--strong);
    padding-right: 24px;
  }

  .text span {
    font-size: 14px;
    line-height: 20px;
    color: var(--muted);
  }

  .go {
    position: absolute;
    top: 12px;
    right: 12px;
    display: grid;
    place-items: center;
    color: var(--muted);
    opacity: 0;
    transition: opacity 150ms;
  }

  .row:hover .go,
  .row:focus-visible .go {
    opacity: 1;
  }
</style>
