<script lang="ts">
  import { moveItem, sortable } from '../lib/sortable';
  import { inOrder, type Plan, type Step } from '../lib/workflow';
  import StepRow from './StepRow.svelte';

  interface Props {
    steps: Step[];
    plan: Plan;
    /** Whether there are files, so that results can be counted. */
    counted: boolean;
  }
  let { steps = $bindable(), plan, counted }: Props = $props();
  let drag = $state.raw<{ from: number; to: number } | null>(null);

  const move = (from: number, to: number) => (steps = inOrder(moveItem(steps, from, to)));

  function moveByKey(event: KeyboardEvent, index: number) {
    if (!event.altKey) return;
    if (event.key === 'ArrowUp' && index > 0) move(index, index - 1);
    else if (event.key === 'ArrowDown') move(index, index + 2);
    else return;
    event.preventDefault();
    const handle = event.currentTarget as HTMLElement;
    requestAnimationFrame(() => handle.focus());
  }
</script>

{#if steps.length === 0}
  <p class="hint">Add steps below. They run from top to bottom.</p>
{/if}
<ol
  {@attach sortable({ handle: '.handle', axis: 'y', hover: (next) => (drag = next), move })}
  aria-label="Steps in order"
>
  {#each steps as step, index (step.key)}
    <li
      data-index={index}
      class={{
        dragged: drag?.from === index,
        before: drag?.to === index,
        after: drag?.to === index + 1 && index + 1 === steps.length,
      }}
    >
      <StepRow
        bind:step={steps[index]!}
        number={index + 1}
        result={counted ? plan.after.get(step.key) : undefined}
        problem={plan.problem?.key === step.key ? plan.problem.text : undefined}
        moveByKey={(event) => moveByKey(event, index)}
        remove={() => (steps = steps.filter((other) => other !== step))}
      />
    </li>
  {/each}
</ol>

<style>
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 8px;
  }

  li {
    position: relative;
    min-width: 0;
  }

  .dragged {
    opacity: 0.4;
  }

  .before::before,
  .after::after {
    content: '';
    position: absolute;
    left: 0;
    right: 0;
    top: -6px;
    height: 4px;
    border-radius: 2px;
    background: var(--focus);
  }

  .after::after {
    top: auto;
    bottom: -6px;
  }
</style>
