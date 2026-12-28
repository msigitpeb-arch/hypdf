<script lang="ts">
  import { askToReplace } from '../lib/engine';
  import { plural } from '../lib/format';
  import { enter } from '../lib/route.svelte';
  import { isDraftUnsaved, openWorkflow, saved, type Saved } from '../lib/saved.svelte';
  import Icon from './Icon.svelte';

  async function open(workflow: Saved) {
    if (isDraftUnsaved() && !(await askToReplace())) return;
    openWorkflow(workflow);
    enter('workflow');
  }
</script>

{#if saved.all.length > 0}
  <section class="panel" aria-label="Saved Workflows">
    {#each saved.all as workflow (workflow.name)}
      <div class="row">
        <button type="button" class="open" onclick={() => open(workflow)}>
          <b>{workflow.name}</b>
          <span>{plural(workflow.steps.length, 'step')}</span>
        </button>
        <button
          type="button"
          class="icon-button"
          aria-label="Delete {workflow.name}"
          title="Delete"
          onclick={() => saved.remove(workflow.name)}
        >
          <Icon name="trash" />
        </button>
      </div>
    {/each}
  </section>
{:else}
  <section class="empty">
    <b>No saved workflows yet.</b>
    <p>Build one in Workflow Builder and save it under a name.</p>
    <button type="button" class="secondary" onclick={() => enter('workflow')}>
      Open Workflow Builder
    </button>
  </section>
{/if}

<style>
  .panel {
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: 24px;
    padding: 20px;
    display: grid;
    gap: 8px;
  }

  .row {
    min-height: 70px;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 12px 8px 16px;
    background: var(--row);
    border: 1px solid var(--line);
    border-radius: 16px;
    transition: background-color 150ms, border-color 150ms;
  }

  .row:hover {
    background: var(--card);
    border-color: var(--control);
  }

  .open {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: 2px;
    padding: 6px 0;
    text-align: left;
  }

  .open b {
    font-family: var(--font-heading);
    font-weight: 600;
    font-size: 16px;
    line-height: 22px;
    color: var(--strong);
  }

  .open span {
    font-size: 14px;
    color: var(--muted);
  }

  .empty {
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: 24px;
    padding: 32px 24px;
    display: grid;
    justify-items: start;
    gap: 8px;
  }

  .empty b {
    font-family: var(--font-heading);
    font-weight: 600;
    font-size: 16px;
    color: var(--strong);
  }

  .empty p {
    font-size: 14px;
    color: var(--muted);
  }

  .empty button {
    margin-top: 8px;
  }
</style>
