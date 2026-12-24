<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import ChangeList from '../components/ChangeList.svelte';
  import EditPage from '../components/EditPage.svelte';
  import EditTools from '../components/EditTools.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import Icon from '../components/Icon.svelte';
  import Pager from '../components/Pager.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { commit, EMPTY, redo, toRgb, undo, type History, type Mode } from '../lib/edits';
  import { askToDiscard, chooseTarget, edit, type Change, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { findTool } from '../lib/tools';

  const job = new Job();
  let file = $state.raw<OpenedFile | null>(null);
  let page = $state(0);
  let mode = $state<Mode>('text');
  let history = $state.raw<History>(EMPTY);
  let fontSize = $state(12);
  let lineWidth = $state(2);
  let highlighter = $state('#ffd60a');
  let ink = $state('#d92d20');

  const changes = $derived(history.now);
  const colour = $derived(mode === 'highlight' ? highlighter : ink);
  const save = () => {
    if (!file) return;
    const source = file;
    return job.run(
      () => chooseTarget(`${baseName(source.name)} edited`),
      (path) => edit(source.id, changes, path),
    );
  };

  function add([added]: OpenedFile[]) {
    file = added ?? null;
    page = 0;
    history = EMPTY;
  }

  function setColour(next: string) {
    if (mode === 'highlight') highlighter = next;
    else ink = next;
  }

  const update = (next: Change[]) => (history = commit(history, next));

  function press(event: KeyboardEvent) {
    const typing = event.target instanceof Element && event.target.closest('input, textarea');
    if (!event.ctrlKey || typing || job.running || job.report) return;
    const key = event.key.toLowerCase();
    if (key === 'z' && !event.shiftKey) history = undo(history);
    else if (key === 'y' || key === 'z') history = redo(history);
    else return;
    event.preventDefault();
  }
</script>

<svelte:window onkeydown={press} />

<ToolPage
  tool={findTool('edit')}
  {job}
  wide={file !== null}
  note="{plural(changes.length, 'change')} saved. The original stays as it is."
  restart={() => (file = null)}
  mayLeave={async () => changes.length === 0 || askToDiscard()}
  action={file ? action : undefined}
>
  {#if file}
    <div class="layout">
      <div class="view">
        <EditPage
          file={file.id}
          {page}
          size={file.pages[page] ?? [595, 842]}
          {mode}
          colour={toRgb(colour)}
          thickness={mode === 'note' ? fontSize : lineWidth}
          {changes}
          commit={update}
        />
        <Pager bind:page count={file.pages.length} />
      </div>
      <div class="options stack">
        <FileInfo {file} />
        <EditTools bind:mode bind:colour={() => colour, setColour} bind:fontSize bind:lineWidth />
        <div class="history">
          <button class="secondary" disabled={history.past.length === 0} onclick={() => (history = undo(history))}>
            <Icon name="arrow-counter-clockwise" />Undo
          </button>
          <button class="secondary" disabled={history.future.length === 0} onclick={() => (history = redo(history))}>
            <Icon name="arrow-clockwise" />Redo
          </button>
        </div>
        {#if changes.length > 0}
          <ChangeList
            {changes}
            show={(target) => (page = target)}
            remove={(change) => update(changes.filter((other) => other !== change))}
          />
        {/if}
      </div>
    </div>
  {:else}
    <AddFiles {add} />
  {/if}
</ToolPage>

{#snippet action()}
  <div class="bar">
    <span class="hint">{changes.length > 0 ? plural(changes.length, 'change') : 'No changes yet'}</span>
    <button class="primary" disabled={changes.length === 0} onclick={save}>Save PDF</button>
  </div>
{/snippet}

<style>
  .layout {
    display: grid;
    grid-template-columns: 1fr 320px;
    gap: 32px;
    align-items: start;
  }

  .view {
    min-width: 0;
  }

  .options {
    min-width: 0;
    position: sticky;
    top: 80px;
    /* Between the header and the bar with the main button. */
    max-height: calc(100vh - 176px);
    overflow-y: auto;
    margin: -4px;
    padding: 4px;
  }

  .history {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
</style>
