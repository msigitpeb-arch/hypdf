<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import PageGrid from '../components/PageGrid.svelte';
  import PageToolbar from '../components/PageToolbar.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { arrange, chooseTarget, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { PageList, pageItem } from '../lib/pages.svelte';
  import { allPages } from '../lib/parts';
  import { findTool } from '../lib/tools';

  const job = new Job();
  const list = new PageList();
  let file = $state.raw<OpenedFile | null>(null);

  function add([added]: OpenedFile[]) {
    if (!added) return;
    file = added;
    list.reset(allPages(added).map((page) => pageItem(added.id, page)));
  }

  const save = () =>
    job.run(
      () => chooseTarget(`${baseName(file?.name ?? '')} organized`),
      (path) => arrange(list.picks, path),
    );
</script>

<ToolPage
  tool={findTool('organize')}
  {job}
  wide={file !== null}
  note={plural(list.items.length, 'page')}
  restart={() => (file = null)}
  action={file ? action : undefined}
>
  {#if file}
    <PageToolbar {list} />
    <PageGrid {list} files={[file]} editable />
  {:else}
    <AddFiles {add} />
  {/if}
</ToolPage>

{#snippet action()}
  <div class="bar">
    <span class="hint" aria-live="polite">
      {plural(list.items.length, 'page')}, {list.selected.size} selected
    </span>
    <button class="primary" disabled={list.items.length === 0} onclick={save}>Save new PDF</button>
  </div>
{/snippet}
