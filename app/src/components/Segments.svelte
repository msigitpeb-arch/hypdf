<script lang="ts" generics="T extends string">
  interface Props {
    label: string;
    options: readonly (readonly [T, string])[];
    value: T;
  }
  let { label, options, value = $bindable() }: Props = $props();
</script>

<div class="segments" role="group" aria-label={label}>
  {#each options as [key, text] (key)}
    <button type="button" aria-pressed={value === key} onclick={() => (value = key)}>{text}</button>
  {/each}
</div>

<style>
  .segments {
    display: inline-flex;
    background: var(--row);
    box-shadow: inset 0 0 0 1px var(--line);
    padding: 4px;
    border-radius: 12px;
    justify-self: start;
  }

  button {
    font-size: 14px;
    font-weight: 500;
    padding: 6px 16px;
    border-radius: 8px;
    transition: background 150ms;
  }

  button:hover {
    background: var(--raised);
  }

  [aria-pressed='true'],
  [aria-pressed='true']:hover {
    background: var(--active);
    color: var(--on-active);
  }
</style>
