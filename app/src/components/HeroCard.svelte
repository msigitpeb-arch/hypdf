<script lang="ts">
  import type { Snippet } from 'svelte';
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
  <div class="top">
    <span class="disc" aria-hidden="true">
      <Icon name={icon} size={20} />
    </span>
    <div class="text">
      <b>{title}</b>
      <span>{text}</span>
    </div>
  </div>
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
    display: grid;
    align-content: space-between;
    gap: 20px;
    padding: 20px;
    background: var(--card-bg);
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
