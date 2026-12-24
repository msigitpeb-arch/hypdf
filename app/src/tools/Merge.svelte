<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import MergeFiles, { type Entry } from '../components/MergeFiles.svelte';
  import PageGrid from '../components/PageGrid.svelte';
  import PageToolbar from '../components/PageToolbar.svelte';
  import Segments from '../components/Segments.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { arrange, chooseTarget, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { PageList, pageItem } from '../lib/pages.svelte';
  import { allPages, plainPick } from '../lib/parts';
  import { parseRanges } from '../lib/ranges';
  import { findTool } from '../lib/tools';

  const MODES = [['file', 'By file'], ['page', 'By page']] as const;
  const job = new Job();
  const list = new PageList();

  let entries = $state<Entry[]>([]);
  let mode = $state<'file' | 'page'>('file');
  /** The files and ranges the page view was built from. */
  let shown = '';

  const pagesOf = ({ file, range }: Entry) => {
    if (range.trim() === '') return allPages(file);
    return parseRanges(range, file.pages.length).groups?.flat() ?? null;
  };
  const chosen = $derived(entries.map((entry) => ({ file: entry.file, pages: pagesOf(entry) })));
  const blocked = $derived(chosen.some(({ file, pages }) => file.problem || !pages?.length));
  const filePicks = $derived(
    chosen.flatMap(({ file, pages }) => (pages ?? []).map((page) => plainPick(file.id, page))),
  );
  const picks = $derived(mode === 'file' ? filePicks : list.picks);

  const items = (files: { file: OpenedFile; pages: number[] | null }[]) =>
    files.flatMap(({ file, pages }) => (pages ?? []).map((page) => pageItem(file.id, page)));

  $effect(() => {
    if (mode !== 'page') return;
    const wanted = JSON.stringify(filePicks);
    if (wanted === shown) return;
    shown = wanted;
    list.reset(items(chosen));
  });

  function add(files: OpenedFile[]) {
    const added = files.map((file) => ({ file, range: '' }));
    if (mode === 'page') {
      const usable = added.filter(({ file }) => !file.problem);
      const pages = items(usable.map(({ file }) => ({ file, pages: allPages(file) })));
      list.append(pages);
      entries.push(...usable);
      shown = JSON.stringify(filePicks);
      return;
    }
    entries.push(...added);
  }

  const merge = () =>
    job.run(
      () => chooseTarget(`${baseName(entries[0]?.file.name ?? 'files')} merged`),
      (path) => arrange(picks, path),
    );
</script>

<ToolPage
  tool={findTool('merge')}
  {job}
  wide={mode === 'page' && entries.length > 0}
  note="{plural(entries.length, 'file')}, {plural(picks.length, 'page')}."
  restart={() => {
    entries = [];
    mode = 'file';
    shown = '';
  }}
  action={entries.length > 0 ? action : undefined}
>
  {#if entries.length === 0}
    <AddFiles multiple {add} />
  {:else}
    <div class="bar">
      <Segments label="Merge" options={MODES} bind:value={mode} />
      <AddFiles multiple compact disabled={job.running} {add} />
    </div>
    {#if mode === 'file'}
      <MergeFiles bind:entries />
    {:else}
      <PageToolbar {list} />
      <PageGrid {list} files={entries.map(({ file }) => file)} editable />
    {/if}
  {/if}
</ToolPage>

{#snippet action()}
  {#if mode === 'page'}
    <div class="bar">
      <span class="hint" aria-live="polite">
        {plural(picks.length, 'page')}, {list.selected.size} selected
      </span>
      <button class="primary" disabled={picks.length === 0} onclick={merge}>
        Merge {plural(picks.length, 'page')}
      </button>
    </div>
  {:else}
    {#if blocked}
      <p class="hint">Remove the files that cannot be used, or correct their pages.</p>
    {/if}
    <button class="primary" disabled={blocked} onclick={merge}>
      Merge {plural(entries.length, 'file')}
    </button>
  {/if}
{/snippet}
