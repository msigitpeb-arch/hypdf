<script lang="ts">
  import { EXAMPLES, saved, type Saved } from '../lib/saved.svelte';
  import type { Settings } from '../lib/workflow';
  import Icon from './Icon.svelte';

  interface Props {
    /** The steps on screen. */
    steps: Settings[];
    name: string;
    open: (workflow: Saved) => void;
  }
  let { steps, name = $bindable(), open }: Props = $props();

  const isSaved = $derived(saved.all.some((workflow) => workflow.name === name));
  let choice = $state('');

  function choose() {
    const found = [...saved.all, ...EXAMPLES].find((workflow) => workflow.name === choice);
    choice = '';
    if (found) open(found);
  }

  function store(event: SubmitEvent) {
    event.preventDefault();
    name = name.trim();
    if (name) saved.save({ name, steps });
  }
</script>

<form class="bar" onsubmit={store}>
  <select bind:value={choice} onchange={choose} aria-label="Open a workflow">
    <option value="">Open a workflow</option>
    {#if saved.all.length > 0}
      <optgroup label="Saved">
        {#each saved.all as workflow (workflow.name)}<option>{workflow.name}</option>{/each}
      </optgroup>
    {/if}
    <optgroup label="Examples">
      {#each EXAMPLES as workflow (workflow.name)}<option>{workflow.name}</option>{/each}
    </optgroup>
  </select>
  <input bind:value={name} placeholder="Name to save it" aria-label="Workflow name" maxlength="60" />
  <button class="secondary" disabled={name.trim() === '' || steps.length === 0}>
    <Icon name="floppy-disk" />{isSaved ? 'Update' : 'Save'}
  </button>
  {#if isSaved}
    <button type="button" class="icon-button" aria-label="Delete the saved workflow {name}" title="Delete" onclick={() => saved.remove(name)}>
      <Icon name="trash" />
    </button>
  {/if}
</form>

<style>
  form {
    flex-wrap: nowrap;
  }

  select,
  input {
    flex: 1;
    min-width: 0;
    font-size: 14px;
  }
</style>
