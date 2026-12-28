<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { dragText } from '../lib/fit';
  import { formatSize, plural } from '../lib/format';
  import { quickDrop } from '../lib/quickdrop.svelte';
  import QuickDropMessages from './QuickDropMessages.svelte';

  let { over = false, count = 0 }: { over?: boolean; count?: number } = $props();

  let addMoreButton = $state<HTMLButtonElement>();

  onMount(() => {
    void tick().then(() => {
      if (document.activeElement === document.body) addMoreButton?.focus();
    });
  });

  function clear() {
    quickDrop.clear();
    quickDrop.focusChooseOnClear = true;
  }

  const isLocked = $derived(
    quickDrop.files.length === 1 && quickDrop.files[0]?.problem === 'locked',
  );
  const totalBytes = $derived(quickDrop.files.reduce((sum, file) => sum + file.size, 0));
  const totalPages = $derived(quickDrop.files.reduce((sum, file) => sum + file.pages.length, 0));

  const addedHeading = $derived(
    quickDrop.kind === 'image'
      ? `${plural(quickDrop.files.length, 'image')} added`
      : `${plural(quickDrop.files.length, 'PDF')} added`,
  );

  const fileNames = $derived.by(() => {
    const shown = quickDrop.files
      .slice(0, 3)
      .map((file) => file.name)
      .join(', ');
    const rest = quickDrop.files.length - 3;
    return rest > 0 ? `${shown}, and ${rest} more` : shown;
  });
</script>

<section class={['quickdrop', 'filled', { over }]} aria-label="Quick Drop">
  <div class="row">
    <div class="copy" aria-live="polite">
      <h2>{over ? dragText(count) : addedHeading}</h2>
      <p class="subtitle">
        {quickDrop.files.length === 1
          ? 'Choose what to do with it.'
          : 'Choose what to do with them.'}
      </p>
      <div class="meta">
        <span class="names" title={quickDrop.files.map((file) => file.name).join(', ')}>
          {fileNames}
        </span>
        {#if isLocked}
          <span>Locked, <span class="stats">{formatSize(totalBytes)}</span></span>
        {:else if quickDrop.kind === 'image'}
          <span class="stats">{plural(quickDrop.files.length, 'image')}, {formatSize(totalBytes)}</span>
        {:else}
          <span class="stats">{plural(totalPages, 'page')}, {formatSize(totalBytes)}</span>
        {/if}
      </div>
    </div>

    <div class="actions">
      <button
        bind:this={addMoreButton}
        type="button"
        class="secondary"
        aria-disabled={quickDrop.loading}
        onclick={() => quickDrop.choose()}
      >
        Add More
      </button>
      <button
        type="button"
        class="secondary"
        disabled={quickDrop.loading}
        onclick={clear}
      >
        Clear
      </button>
    </div>
  </div>

  <QuickDropMessages />
</section>

<style>
  .filled {
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: 24px;
    padding: 20px;
    display: grid;
    gap: 10px;
    transition:
      background-color 150ms,
      border-color 150ms;
  }

  .filled.over {
    border-color: var(--focus);
    background: var(--selected);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }

  .copy {
    flex: 1;
    min-width: 220px;
    display: grid;
    gap: 4px;
  }

  .subtitle {
    font-size: 14px;
    color: var(--muted);
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 10px;
    font-size: 14px;
    color: var(--muted);
  }

  .names {
    font-family: var(--font-body);
    color: var(--strong);
  }

  .stats {
    font-family: var(--font-mono);
    font-size: 12px;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-left: auto;
  }
</style>
