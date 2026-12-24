<script lang="ts">
  import type { Progress } from '../lib/engine';

  let { progress, cancel }: { progress: Progress | null; cancel: () => void } = $props();

  const NAMES = {
    combine: 'Building the PDF',
    compress: 'Compressing',
    fit: 'Finding the best quality for this size',
    check: 'Comparing every page with the original',
  };
  const UNITS = { combine: '', compress: 'Image', fit: '', check: 'Page' };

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
    <div
      class="track"
      role="progressbar"
      aria-label={name}
      aria-valuenow={measured ? Math.round(share) : undefined}
    >
      <div class={{ unknown: !measured }} style:width={measured ? `${share}%` : undefined}></div>
    </div>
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

  .track {
    height: 6px;
    border-radius: 3px;
    background: var(--raised);
    overflow: hidden;
  }

  .track div {
    height: 100%;
    border-radius: 3px;
    background: var(--icon);
    transition: width 0.2s;
  }

  .unknown {
    width: 30%;
    animation: slide 1.4s ease-in-out infinite alternate;
  }

  @keyframes slide {
    to {
      transform: translateX(233%);
    }
  }
</style>
