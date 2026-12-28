<script lang="ts">
  import { updates } from '../lib/updates.svelte';
  import Icon from './Icon.svelte';

  let { full = false }: { full?: boolean } = $props();

  const label = $derived.by(() => {
    if (updates.stage === 'downloading') return 'Downloading update';
    if (updates.stage === 'found') return `Update to ${updates.version?.version}`;
    return 'Restart to update';
  });
</script>

{#if updates.version}
  <button type="button" class={['secondary', { full }]} onclick={() => updates.show()}>
    <Icon name="download-simple" />{label}
  </button>
{/if}

<style>
  .full {
    width: 100%;
  }
</style>
