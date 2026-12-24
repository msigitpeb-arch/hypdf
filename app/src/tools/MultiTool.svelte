<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import MultiToolbar from '../components/MultiToolbar.svelte';
  import PageGrid from '../components/PageGrid.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { arrange, askToDiscard, chooseFor, chooseTarget, produce, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { PageList, pageItem } from '../lib/pages.svelte';
  import { allPages } from '../lib/parts';
  import { findTool } from '../lib/tools';

  const A4: [number, number] = [595, 842];
  const job = new Job();
  const list = new PageList();
  let files = $state.raw<OpenedFile[]>([]);
  let refused = $state.raw<string[]>([]);
  let zip = $state(false);

  const name = $derived(baseName(files[0]?.name ?? 'pages'));
  const parts = $derived(
    list.parts.map((picks, index) => ({ name: `${name} part ${index + 1}`, picks })),
  );
  const paper = $derived.by((): [number, number] => {
    const near = list.insertAfter;
    if (!near) return A4;
    const size = near.blank ?? files.find((file) => file.id === near.file)?.pages[near.page] ?? A4;
    return near.rotate % 180 === 0 ? size : [size[1], size[0]];
  });

  function add(added: OpenedFile[]) {
    const usable = added.filter((file) => !file.problem);
    refused = added.filter((file) => file.problem).map((file) => file.name);
    const items = usable.flatMap((file) => allPages(file).map((page) => pageItem(file.id, page)));
    if (files.length === 0) list.reset(items);
    else if (items.length > 0) list.insert(items);
    files = [...files, ...usable];
  }

  function save() {
    if (parts.length === 1) {
      return job.run(() => chooseTarget(`${name} edited`), (path) => arrange(list.picks, path));
    }
    const target = zip ? 'zip' : 'folder';
    return job.run(() => chooseFor(target, name), (path) => produce({ parts, target }, path));
  }

  const saveSelected = () =>
    job.run(() => chooseTarget(`${name} selected`), (path) => arrange(list.selectedPicks, path));
</script>

<ToolPage
  tool={findTool('multi')}
  {job}
  wide={files.length > 0}
  note="From {plural(files.length, 'file')}."
  restart={() => {
    files = [];
    refused = [];
  }}
  mayLeave={async () => !list.canUndo || askToDiscard()}
  action={files.length > 0 ? action : undefined}
>
  {#if refused.length > 0}
    <p class="error" role="alert">Not added, because they are locked, damaged or not a PDF: {refused.join(', ')}</p>
  {/if}
  {#if files.length > 0}
    <div class="bar">
      <p class="hint">
        Drag pages to reorder them. Click to select, Shift+click for a range. New pages go after the
        selected ones.
      </p>
      <AddFiles multiple compact disabled={job.running} {add} />
    </div>
    <MultiToolbar {list} {paper} />
    <PageGrid {list} {files} editable />
  {:else}
    <AddFiles multiple {add} />
  {/if}
</ToolPage>

{#snippet action()}
  <div class="bar">
    <span class="hint" aria-live="polite">
      {plural(list.items.length, 'page')}, {list.selected.size} selected
    </span>
    <div class="buttons">
      {#if parts.length > 1}
        <label class="check"><input type="checkbox" bind:checked={zip} />In one zip file</label>
      {/if}
      <button class="secondary" disabled={list.selected.size === 0} onclick={saveSelected}>
        Save selected pages
      </button>
      <button class="primary" disabled={parts.length === 0} onclick={save}>
        {parts.length > 1 ? `Save ${parts.length} files` : 'Save new PDF'}
      </button>
    </div>
  </div>
{/snippet}

<style>
  .buttons {
    display: flex;
    gap: 16px;
    align-items: center;
  }

  .buttons .secondary {
    padding: 12px 16px;
  }
</style>
