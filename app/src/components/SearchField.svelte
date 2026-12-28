<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';

  let {
    value = $bindable(''),
    label,
    width = '100%',
    onkeydown,
    trailing,
  }: {
    value: string;
    label: string;
    width?: string;
    onkeydown?: (event: KeyboardEvent) => void;
    trailing?: Snippet;
  } = $props();

  let field = $state<HTMLInputElement>();

  export function select() {
    field?.select();
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') value = '';
    onkeydown?.(event);
  }
</script>

<div class="search" style:width>
  <Icon name="magnifying-glass" size={16} />
  <input
    bind:this={field}
    bind:value
    class={{ 'has-trailing': Boolean(trailing) }}
    onkeydown={handleKeydown}
    aria-label={label}
    placeholder={label}
    spellcheck="false"
  />
  {#if trailing}
    {@render trailing()}
  {/if}
</div>

<style>
  .search {
    position: relative;
    color: var(--muted);
  }

  .search :global(.icon) {
    position: absolute;
    left: 12px;
    top: 50%;
    transform: translateY(-50%);
    pointer-events: none;
  }

  input {
    width: 100%;
    height: 38px;
    padding: 6px 12px 6px 34px;
    font-size: 13px;
    border-radius: 12px;
    border-color: var(--control);
  }

  input.has-trailing {
    padding-right: 56px;
  }
</style>
