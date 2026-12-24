<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    /** The page being worked on. */
    children: Snippet;
    /** Stays in view while the page scrolls. */
    options: Snippet;
  }
  let { children, options }: Props = $props();
</script>

<div class="layout">
  <div class="view">{@render children()}</div>
  <div class="options stack">{@render options()}</div>
</div>

<style>
  .layout {
    display: grid;
    grid-template-columns: 1fr 320px;
    gap: 32px;
    align-items: start;
  }

  .view {
    min-width: 0;
  }

  .options {
    min-width: 0;
    position: sticky;
    top: 80px;
    /* Between the header and the bar with the main button. */
    max-height: calc(100vh - 176px);
    overflow-y: auto;
    margin: -4px;
    padding: 4px;
  }
</style>
