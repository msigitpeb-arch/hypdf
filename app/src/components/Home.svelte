<script lang="ts">
  import { SHORTCUT, withShortcut } from '../lib/keys';
  import { enter } from '../lib/route.svelte';
  import { CATEGORIES } from '../lib/tools';
  import Icon from './Icon.svelte';

  let query = $state('');
  let field = $state<HTMLInputElement>();

  const wanted = $derived(query.trim().toLowerCase());
  const found = $derived(
    CATEGORIES.map(({ name, tools }) => ({
      name,
      tools: tools.filter((tool) => `${tool.name} ${tool.summary}`.toLowerCase().includes(wanted)),
    })).filter(({ tools }) => tools.length > 0),
  );

  function shortcuts(event: KeyboardEvent) {
    if (withShortcut(event) && event.key.toLowerCase() === 'k') {
      event.preventDefault();
      field?.select();
    }
  }

  function search(event: KeyboardEvent) {
    const first = found[0]?.tools[0];
    if (event.key === 'Escape') query = '';
    if (event.key === 'Enter' && wanted && first) enter(first.id);
  }
</script>

<svelte:window onkeydown={shortcuts} />

<div class="search">
  <Icon name="magnifying-glass" />
  <input
    bind:this={field}
    bind:value={query}
    onkeydown={search}
    aria-label="Search tools"
    placeholder="Search for a tool"
    spellcheck="false"
  />
  <kbd>{SHORTCUT} K</kbd>
</div>

{#each found as { name, tools } (name)}
  <h2>{name}</h2>
  <div class="grid">
    {#each tools as tool (tool.id)}
      <button class="card" onclick={() => enter(tool.id)}>
        <Icon name={tool.icon} size={36} />
        <b>{tool.name}</b>
        <span>{tool.summary}</span>
      </button>
    {/each}
  </div>
{:else}
  <p class="nothing">No tool matches "{query}".</p>
{/each}

<style>
  .search {
    position: relative;
    max-width: 512px;
    margin: 0 auto 8px;
    color: var(--muted-raised);
  }

  .search :global(.icon) {
    position: absolute;
    left: 12px;
    top: 14px;
  }

  input {
    width: 100%;
    padding: 11px 80px 11px 42px;
  }

  kbd {
    position: absolute;
    right: 10px;
    top: 11px;
    font-family: inherit;
    font-size: 12px;
    line-height: 18px;
    border: 1px solid var(--control);
    border-radius: 4px;
    padding: 3px 6px;
  }

  h2 {
    font-size: 20px;
    margin: 32px 0 16px;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 24px;
  }

  @media (max-width: 1100px) {
    .grid {
      grid-template-columns: repeat(4, 1fr);
    }
  }

  @media (max-width: 960px) {
    .grid {
      grid-template-columns: repeat(3, 1fr);
    }
  }

  .card {
    background: var(--surface);
    border: 1px solid var(--raised);
    border-radius: 8px;
    padding: 24px;
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    transition:
      transform 0.2s,
      border-color 0.2s,
      box-shadow 0.2s;
  }

  .card:hover {
    transform: translateY(-5px);
    border-color: var(--accent-line);
    box-shadow:
      0 10px 15px -3px #0003,
      0 4px 6px -2px #0000001a;
  }

  .card :global(.icon) {
    color: var(--icon);
    margin-bottom: 12px;
  }

  .card b {
    color: var(--strong);
    font-weight: 600;
  }

  .card span:last-child {
    font-size: 12px;
    color: var(--muted);
    margin-top: 4px;
  }

  .nothing {
    text-align: center;
    margin-top: 48px;
    color: var(--muted);
  }

  @media (prefers-reduced-motion: reduce) {
    .card:hover {
      transform: none;
    }
  }
</style>
