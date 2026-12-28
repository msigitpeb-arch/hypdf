<script lang="ts">
  import type { Theme } from '../lib/engine';
  import { theme } from '../lib/theme.svelte';
  import Icon from './Icon.svelte';

  const options: { id: Theme; label: string; icon: string }[] = [
    { id: 'light', label: 'Light', icon: 'sun' },
    { id: 'dark', label: 'Dark', icon: 'moon' },
  ];
</script>

<div class="switch" role="group" aria-label="Theme">
  {#each options as option (option.id)}
    <button
      type="button"
      class={{ active: theme.current === option.id }}
      aria-pressed={theme.current === option.id}
      onclick={() => theme.choose(option.id)}
    >
      <Icon name={option.icon} size={16} />
      {option.label}
    </button>
  {/each}
</div>

<style>
  .switch {
    display: grid;
    grid-template-columns: 1fr 1fr;
    width: 100%;
    gap: 2px;
    padding: 3px;
    border-radius: 999px;
    background: var(--row);
    border: 1px solid var(--line);
  }

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 5px 12px;
    border-radius: 999px;
    font-size: 13px;
    font-weight: 500;
    color: var(--muted);
    transition: background-color 150ms, color 150ms;
  }

  button:hover:not(.active) {
    color: var(--strong);
  }

  .active {
    background: var(--active);
    color: var(--on-active);
  }
</style>
