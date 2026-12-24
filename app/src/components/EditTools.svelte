<script lang="ts">
  import { COLOURS, HINTS, MODES, type Mode } from '../lib/edits';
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
    <div class="colours" role="group" aria-label="Colour">
      {#each COLOURS as [name, value] (value)}
        <button
          aria-label={name}
          title={name}
          aria-pressed={colour === value}
          style:--colour={value}
          onclick={() => (colour = value)}
        ></button>
      {/each}
    </div>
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
    border-radius: 8px;
    background: var(--raised);
    font-size: 14px;
    font-weight: 500;
    transition: background 0.2s;
  }

  .modes button:hover {
    background: var(--line);
  }

  .modes [aria-pressed='true'],
  .modes [aria-pressed='true']:hover {
    background: var(--accent);
    color: var(--strong);
  }

  .colours {
    display: flex;
    gap: 8px;
  }

  .colours button {
    width: 28px;
    height: 28px;
    padding: 0;
    border-radius: 50%;
    background: var(--colour);
    border: 1px solid var(--control);
  }

  .colours [aria-pressed='true'] {
    outline: 2px solid var(--strong);
    outline-offset: 2px;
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
