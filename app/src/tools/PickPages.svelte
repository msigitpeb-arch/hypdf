<script lang="ts">
  import { untrack } from 'svelte';
  import AddFiles from '../components/AddFiles.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import PageGrid from '../components/PageGrid.svelte';
  import RangeField from '../components/RangeField.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { arrange, chooseFolder, chooseTarget, produce, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { PageList, pageItem } from '../lib/pages.svelte';
  import { allPages, byGroups, plainPick } from '../lib/parts';
  import { formatRanges, parseRanges } from '../lib/ranges';
  import { findTool } from '../lib/tools';

  let { mode }: { mode: 'extract' | 'delete' } = $props();

  const job = new Job();
  const list = new PageList();
  let file = $state.raw<OpenedFile | null>(null);
  let text = $state('');
  let separate = $state(false);

  const selected = $derived(
    list.items.filter((item) => list.selected.has(item.key)).map((item) => item.page),
  );
  const invalid = $derived(file !== null && parseRanges(text, file.pages.length).error !== null);
  const left = $derived(list.items.length - selected.length);
  const kept = $derived(
    mode === 'extract' ? selected : list.items.filter((item) => !list.selected.has(item.key)).map((item) => item.page),
  );

  function add([added]: OpenedFile[]) {
    if (!added) return;
    file = added;
    text = '';
    list.reset(allPages(added).map((page) => pageItem(added.id, page)));
  }

  function selectTyped(typed: string) {
    const pages = new Set(parseRanges(typed, list.items.length).groups?.flat());
    const chosen = list.items.filter((item) => pages.has(item.page));
    list.selected = new Set(chosen.map((item) => item.key));
  }

  /** Follows clicks on pages, but leaves typed text alone while it means the same. */
  $effect(() => {
    const clicked = formatRanges(selected);
    const typed = parseRanges(untrack(() => text), list.items.length).groups?.flat();
    const meaning = typed && formatRanges([...new Set(typed)].sort((a, b) => a - b));
    if (meaning !== clicked) text = clicked;
  });

  function save() {
    if (!file) return;
    const source = file;
    if (mode === 'extract' && separate) {
      const parts = byGroups(source, selected.map((page) => [page]));
      return job.run(chooseFolder, (folder) => produce({ parts: parts, target: 'folder' }, folder));
    }
    const picks = kept.map((page) => plainPick(source.id, page));
    const ending = mode === 'extract' ? 'extracted' : 'shortened';
    return job.run(
      () => chooseTarget(`${baseName(source.name)} ${ending}`),
      (path) => arrange(picks, path),
    );
  }
</script>

<ToolPage
  tool={findTool(mode)}
  {job}
  wide={file !== null}
  note="From {file?.name}, which has {plural(file?.pages.length ?? 0, 'page')}."
  restart={() => (file = null)}
  action={file ? action : undefined}
>
  {#if file}
    <div class="options stack">
      <FileInfo {file} />
      <RangeField
        label={mode === 'extract' ? 'Pages to extract' : 'Pages to delete'}
        placeholder="Click pages below or type them"
        pageCount={file.pages.length}
        bind:value={text}
        change={selectTyped}
      />
      {#if mode === 'extract'}
        <label class="check">
          <input type="checkbox" bind:checked={separate} />Save each page as its own file
        </label>
      {/if}
    </div>
    <PageGrid {list} files={[file]} removing={mode === 'delete'} />
  {:else}
    <AddFiles {add} />
  {/if}
</ToolPage>

{#snippet action()}
  <div class="bar">
    <span class="hint" aria-live="polite">
      {plural(selected.length, 'page')} selected{mode === 'delete' ? `, ${plural(left, 'page')} will remain` : ''}
    </span>
    <button
      class="primary"
      disabled={invalid || selected.length === 0 || kept.length === 0}
      onclick={save}
    >
      {mode === 'extract' ? 'Extract' : 'Delete'}
      {selected.length === 0 ? 'pages' : plural(selected.length, 'page')}
    </button>
  </div>
{/snippet}

<style>
  .options {
    max-width: 672px;
  }
</style>
