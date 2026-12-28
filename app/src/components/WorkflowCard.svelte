<script lang="ts">
  import { enter } from '../lib/route.svelte';
  import { findTool } from '../lib/tools';
  import HeroCard from './HeroCard.svelte';
  import Icon from './Icon.svelte';

  const tool = findTool('workflow');
  const chips = ['Merge', 'Compress', 'Zip'];
</script>

<HeroCard
  icon={tool.icon}
  title={tool.name}
  text={tool.summary}
  background="--lime"
  onclick={() => enter('workflow')}
>
  <div class="chips" aria-hidden="true">
    {#each chips as chip, index (chip)}
      {#if index > 0}<Icon name="arrow-right" size={14} />{/if}
      <span class="chip">{chip}</span>
    {/each}
  </div>
</HeroCard>

<style>
  .chips {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    color: var(--muted);
  }

  .chip {
    padding: 4px 12px;
    border-radius: 999px;
    background: var(--row);
    border: 1px solid var(--line);
    color: var(--strong);
    font-size: 12px;
    font-weight: 500;
  }
</style>
