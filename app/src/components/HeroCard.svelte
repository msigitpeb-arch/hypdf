<script lang="ts">
  import type { Snippet } from 'svelte';
  import HeroHead from './HeroHead.svelte';
  import Icon from './Icon.svelte';

  let {
    icon,
    title,
    text,
    background,
    label,
    onclick,
    children,
  }: {
    icon: string;
    title: string;
    text: string;
    background: string;
    label?: string;
    onclick: () => void;
    children: Snippet;
  } = $props();
</script>

<button type="button" class="card" style:--card-bg={`var(${background})`} {onclick}>
  <HeroHead {icon} {title} {text} />
  <div class="bottom">
    {@render children()}
    <div class="trailing">
      {#if label}<span>{label}</span>{/if}
      <span class="go" aria-hidden="true">
        <Icon name="arrow-up-right" size={20} />
      </span>
    </div>
  </div>
</button>

<style>
  .card {
    width: 100%;
    height: 100%;
    display: grid;
    align-content: space-between;
    gap: 20px;
    padding: 20px;
    background: var(--card-bg);
    border: 1px solid var(--lime-line);
    border-radius: 24px;
    text-align: left;
  }

  .bottom {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .trailing {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 14px;
    font-weight: 500;
    color: var(--strong);
    margin-left: auto;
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
