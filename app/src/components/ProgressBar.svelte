<script lang="ts">
  import type { Progress } from '../lib/engine';
  import Track from './Track.svelte';

  let { progress, cancel }: { progress: Progress | null; cancel: () => void } = $props();

  const NAMES = {
    combine: 'Building the PDF',
    read: 'Reading the text',
    compress: 'Compressing',
    fit: 'Finding the best quality for this size',
    check: 'Comparing every page with the original',
    draw: 'Saving pages as images',
  };
  const UNITS = { combine: '', compress: 'Image', fit: '', check: 'Page', draw: 'Page', read: 'Page' };

  let stopping = $state(false);
  const name = $derived(progress ? NAMES[progress.step] : 'Starting');
  const unit = $derived(progress ? UNITS[progress.step] : '');
  const known = $derived(progress !== null && progress.total > 0 && unit !== '');
  const several = $derived(progress !== null && progress.files > 1);
  const share = $derived.by(() => {
    if (!progress) return 0;
    const step = known ? progress.done / progress.total : 0;
    return (several ? (progress.file - 1 + step) / progress.files : step) * 100;
  });
  const measured = $derived(known || several);
</script>

<div class="bar">
  <div class="status">
    <div class="line">
      <b>{stopping ? 'Stopping' : name}</b>
      {#if several && progress}
        <span>File {progress.file} of {progress.files}</span>
      {:else if known && progress}
        <span>{unit} {progress.done} of {progress.total}</span>
      {/if}
    </div>
    <Track label={name} share={measured ? share : null} />
  </div>
  <button
    class="secondary"
    disabled={stopping}
    onclick={() => {
      stopping = true;
      cancel();
    }}>Cancel</button
  >
</div>

<style>
  .bar {
    flex-wrap: nowrap;
    gap: 24px;
  }

  .status {
    flex: 1;
  }

  .line {
    display: flex;
    justify-content: space-between;
    font-size: 14px;
    margin-bottom: 8px;
    font-variant-numeric: tabular-nums;
  }

  b {
    color: var(--strong);
    font-weight: 500;
  }
</style>
