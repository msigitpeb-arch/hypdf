<script lang="ts">
  interface Props {
    /** Name and value. */
    options: readonly (readonly [string, string])[];
    value: string;
  }
  let { options, value = $bindable() }: Props = $props();
</script>

<div role="group" aria-label="Colour">
  {#each options as [name, colour] (colour)}
    <button
      type="button"
      aria-label={name}
      title={name}
      aria-pressed={value === colour}
      style:--colour={colour}
      onclick={() => (value = colour)}
    ></button>
  {/each}
</div>

<style>
  div {
    display: flex;
    gap: 8px;
  }

  button {
    width: 28px;
    height: 28px;
    padding: 0;
    border-radius: 50%;
    background: var(--colour);
    border: 1px solid var(--control);
  }

  [aria-pressed='true'] {
    outline: 2px solid var(--strong);
    outline-offset: 2px;
  }
</style>
