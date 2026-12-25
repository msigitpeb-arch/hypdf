<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import Colours from '../components/Colours.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import RangeField from '../components/RangeField.svelte';
  import RunningPreview from '../components/RunningPreview.svelte';
  import Segments from '../components/Segments.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { toRgb } from '../lib/edits';
  import { chooseTarget, edit, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { chosenPages } from '../lib/parts';
  import { Picture } from '../lib/picture.svelte';
  import { findTool } from '../lib/tools';
  import { INKS, SIZES, STRENGTHS, TEXTS, watermarkChanges } from '../lib/watermark';

  const DIRECTIONS = [['diagonal', 'Diagonal'], ['straight', 'Straight']] as const;
  const SIZE_NAMES = [['small', 'Small'], ['medium', 'Medium'], ['large', 'Large']] as const;
  const STRENGTH_NAMES = [['light', 'Light'], ['medium', 'Medium'], ['strong', 'Strong']] as const;

  const job = new Job();
  const picture = new Picture();
  let file = $state.raw<OpenedFile | null>(null);
  let preset = $state<(typeof TEXTS)[number][0]>('DRAFT');
  let custom = $state('');
  let direction = $state<(typeof DIRECTIONS)[number][0]>('diagonal');
  let size = $state<keyof typeof SIZES>('large');
  let strength = $state<keyof typeof STRENGTHS>('medium');
  let colour = $state('#808080');
  let range = $state('');

  const changes = $derived(
    watermarkChanges({
      text: preset === 'custom' ? custom : preset,
      diagonal: direction === 'diagonal',
      size,
      strength,
      colour: toRgb(colour),
      pages: file ? chosenPages(file, range) : [],
    }),
  );
  const ready = $derived(changes.length > 0 && picture.error === '');

  function add(added: OpenedFile | null) {
    file = added;
    range = '';
  }

  function save() {
    if (!file) return;
    const { id, name } = file;
    const marks = changes;
    return job.run(
      () => chooseTarget(`${baseName(name)} watermark`),
      (path) => edit(id, marks, path),
    );
  }
</script>

<ToolPage
  tool={findTool('watermark')}
  {job}
  wide={file !== null}
  note="From {file?.name}."
  restart={() => add(null)}
  action={file ? action : undefined}
>
  {#if file}
    <div class="layout">
      <RunningPreview {picture} {file} {changes} />
      <div class="options stack">
        <FileInfo {file} />
        <label class="field">
          Text
          <select bind:value={preset}>
            {#each TEXTS as [value, label] (value)}<option {value}>{label}</option>{/each}
          </select>
        </label>
        {#if preset === 'custom'}
          <label class="field">
            Your text
            <input spellcheck="false" bind:value={custom} />
          </label>
        {/if}
        <div class="field">
          Direction
          <Segments label="Direction" options={DIRECTIONS} bind:value={direction} />
        </div>
        <div class="field">
          Size
          <Segments label="Size" options={SIZE_NAMES} bind:value={size} />
        </div>
        <div class="field">
          Strength
          <Segments label="Strength" options={STRENGTH_NAMES} bind:value={strength} />
        </div>
        <div class="field">
          Colour
          <Colours options={INKS} bind:value={colour} />
        </div>
        <RangeField label="Pages" placeholder="All pages" pageCount={file.pages.length} bind:value={range} />
        {#if picture.error}<p class="error" role="alert">{picture.error}</p>{/if}
      </div>
    </div>
  {:else}
    <AddFiles add={([added]) => add(added ?? null)} />
  {/if}
</ToolPage>

{#snippet action()}
  <div class="bar">
    <span class="hint">
      {changes.length > 0 ? `${plural(changes.length, 'page')} will get this watermark` : 'Type a text and choose pages'}
    </span>
    <button class="primary" disabled={!ready} onclick={save}>Add watermark</button>
  </div>
{/snippet}

<style>
  .layout {
    display: grid;
    grid-template-columns: 1fr 320px;
    gap: 32px;
    align-items: start;
  }

  .options {
    min-width: 0;
  }

  input,
  select {
    width: 100%;
  }
</style>
