<script lang="ts">
  import { onMount } from 'svelte';
  import { dragText } from '../lib/fit';
  import { quickDrop } from '../lib/quickdrop.svelte';
  import HeroHead from './HeroHead.svelte';
  import QuickDropMessages from './QuickDropMessages.svelte';

  let { over = false, count = 0 }: { over?: boolean; count?: number } = $props();

  let chooseButton = $state<HTMLButtonElement>();

  onMount(() => {
    if (!quickDrop.focusChooseOnClear) return;
    quickDrop.focusChooseOnClear = false;
    chooseButton?.focus();
  });
</script>

<section class="quickdrop card" aria-label="Quick Drop">
  <HeroHead
    icon="upload-simple"
    title="Quick Drop"
    text="See the tools that fit."
  />

  <button
    bind:this={chooseButton}
    type="button"
    class={['choose', { over }]}
    aria-disabled={quickDrop.loading}
    onclick={() => quickDrop.choose()}
  >
    {over ? dragText(count) : quickDrop.loading ? 'Opening' : 'Choose PDF or Image'}
  </button>

  <QuickDropMessages />
</section>

<style>
  .card {
    height: 100%;
    display: grid;
    align-content: space-between;
    gap: 20px;
    padding: 20px;
    background: var(--pink);
    border: 1px solid var(--lime-line);
    border-radius: 24px;
  }

  .choose {
    width: 100%;
    height: 52px;
    padding: 0 16px;
    border: 1px dashed var(--control);
    border-radius: 12px;
    background: var(--pink-field);
    color: var(--strong);
    font-size: 14px;
    font-weight: 500;
    transition:
      background-color 150ms,
      border-color 150ms;
  }

  .choose:hover:not([aria-disabled='true']) {
    border-color: var(--strong);
  }

  .choose.over {
    border-style: solid;
    border-color: var(--focus);
    background: var(--selected);
  }
</style>
