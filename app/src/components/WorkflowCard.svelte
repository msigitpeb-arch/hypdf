<script lang="ts">
  import { enter } from '../lib/route.svelte';
  import { findTool } from '../lib/tools';
  import Icon from './Icon.svelte';

  const tool = findTool('workflow');
  const chips = ['Merge', 'Compress', 'Zip'];
</script>

<button type="button" class="card" onclick={() => enter('workflow')}>
  <div class="top">
    <span class="disc" aria-hidden="true">
      <Icon name={tool.icon} size={20} />
    </span>
    <div class="text">
      <b>{tool.name}</b>
      <span>{tool.summary}</span>
    </div>
  </div>
  <div class="bottom">
    <div class="chips" aria-hidden="true">
      {#each chips as chip, index (chip)}
        {#if index > 0}<Icon name="arrow-right" size={14} />{/if}
        <span class="chip">{chip}</span>
      {/each}
    </div>
    <span class="go" aria-hidden="true">
      <Icon name="arrow-up-right" size={20} />
    </span>
  </div>
</button>

<style>
  .card {
    width: 100%;
    display: grid;
    gap: 20px;
    padding: 20px;
    background: var(--lime);
    border: 1px solid var(--lime-line);
    border-radius: 24px;
    text-align: left;
  }

  .top {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .disc {
    width: 40px;
    height: 40px;
    border-radius: 999px;
    flex: none;
    display: grid;
    place-items: center;
    background: var(--lime-disc);
    color: var(--on-disc);
  }

  .text {
    display: grid;
    gap: 2px;
  }

  .text b {
    font-family: var(--font-heading);
    font-weight: 600;
    font-size: 18px;
    line-height: 24px;
    color: var(--strong);
  }

  .text span {
    font-size: 14px;
    color: var(--muted);
  }

  .bottom {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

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

  .go {
    width: 40px;
    height: 40px;
    border-radius: 999px;
    flex: none;
    display: grid;
    place-items: center;
    background: var(--primary);
    color: var(--on-primary);
    transition: background-color 150ms;
  }

  .card:hover .go {
    background: var(--primary-hover);
  }
</style>
