<script lang="ts">
  import { SIDES } from '../lib/crop';
  import { UNITS } from '../lib/format';
  import type { Step, Turn } from '../lib/workflow';
  import Segments from './Segments.svelte';

  let { step = $bindable() }: { step: Step } = $props();

  const TURNS: [Turn, string][] = [['90', 'Right'], ['180', 'Upside down'], ['270', 'Left']];
  const MODES = [['lossless', 'No changes'], ['target', 'Target size']] as const;
</script>

{#if step.kind === 'keep' || step.kind === 'remove' || step.kind === 'rotate'}
  <label>
    Pages
    <input
      bind:value={step.pages}
      placeholder={step.kind === 'rotate' ? 'All pages' : '1-5, 8, 12-'}
      spellcheck="false"
    />
  </label>
{/if}
{#if step.kind === 'rotate'}
  <Segments label="Turn" options={TURNS} bind:value={step.turn} />
{:else if step.kind === 'crop'}
  {#each SIDES as side (side)}
    <label><span class="side">{side}</span><input type="number" min="0" bind:value={step.margins[side]} /></label>
  {/each}
  <span class="hint">mm</span>
{:else if step.kind === 'split'}
  <label>Pages in each file<input type="number" min="1" bind:value={step.size} /></label>
{:else if step.kind === 'compress'}
  <Segments label="Compression" options={MODES} bind:value={step.mode} />
  {#if step.mode === 'target'}
    <label>Largest size<input type="number" min="0" step="any" bind:value={step.amount} /></label>
    <select bind:value={step.unit} aria-label="Unit">
      {#each Object.keys(UNITS).reverse() as name (name)}<option>{name}</option>{/each}
    </select>
    <p class="hint">Re-encodes scans and photos, and only as much as needed.</p>
  {/if}
{/if}

<style>
  label {
    display: inline-flex;
    gap: 8px;
    align-items: center;
    font-size: 14px;
  }

  input,
  select {
    background: var(--surface);
    font-size: 14px;
    padding: 6px 10px;
  }

  input {
    width: 150px;
  }

  input[type='number'] {
    width: 72px;
  }

  .side::first-letter {
    text-transform: uppercase;
  }

  .side {
    display: inline-block;
  }
</style>
