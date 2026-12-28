<script lang="ts">
  import { plural } from '../lib/format';
  import { isLast, KINDS, type Step } from '../lib/workflow';
  import Icon from './Icon.svelte';
  import StepSettings from './StepSettings.svelte';

  interface Props {
    step: Step;
    number: number;
    /** What the step leaves, once there are files. */
    result?: { files: number; pages: number };
    problem?: string;
    moveByKey: (event: KeyboardEvent) => void;
    remove: () => void;
  }
  let { step = $bindable(), number, result, problem, moveByKey, remove }: Props = $props();

  const { name, icon } = $derived(KINDS[step.kind]);
</script>

<div class={['row', { bad: problem }]}>
  <div class="head">
    {#if isLast(step)}
      <span class="fixed" title="Always runs at the end"><Icon name={icon} /></span>
    {:else}
      <button
        class="icon-button handle"
        aria-label="Move {name}. Use Alt and the arrow keys."
        title="Drag, or press Alt+Up and Alt+Down"
        onkeydown={moveByKey}
      >
        <Icon name="dots-six-vertical" />
      </button>
      <Icon name={icon} />
    {/if}
    <b>{number}. {name}</b>
    {#if result}
      <span class="result">{plural(result.files, 'file')}, {plural(result.pages, 'page')}</span>
    {/if}
    <button class="icon-button" aria-label="Remove {name}" title="Remove" onclick={remove}>
      <Icon name="x" />
    </button>
  </div>
  {#if step.kind !== 'merge' && step.kind !== 'zip'}
    <div class="settings"><StepSettings bind:step /></div>
  {/if}
  {#if problem}<p class="error" role="alert">{problem}</p>{/if}
</div>

<style>
  .row {
    background: var(--row);
    border: 1px solid var(--line);
    border-radius: 16px;
    padding: 8px;
  }

  .bad {
    border-color: var(--danger);
  }

  .head {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .head > :global(.icon),
  .fixed {
    color: var(--muted);
  }

  .fixed {
    padding: 8px;
  }

  b {
    flex: 1;
    color: var(--strong);
    font-weight: 500;
  }

  .result {
    font-family: var(--font-mono);
    font-weight: 500;
    font-size: 12px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }

  .settings {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: center;
    padding: 4px 8px 8px 44px;
  }

  .handle {
    cursor: grab;
    touch-action: none;
  }

  .error {
    padding: 0 8px 8px 44px;
    color: var(--danger);
  }
</style>
