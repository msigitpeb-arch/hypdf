<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import Icon from '../components/Icon.svelte';
  import MergeFiles, { type Entry } from '../components/MergeFiles.svelte';
  import SavedWorkflows from '../components/SavedWorkflows.svelte';
  import StepList from '../components/StepList.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { chooseFor, produce } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { allPages } from '../lib/parts';
  import { parseRanges } from '../lib/ranges';
  import { draft } from '../lib/saved.svelte';
  import { findTool } from '../lib/tools';
  import { inOrder, isLast, KINDS, newStep, plan, type Kind } from '../lib/workflow';

  const job = new Job();
  let entries = $state<Entry[]>([]);

  const pagesOf = ({ file, range }: Entry) =>
    range.trim() === '' ? allPages(file) : (parseRanges(range, file.pages.length).groups?.flat() ?? []);
  const inputs = $derived(entries.map((entry) => ({ file: entry.file, pages: pagesOf(entry) })));
  const badFile = $derived(inputs.some(({ file, pages }) => file.problem || pages.length === 0));
  const planned = $derived(plan(inputs, draft.steps));
  const count = $derived(planned.order.parts.length);
  const compress = $derived(draft.steps.find((step) => step.kind === 'compress'));
  const limit = $derived(
    compress?.kind === 'compress' && compress.mode === 'target'
      ? `${compress.amount} ${compress.unit}`
      : undefined,
  );
  const reason = $derived.by(() => {
    if (draft.steps.length === 0) return 'Add at least one step.';
    if (entries.length === 0) return 'Add the files to run it on.';
    if (badFile) return 'Remove the files that cannot be used, or correct their pages.';
    return planned.problem ? 'Correct the step marked in red.' : null;
  });

  const isUsed = (kind: Kind) => draft.steps.some((step) => step.kind === kind && isLast(step));
  const addStep = (kind: Kind) => (draft.steps = inOrder([...draft.steps, newStep(KINDS[kind].start)]));

  function run() {
    const { order } = planned;
    const first = order.parts[0]?.name ?? '';
    const untouched = entries.some(({ file }) => baseName(file.name) === first);
    const suggested = untouched ? `${first} new` : first;
    return job.run(() => chooseFor(order.target, suggested), (path) => produce(order, path));
  }
</script>

<ToolPage
  tool={findTool('workflow')}
  {job}
  note="{plural(draft.steps.length, 'step')} on {plural(entries.length, 'file')}."
  {limit}
  wide
  restart={() => (entries = [])}
  {action}
>
  <div class="columns">
    <section class="stack" aria-label="Files">
      <h2>Files</h2>
      {#if entries.length > 0}<MergeFiles bind:entries />{/if}
      <AddFiles
        multiple
        compact={entries.length > 0}
        disabled={job.running}
        add={(files) => entries.push(...files.map((file) => ({ file, range: '' })))}
      />
    </section>
    <section class="stack" aria-label="Steps">
      <h2>Steps</h2>
      <SavedWorkflows
        steps={$state.snapshot(draft.steps)}
        bind:name={draft.name}
        open={(workflow) => {
          draft.steps = workflow.steps.map(newStep);
          draft.name = workflow.name;
        }}
      />
      <StepList bind:steps={draft.steps} plan={planned} counted={entries.length > 0} />
      <div class="kinds" role="group" aria-label="Add a step">
        {#each Object.entries(KINDS) as [kind, { name: label, icon }] (kind)}
          <button class="secondary" disabled={isUsed(kind as Kind)} onclick={() => addStep(kind as Kind)}>
            <Icon name={icon} />{label}
          </button>
        {/each}
      </div>
    </section>
  </div>
</ToolPage>

{#snippet action()}
  <div class="bar">
    <span class="hint" aria-live="polite">{reason ?? ''}</span>
    <button class="primary" disabled={reason !== null} onclick={run}>
      {#if reason}Run workflow{:else}Run and save {plural(count, 'file')}{planned.order.target === 'zip' ? ' in a zip' : ''}{/if}
    </button>
  </div>
{/snippet}

<style>
  .columns {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
    gap: 32px;
    align-items: start;
  }

  section {
    grid-template-columns: minmax(0, 1fr);
  }

  @media (max-width: 1000px) {
    .columns {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  h2 {
    font-size: 16px;
    font-weight: 600;
  }

  .kinds {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
