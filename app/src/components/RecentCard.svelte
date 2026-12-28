<script lang="ts">
  import { history } from '../lib/history.svelte';
  import { home } from '../lib/route.svelte';
  import HeroCard from './HeroCard.svelte';
  import ToolTile from './ToolTile.svelte';

  const preview = $derived(history.items.slice(0, 3));

  function openRecent() {
    home.view = 'recent';
    scrollTo(0, 0);
  }
</script>

<HeroCard
  icon="clock-counter-clockwise"
  title="Recent Files"
  text={preview.length > 0 ? 'See what you worked on.' : 'Files you save here show up in this list.'}
  background="--periwinkle"
  label="View All"
  onclick={openRecent}
>
  <div class="tiles" aria-hidden="true">
    {#each preview as item (item.id)}
      <ToolTile toolId={item.tool} size={32} />
    {/each}
  </div>
</HeroCard>

<style>
  .tiles {
    display: flex;
    align-items: center;
    gap: 6px;
  }
</style>
