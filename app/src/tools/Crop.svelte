<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import CropFrame from '../components/CropFrame.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import Icon from '../components/Icon.svelte';
  import RangeField from '../components/RangeField.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { fits, isCropped, isValid, SIDES, toPoints } from '../lib/crop';
  import { arrange, chooseTarget, type Margins, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { allPages, plainPick } from '../lib/parts';
  import { parseRanges } from '../lib/ranges';
  import { findTool } from '../lib/tools';

  type Scope = 'all' | 'this' | 'chosen';
  const SCOPES: [Scope, string][] = [
    ['all', 'All pages'],
    ['this', 'This page'],
    ['chosen', 'Chosen pages'],
  ];
  const NONE: Margins = { top: 0, right: 0, bottom: 0, left: 0 };

  const job = new Job();
  let file = $state.raw<OpenedFile | null>(null);
  let page = $state(0);
  let margins = $state<Margins>({ ...NONE });
  let scope = $state<Scope>('all');
  let text = $state('');

  const count = $derived(file?.pages.length ?? 0);
  const targets = $derived.by(() => {
    if (!file) return [];
    if (scope === 'all') return allPages(file);
    return scope === 'this' ? [page] : (parseRanges(text, count).groups?.flat() ?? []);
  });
  const valid = $derived(isValid(margins));
  const tooSmall = $derived(
    valid ? targets.find((target) => file && !fits(margins, file.pages[target]!)) : undefined,
  );
  const ready = $derived(
    valid && isCropped(margins) && targets.length > 0 && tooSmall === undefined,
  );

  function add([added]: OpenedFile[]) {
    file = added ?? null;
    page = 0;
    margins = { ...NONE };
    text = '';
  }

  function save() {
    if (!file) return;
    const source = file;
    const chosen = new Set(targets);
    const crop = toPoints($state.snapshot(margins));
    const picks = allPages(source).map((number) => ({
      ...plainPick(source.id, number),
      crop: chosen.has(number) ? crop : null,
    }));
    return job.run(
      () => chooseTarget(`${baseName(source.name)} cropped`),
      (path) => arrange(picks, path),
    );
  }
</script>

<ToolPage
  tool={findTool('crop')}
  {job}
  wide={file !== null}
  note="{plural(targets.length, 'page')} cropped."
  restart={() => (file = null)}
  action={file ? action : undefined}
>
  {#if file}
    <div class="layout">
      <div class="view">
        <CropFrame file={file.id} {page} size={file.pages[page] ?? [595, 842]} bind:margins />
        <div class="pager">
          <button class="icon-button" aria-label="Previous page" disabled={page === 0} onclick={() => page--}>
            <Icon name="caret-left" />
          </button>
          <span>Page {page + 1} of {count}</span>
          <button class="icon-button" aria-label="Next page" disabled={page + 1 >= count} onclick={() => page++}>
            <Icon name="caret-right" />
          </button>
        </div>
      </div>
      <div class="options stack">
        <FileInfo {file} />
        <div class="margins">
          {#each SIDES as side (side)}
            <label class="field">
              <span class="side">{side} (mm)</span>
              <input type="number" min="0" step="1" bind:value={margins[side]} />
            </label>
          {/each}
        </div>
        <button class="secondary" disabled={valid && !isCropped(margins)} onclick={() => (margins = { ...NONE })}>
          Reset margins
        </button>
        <fieldset>
          <legend>Crop</legend>
          {#each SCOPES as [value, label] (value)}
            <label class="check"><input type="radio" name="scope" {value} bind:group={scope} />{label}</label>
          {/each}
        </fieldset>
        {#if scope === 'chosen'}
          <RangeField label="Pages to crop" placeholder="1-5, 8" pageCount={count} bind:value={text} />
        {/if}
        {#if !valid}
          <p class="error">Margins must be zero or more.</p>
        {:else if tooSmall !== undefined}
          <p class="error">These margins leave too little of page {tooSmall + 1}.</p>
        {/if}
      </div>
    </div>
  {:else}
    <AddFiles {add} />
  {/if}
</ToolPage>

{#snippet action()}
  <div class="bar">
    <span class="hint">{ready ? `${plural(targets.length, 'page')} will be cropped` : 'Drag the frame or type margins'}</span>
    <button class="primary" disabled={!ready} onclick={save}>Crop PDF</button>
  </div>
{/snippet}

<style>
  .layout {
    display: grid;
    grid-template-columns: 1fr 320px;
    gap: 32px;
    align-items: start;
  }

  .view {
    min-width: 0;
  }

  .options {
    min-width: 0;
  }

  .pager {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 12px;
    margin-top: 16px;
    font-size: 14px;
    font-variant-numeric: tabular-nums;
  }

  .margins {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }

  .margins input {
    width: 100%;
  }

  .side::first-letter {
    text-transform: uppercase;
  }

  .side {
    display: block;
  }

  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 10px;
  }

  legend {
    padding: 0;
    margin-bottom: 10px;
    font-size: 14px;
    color: var(--strong);
  }
</style>
