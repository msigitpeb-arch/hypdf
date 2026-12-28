<script lang="ts">
  import { enter } from '../lib/route.svelte';
  import type { CategoryId, Tool } from '../lib/tools';
  import Icon from './Icon.svelte';

  let { tool, categoryId }: { tool: Tool; categoryId: CategoryId } = $props();

  const tile = $derived(categoryId === 'automate' ? 'var(--active)' : `var(--${categoryId})`);
  const ink = $derived(categoryId === 'automate' ? 'var(--on-active)' : 'var(--on-category)');
</script>

<button type="button" class="row" onclick={() => enter(tool.id)}>
  <span class="tile" style:background={tile} style:color={ink} aria-hidden="true">
    <Icon name={tool.icon} size={20} />
  </span>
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

  .tile {
    width: 36px;
    height: 36px;
    border-radius: 10px;
    flex: none;
    display: grid;
    place-items: center;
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
