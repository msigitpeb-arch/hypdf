<script lang="ts">
  import { plural } from '../lib/format';
  import type { Category } from '../lib/tools';
  import ToolRow from './ToolRow.svelte';

  let { category, bare = false }: { category: Category; bare?: boolean } = $props();
</script>

<section class="panel">
  {#if !bare}
    <div class="head">
      <h2>{category.name}</h2>
      <span class="count">{plural(category.tools.length, 'tool')}</span>
    </div>
  {/if}
  <div class="grid" data-count={category.tools.length}>
    {#each category.tools as tool (tool.id)}
      <ToolRow {tool} categoryId={category.id} />
    {/each}
  </div>
</section>

<style>
  .panel {
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: 24px;
    padding: 20px;
    display: grid;
    gap: 14px;
  }

  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
  }

  .count {
    font-family: var(--font-mono);
    font-size: 12px;
    font-weight: 500;
    text-transform: uppercase;
    color: var(--muted);
    white-space: nowrap;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }

  .grid > :global(:where(:last-child:nth-child(odd))) {
    grid-column: span 2;
  }

  @media (min-width: 1200px) {
    .grid {
      grid-template-columns: repeat(6, minmax(0, 1fr));
    }

    .grid[data-count='1'] > :global(*) {
      grid-column: span 6;
    }

    .grid[data-count='2'] > :global(*),
    .grid[data-count='4'] > :global(*) {
      grid-column: span 3;
    }

    .grid[data-count='3'] > :global(*),
    .grid[data-count='6'] > :global(*) {
      grid-column: span 2;
    }

    .grid[data-count='5'] > :global(:nth-child(-n + 2)) {
      grid-column: span 3;
    }

    .grid[data-count='5'] > :global(:nth-child(n + 3)) {
      grid-column: span 2;
    }
  }
</style>
