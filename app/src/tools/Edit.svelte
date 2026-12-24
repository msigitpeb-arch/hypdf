<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import ChangeList from '../components/ChangeList.svelte';
  import EditPage from '../components/EditPage.svelte';
  import EditTools from '../components/EditTools.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import Pager from '../components/Pager.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import UndoButtons from '../components/UndoButtons.svelte';
  import Workspace from '../components/Workspace.svelte';
  import { commit, EMPTY, toRgb, type History, type Mode } from '../lib/edits';
  import { askToDiscard, chooseTarget, edit, type Change, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { Picture } from '../lib/picture.svelte';
  import { findTool } from '../lib/tools';

  const job = new Job();
  const picture = new Picture();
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
</script>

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
    <Workspace {options}>
      <EditPage
        {picture}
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
    </Workspace>
  {:else}
    <AddFiles {add} />
  {/if}
</ToolPage>

{#snippet options()}
  {#if file}<FileInfo {file} />{/if}
  <EditTools bind:mode bind:colour={() => colour, setColour} bind:fontSize bind:lineWidth />
  <UndoButtons bind:history disabled={job.running || job.report !== null} />
  {#if changes.length > 0}
    <ChangeList
      {changes}
      show={(target) => (page = target)}
      remove={(change) => update(changes.filter((other) => other !== change))}
    />
  {/if}
{/snippet}

{#snippet action()}
  <div class="bar">
    <span class="hint">{changes.length > 0 ? plural(changes.length, 'change') : 'No changes yet'}</span>
    <button class="primary" disabled={changes.length === 0 || picture.error !== ''} onclick={save}>Save PDF</button>
  </div>
{/snippet}
