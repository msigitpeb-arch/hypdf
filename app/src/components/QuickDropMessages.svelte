<script lang="ts">
  import { quickDrop } from '../lib/quickdrop.svelte';
</script>

{#if quickDrop.messages.length > 0}
  <div class="alerts" role="alert">
    {#each quickDrop.messages as message}
      <p>{message}</p>
    {/each}
  </div>
{/if}

<style>
  .alerts {
    display: grid;
    gap: 2px;
    color: var(--danger);
    font-size: 14px;
  }
</style>
