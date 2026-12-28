<script lang="ts">
  import { COLOURS, HINTS, MODES, type Mode } from '../lib/edits';
  import Colours from './Colours.svelte';
  import Icon from './Icon.svelte';

  interface Props {
    mode: Mode;
    colour: string;
    fontSize: number;
    lineWidth: number;
  }
  let {
    mode = $bindable(),
    colour = $bindable(),
    fontSize = $bindable(),
    lineWidth = $bindable(),
  }: Props = $props();

  const SIZES = [8, 9, 10, 11, 12, 14, 16, 18, 24, 32, 48];
  const WIDTHS = [1, 2, 3, 5, 8];
</script>

<div class="modes" role="group" aria-label="Tool">
  {#each MODES as [key, label, icon] (key)}
    <button aria-pressed={mode === key} onclick={() => (mode = key)}><Icon name={icon} />{label}</button>
  {/each}
</div>
<p class="hint">{HINTS[mode]}</p>
{#if mode !== 'text'}
  <div class="bar">
    <Colours options={COLOURS} bind:value={colour} />
    {#if mode === 'note'}
      <label class="size">
        Size
        <select bind:value={fontSize}>
          {#each SIZES as size (size)}<option value={size}>{size} pt</option>{/each}
        </select>
      </label>
    {:else if mode === 'rectangle' || mode === 'pen'}
      <label class="size">
        Line
        <select bind:value={lineWidth}>
          {#each WIDTHS as width (width)}<option value={width}>{width} pt</option>{/each}
        </select>
      </label>
    {/if}
  </div>
{/if}

<style>
  .modes {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .modes button {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 9px 12px;
    border-radius: 12px;
    background: var(--raised);
    font-size: 14px;
    font-weight: 500;
    transition: background 150ms;
  }

  .modes button:hover {
    background: var(--raised-hover);
  }

  .modes [aria-pressed='true'],
  .modes [aria-pressed='true']:hover {
    background: var(--active);
    color: var(--on-active);
  }

  .size {
    display: flex;
    gap: 8px;
    align-items: center;
    font-size: 14px;
  }

  select {
    padding: 5px 8px;
  }
</style>
