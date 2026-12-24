<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import PageGrid from '../components/PageGrid.svelte';
  import PageToolbar from '../components/PageToolbar.svelte';
  import Segments from '../components/Segments.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { chooseTarget, imagesToPdf, type OpenedFile, type Paper } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { PageList, pageItem } from '../lib/pages.svelte';
  import { findTool } from '../lib/tools';

  const PAPERS: [Paper, string][] = [['a4', 'A4'], ['letter', 'Letter'], ['image', 'Same as image']];
  const MARGINS = [['none', 'None'], ['small', 'Small'], ['large', 'Large']] as const;
  /** In points. */
  const WIDTHS = { none: 0, small: 18, large: 36 };

  const job = new Job();
  const list = new PageList();
  let files = $state.raw<OpenedFile[]>([]);
  let paper = $state<Paper>('a4');
  let margin = $state<keyof typeof WIDTHS>('none');
  let refused = $state.raw<string[]>([]);

  function add(added: OpenedFile[]) {
    const usable = added.filter((file) => !file.problem);
    refused = added.filter((file) => file.problem).map((file) => file.name);
    const items = usable.map((file) => pageItem(file.id, 0));
    if (files.length === 0) list.reset(items);
    else list.append(items);
    files = [...files, ...usable];
  }

  const save = () =>
    job.run(
      () => chooseTarget(baseName(files[0]?.name ?? 'images')),
      (path) => imagesToPdf(list.items, paper, WIDTHS[margin], path),
    );
</script>

<ToolPage
  tool={findTool('images')}
  {job}
  wide={files.length > 0}
  note="{plural(list.items.length, 'image')}, stored without losing quality."
  restart={() => (files = [])}
  action={files.length > 0 ? action : undefined}
>
  {#if refused.length > 0}
    <p class="error" role="alert">Not added, because they are damaged or not a JPG or PNG: {refused.join(', ')}</p>
  {/if}
  {#if files.length > 0}
    <div class="bar">
      <div class="choices">
        <span>Page size</span><Segments label="Page size" options={PAPERS} bind:value={paper} />
        <span>Margin</span><Segments label="Margin" options={MARGINS} bind:value={margin} />
      </div>
      <AddFiles images multiple compact disabled={job.running} {add} />
    </div>
    <PageToolbar {list} />
    <PageGrid {list} {files} editable named />
  {:else}
    <AddFiles images multiple {add} />
  {/if}
</ToolPage>

{#snippet action()}
  <div class="bar">
    <span class="hint" aria-live="polite">
      {plural(list.items.length, 'image')}, {list.selected.size} selected
    </span>
    <button class="primary" disabled={list.items.length === 0} onclick={save}>Save as PDF</button>
  </div>
{/snippet}

<style>
  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: center;
    font-size: 14px;
  }
</style>
