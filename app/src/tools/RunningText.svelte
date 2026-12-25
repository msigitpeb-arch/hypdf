<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import RangeField from '../components/RangeField.svelte';
  import RunningPreview from '../components/RunningPreview.svelte';
  import Segments from '../components/Segments.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { chooseTarget, edit, type Anchor, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { allPages } from '../lib/parts';
  import { Picture } from '../lib/picture.svelte';
  import { parseRanges } from '../lib/ranges';
  import { FORMATS, isValid, runningChanges, type Edge, type Slot } from '../lib/running';
  import { findTool } from '../lib/tools';

  let { mode }: { mode: 'numbers' | 'header' } = $props();

  const EDGES = [['top', 'Top'], ['bottom', 'Bottom']] as const;
  const ANCHORS = [['left', 'Left'], ['centre', 'Centre'], ['right', 'Right']] as const;
  const emptySlots = (): Slot[] =>
    EDGES.flatMap(([edge]) => ANCHORS.map(([anchor]) => ({ edge, anchor, text: '' })));

  const job = new Job();
  const picture = new Picture();
  let file = $state.raw<OpenedFile | null>(null);
  let edge = $state<Edge>('bottom');
  let anchor = $state<Anchor>('centre');
  let format = $state<(typeof FORMATS)[number][0]>('{page}');
  let custom = $state('Page {page} of {total}');
  let slots = $state(emptySlots());
  let range = $state('');
  let first = $state(1);
  let size = $state(10);
  let distance = $state(10);

  const pages = $derived.by(() => {
    if (!file) return [];
    if (range.trim() === '') return allPages(file);
    const chosen = new Set(parseRanges(range, file.pages.length).groups?.flat());
    return [...chosen].sort((a, b) => a - b);
  });
  const used = $derived(
    mode === 'header' ? slots : [{ edge, anchor, text: format === 'custom' ? custom : format }],
  );
  const valid = $derived(isValid({ first, size, distance }));
  const changes = $derived(
    file && valid
      ? runningChanges({ slots: used, pages, first, size, distance, file: baseName(file.name) })
      : [],
  );
  const ready = $derived(changes.length > 0 && picture.error === '');

  function add(added: OpenedFile | null) {
    file = added;
    range = '';
    slots = emptySlots();
  }

  function save() {
    if (!file) return;
    const { id, name } = file;
    const lines = changes;
    const ending = mode === 'numbers' ? 'numbered' : 'with header';
    return job.run(
      () => chooseTarget(`${baseName(name)} ${ending}`),
      (path) => edit(id, lines, path),
    );
  }
</script>

<ToolPage
  tool={findTool(mode)}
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
        {#if mode === 'numbers'}
          <div class="field">
            Position
            <Segments label="Edge" options={EDGES} bind:value={edge} />
            <Segments label="Side" options={ANCHORS} bind:value={anchor} />
          </div>
          <label class="field">
            Format
            <select bind:value={format}>
              {#each FORMATS as [value, label] (value)}<option {value}>{label}</option>{/each}
            </select>
          </label>
          {#if format === 'custom'}
            <label class="field">
              Text
              <input spellcheck="false" bind:value={custom} />
            </label>
          {/if}
        {:else}
          {#each EDGES as [side, label], row (side)}
            <fieldset>
              <legend>{label === 'Top' ? 'Header' : 'Footer'}</legend>
              {#each ANCHORS as [, name], column (name)}
                <input
                  placeholder={name}
                  aria-label="{label} {name.toLowerCase()}"
                  bind:value={slots[row * ANCHORS.length + column]!.text}
                />
              {/each}
            </fieldset>
          {/each}
        {/if}
        {#if mode === 'header' || format === 'custom'}
          <p class="hint">{'{page}'}, {'{total}'} and {'{file}'} become the page number, the last number and the file name.</p>
        {/if}
        <RangeField label="Pages" placeholder="All pages" pageCount={file.pages.length} bind:value={range} />
        <div class="numbers">
          <label class="field">First number<input type="number" min="0" step="1" bind:value={first} /></label>
          <label class="field">Text size<input type="number" min="4" max="72" step="1" bind:value={size} /></label>
          <label class="field">Edge (mm)<input type="number" min="0" max="100" step="1" bind:value={distance} /></label>
        </div>
        {#if !valid}
          <p class="error" role="alert">
            Use a whole first number, a text size from 4 to 72 and a distance from 0 to 100 mm.
          </p>
        {:else if picture.error}
          <p class="error" role="alert">{picture.error}</p>
        {/if}
      </div>
    </div>
  {:else}
    <AddFiles add={([added]) => add(added ?? null)} />
  {/if}
</ToolPage>

{#snippet action()}
  <div class="bar">
    <span class="hint">
      {changes.length > 0 ? `${plural(pages.length, 'page')} will get this text` : 'Type a text and choose pages'}
    </span>
    <button class="primary" disabled={!ready} onclick={save}>
      {mode === 'numbers' ? 'Add page numbers' : 'Add header and footer'}
    </button>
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

  .numbers {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
  }

  input,
  select {
    width: 100%;
  }

  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 8px;
  }

  legend {
    padding: 0;
    margin-bottom: 8px;
    font-size: 14px;
    color: var(--strong);
  }
</style>
