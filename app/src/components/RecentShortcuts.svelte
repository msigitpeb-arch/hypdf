<script lang="ts">
  import { shortDescription } from '../lib/history';
  import type { RecentFile } from '../lib/history-engine';
  import { history } from '../lib/history.svelte';
  import ToolTile from './ToolTile.svelte';

  let { onOpenRecent }: { onOpenRecent: () => void } = $props();

  const items = $derived(history.items.slice(0, 3));

  async function press(file: RecentFile) {
    if (file.missing || !(await history.open(file.id, false))) {
      onOpenRecent();
    }
  }
</script>

{#if items.length > 0}
  <div class="list">
    {#each items as file (file.id)}
      <button type="button" class="shortcut" title={file.name} onclick={() => press(file)}>
        <ToolTile toolId={file.tool} size={24} />
        <span class="meta">
          <b>{file.name}</b>
          <span>{shortDescription(file)}</span>
        </span>
      </button>
    {/each}
  </div>
{/if}

<style>
  .list {
    display: grid;
    gap: 2px;
    margin-top: 4px;
  }

  .shortcut {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 10px;
    border-radius: 12px;
    text-align: left;
    transition: background-color 150ms;
  }

  .shortcut:hover {
    background: var(--row);
  }

  .meta {
    min-width: 0;
    flex: 1;
    display: grid;
  }

  .meta b {
    font-size: 13px;
    font-weight: 500;
    line-height: 18px;
    color: var(--strong);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta span {
    font-size: 12px;
    line-height: 16px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
