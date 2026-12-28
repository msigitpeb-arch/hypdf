<script lang="ts">
  import { ago, describe } from '../lib/history';
  import type { RecentFile } from '../lib/history-engine';
  import { history } from '../lib/history.svelte';
  import Icon from './Icon.svelte';
  import ToolTile from './ToolTile.svelte';

  let { file, onAction }: { file: RecentFile; onAction: (message: string) => void } = $props();

  async function find() {
    if (await history.find(file.id)) onAction('File found.');
  }

  async function remove() {
    if (await history.forget(file.id)) onAction('Removed from the list.');
  }
</script>

<div class={['row', { missing: file.missing }]}>
  <ToolTile toolId={file.tool} />
  <div class="text">
    <b title={file.path}>{file.name}</b>
    <span class="desc">
      {file.missing ? 'This file was moved or deleted.' : describe(file)}
    </span>
  </div>
  <span class="time">{ago(file.time)}</span>
  <div class="actions">
    {#if file.missing}
      <button
        type="button"
        class="secondary"
        aria-label={`Find File: ${file.name}`}
        onclick={() => void find()}
      >
        Find File
      </button>
      <button
        type="button"
        class="secondary"
        aria-label={`Remove ${file.name} from the list`}
        onclick={() => void remove()}
      >
        Remove
      </button>
    {:else}
      <button
        type="button"
        class="secondary"
        aria-label={`Open ${file.name}`}
        onclick={() => void history.open(file.id, false)}
      >
        Open
      </button>
      <button
        type="button"
        class="icon-button folder"
        aria-label={`Show ${file.name} in folder`}
        title="Show in folder"
        onclick={() => void history.open(file.id, true)}
      >
        <Icon name="folder-open" size={18} />
      </button>
    {/if}
  </div>
</div>

<style>
  .row {
    min-height: 70px;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    background: var(--row);
    border: 1px solid var(--line);
    border-radius: 16px;
    transition: background-color 150ms, border-color 150ms;
  }

  .row:hover:not(.missing) {
    background: var(--card);
    border-color: var(--control);
  }

  .row.missing {
    border-color: var(--danger);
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
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .desc {
    font-size: 14px;
    line-height: 20px;
    color: var(--muted);
  }

  .row.missing .desc {
    color: var(--danger);
  }

  .time {
    font-size: 13px;
    color: var(--muted);
    white-space: nowrap;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: none;
  }

  .folder {
    border-radius: 999px;
    background: var(--raised);
    color: var(--strong);
  }
</style>
