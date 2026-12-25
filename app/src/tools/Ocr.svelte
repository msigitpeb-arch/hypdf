<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import RangeField from '../components/RangeField.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { chooseTarget, recognise, type OpenedFile } from '../lib/engine';
  import { baseName } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { chosenPages } from '../lib/parts';
  import { findTool } from '../lib/tools';

  const job = new Job();
  let file = $state.raw<OpenedFile | null>(null);
  let range = $state('');

  const pages = $derived(file ? chosenPages(file, range) : []);

  function add(added: OpenedFile | null) {
    file = added;
    range = '';
  }

  function save() {
    if (!file) return;
    const { id, name } = file;
    const chosen = pages;
    return job.run(
      () => chooseTarget(`${baseName(name)} searchable`),
      (path) => recognise(id, chosen, path),
    );
  }
</script>

<ToolPage
  tool={findTool('ocr')}
  {job}
  note="From {file?.name}."
  restart={() => add(null)}
  action={file ? action : undefined}
>
  {#if file}
    <div class="stack">
      <FileInfo {file} />
      <RangeField label="Pages" placeholder="All pages" pageCount={file.pages.length} bind:value={range} />
      <p class="hint">
        Reads Indonesian and English on this computer. Pages that already have text are left out.
        Reading can go wrong, so check copied numbers against the picture.
      </p>
    </div>
  {:else}
    <AddFiles add={([added]) => add(added ?? null)} />
  {/if}
</ToolPage>

{#snippet action()}
  <button class="primary" disabled={pages.length === 0} onclick={save}>Read text</button>
{/snippet}
