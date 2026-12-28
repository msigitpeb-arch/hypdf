<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { OpenedFile } from '../lib/engine';
  import { formatSize, plural } from '../lib/format';

  interface Props {
    file: OpenedFile;
    /** A locked file is what this tool needs, not a problem. */
    unlocking?: boolean;
    before?: Snippet;
    children?: Snippet;
  }
  let { file, unlocking = false, before, children }: Props = $props();
</script>

<div class="row">
  {@render before?.()}
  <div class="text">
    <b title={file.name}>{file.name}</b>
    {#if file.problem === 'locked' && unlocking}
      <small>Locked, {formatSize(file.size)}</small>
    {:else if file.problem === 'locked'}
      <small class="bad">Locked. Remove its password with Unlock PDF, then add it again.</small>
    {:else if file.problem}
      <small class="bad">Damaged or not a PDF.</small>
    {:else}
      <small class="stats">
        {plural(file.pages.length, 'page')}, {formatSize(file.size)}{file.signed ? ', signed' : ''}
      </small>
    {/if}
  </div>
  {@render children?.()}
</div>

<style>
  .row {
    background: var(--row);
    border: 1px solid var(--line);
    border-radius: 16px;
    padding: 12px;
    display: flex;
    gap: 12px;
    align-items: center;
    color: var(--muted);
  }

  .text {
    flex: 1;
    min-width: 0;
  }

  b {
    display: block;
    color: var(--strong);
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  small {
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }

  .stats {
    font-family: var(--font-mono);
    font-weight: 500;
  }

  .bad {
    color: var(--danger);
  }
</style>
