<script lang="ts">
  import { tick } from 'svelte';
  import { plural } from '../lib/format';
  import { filterRecent, groupByDay, RECENT_FILTERS, type RecentFilter } from '../lib/history';
  import { history } from '../lib/history.svelte';
  import RecentRow from './RecentRow.svelte';
  import SearchField from './SearchField.svelte';

  let filter = $state<RecentFilter>('all');
  let query = $state('');
  let heading = $state<HTMLHeadingElement>();
  let announcement = $state('');

  const filtered = $derived(filterRecent(history.items, filter, query));
  const groups = $derived(groupByDay(filtered));

  $effect(() => {
    void history.load();
    return () => {
      history.error = '';
    };
  });

  async function announce(message: string) {
    announcement = '';
    await tick();
    announcement = message;
    heading?.focus();
  }

  async function clearList() {
    if (await history.clear()) {
      await announce('List cleared.');
    }
  }

  function resetFilters() {
    filter = 'all';
    query = '';
  }
</script>

<header class="head">
  <div>
    <h1 bind:this={heading} tabindex="-1">Recent Files</h1>
    <p class="subtitle">Files you worked on, newest first.</p>
  </div>
  <div class="controls">
    <SearchField bind:value={query} label="Search files" width="220px" />
    <button
      type="button"
      class="secondary"
      disabled={history.items.length === 0}
      onclick={() => void clearList()}
    >
      Clear List
    </button>
  </div>
</header>

<p class="sr-only" aria-live="polite">{announcement}</p>

<div class="filters" role="group" aria-label="Filter recent files">
  {#each RECENT_FILTERS as item (item.id)}
    <button
      type="button"
      class={{ pill: true, active: filter === item.id }}
      aria-pressed={filter === item.id}
      onclick={() => (filter = item.id)}
    >
      {item.label}
    </button>
  {/each}
</div>

{#if history.error}
  <p class="error" role="alert">{history.error}</p>
{/if}

{#if history.items.length === 0}
  <section class="panel empty">
    <p class="empty-text">Files you save here show up in this list.</p>
  </section>
{:else if filtered.length === 0}
  <section class="panel empty">
    <p class="empty-text">No file matches.</p>
    <button type="button" class="secondary" onclick={resetFilters}>Show All</button>
  </section>
{:else}
  <div class="groups">
    {#each groups as group (group.label)}
      <section class="panel">
        <div class="panel-head">
          <h2>{group.label}</h2>
          <span class="count">{plural(group.items.length, 'file')}</span>
        </div>
        <div class="rows">
          {#each group.items as file (file.id)}
            <RecentRow {file} onAction={(message) => void announce(message)} />
          {/each}
        </div>
      </section>
    {/each}
  </div>
{/if}

<p class="note">This list stays on this computer. Clearing it does not delete your files.</p>

<style>
  h1:focus,
  h1:focus-visible {
    outline: none;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
    border: 0;
  }

  .head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }

  .subtitle {
    color: var(--muted);
    margin-top: 2px;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .controls :global(.search input) {
    background: var(--card);
  }

  .filters {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }

  .pill {
    padding: 6px 14px;
    border-radius: 999px;
    font-size: 13px;
    font-weight: 500;
    background: var(--card);
    border: 1px solid var(--line);
    color: var(--text);
    transition: background-color 150ms, border-color 150ms, color 150ms;
  }

  .pill:hover:not(.active) {
    border-color: var(--control);
    color: var(--strong);
  }

  .pill.active {
    background: var(--active);
    color: var(--on-active);
    border-color: transparent;
  }

  .groups {
    display: grid;
    gap: 16px;
  }

  .panel {
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: 24px;
    padding: 20px;
    display: grid;
    gap: 14px;
  }

  .panel-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
  }

  .count {
    font-family: var(--font-mono);
    font-size: 12px;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    text-transform: uppercase;
    color: var(--muted);
    white-space: nowrap;
  }

  .rows {
    display: grid;
    gap: 8px;
  }

  .empty {
    justify-items: start;
    padding: 24px;
  }

  .empty-text {
    font-size: 14px;
    color: var(--muted);
  }

  .note {
    font-size: 13px;
    color: var(--muted);
  }
</style>
