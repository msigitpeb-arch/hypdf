<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import RangeField from '../components/RangeField.svelte';
  import Segments from '../components/Segments.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { chooseFolder, chooseTarget, exportImages, type ImageFormat, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { allPages, pageNames } from '../lib/parts';
  import { parseRanges } from '../lib/ranges';
  import { findTool } from '../lib/tools';

  const FORMATS = [['jpg', 'JPG'], ['png', 'PNG']] as const;
  const SHARPNESS = [['96', 'Screen'], ['150', 'Medium'], ['300', 'Print']] as const;
  const HINTS = {
    jpg: 'Smaller files, for scans, photos and most documents.',
    png: 'Exact pixels, for text and drawings. Files are larger.',
  };

  const job = new Job();
  let file = $state.raw<OpenedFile | null>(null);
  let text = $state('');
  let format = $state<ImageFormat>('jpg');
  let dpi = $state<(typeof SHARPNESS)[number][0]>('150');

  const pages = $derived.by(() => {
    if (!file) return [];
    if (text.trim() === '') return allPages(file);
    return [...new Set(parseRanges(text, file.pages.length).groups?.flat())];
  });

  function save() {
    if (!file) return;
    const source = file;
    const names = pageNames(source, pages);
    const images = { file: source.id, pages, format, dpi: Number(dpi) };
    if (pages.length > 1) return job.run(chooseFolder, (folder) => exportImages({ ...images, names }, folder));
    return job.run(
      () => chooseTarget(names[0] ?? baseName(source.name), format),
      (path) => exportImages({ ...images, names: [] }, path),
    );
  }
</script>

<ToolPage
  tool={findTool('export')}
  {job}
  note="From {file?.name}, at {dpi} DPI."
  restart={() => {
    file = null;
    text = '';
  }}
  action={file ? action : undefined}
>
  {#if file}
    <FileInfo {file} />
    <RangeField label="Pages" placeholder="All pages" pageCount={file.pages.length} bind:value={text} />
    <div class="field">
      Format
      <Segments label="Format" options={FORMATS} bind:value={format} />
      <span class="hint">{HINTS[format]}</span>
    </div>
    <div class="field">
      Sharpness
      <Segments label="Sharpness" options={SHARPNESS} bind:value={dpi} />
      <span class="hint">{dpi} DPI. Sharper images are larger.</span>
    </div>
  {:else}
    <AddFiles add={([added]) => (file = added ?? null)} />
  {/if}
</ToolPage>

{#snippet action()}
  <button class="primary" disabled={pages.length === 0} onclick={save}>
    Save {pages.length === 0 ? 'images' : plural(pages.length, 'image')}
  </button>
{/snippet}
