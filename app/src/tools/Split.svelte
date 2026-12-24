<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import RangeField from '../components/RangeField.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { arrange, chooseFolder, chooseTarget, produce, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { byBookmarks, byGroups, everyN, oddAndEven } from '../lib/parts';
  import { parseRanges } from '../lib/ranges';
  import { findTool } from '../lib/tools';

  type Mode = 'ranges' | 'single' | 'every' | 'halves' | 'bookmarks';
  const MODES: [Mode, string][] = [
    ['ranges', 'Page ranges'],
    ['single', 'Every page'],
    ['every', 'Every few pages'],
    ['halves', 'Odd and even pages'],
    ['bookmarks', 'Bookmarks'],
  ];
  const SHOWN = 6;

  const job = new Job();
  let file = $state.raw<OpenedFile | null>(null);
  let mode = $state<Mode>('ranges');
  let text = $state('');
  let combined = $state(false);
  let size = $state<number | null>(10);

  const validSize = $derived(size !== null && Number.isInteger(size) && size > 0);
  const parts = $derived.by(() => {
    if (!file) return [];
    if (mode === 'ranges') return byGroups(file, parseRanges(text, file.pages.length).groups ?? []);
    if (mode === 'single') return everyN(file, 1);
    if (mode === 'every') return validSize && size ? everyN(file, size) : [];
    return mode === 'halves' ? oddAndEven(file) : byBookmarks(file);
  });
  const isOff = (value: Mode) => value === 'bookmarks' && file?.bookmarks.length === 0;
  const joined = $derived(mode === 'ranges' && combined);

  function save() {
    if (!joined) return job.run(chooseFolder, (folder) => produce({ parts, target: 'folder' }, folder));
    return job.run(
      () => chooseTarget(`${baseName(file?.name ?? '')} pages`),
      (path) => arrange(parts.flatMap((part) => part.picks), path),
    );
  }
</script>

<ToolPage
  tool={findTool('split')}
  {job}
  note="From {file?.name}, which has {plural(file?.pages.length ?? 0, 'page')}."
  restart={() => {
    file = null;
    text = '';
  }}
  action={file ? action : undefined}
>
  {#if file}
    <FileInfo {file} />
    <fieldset>
      <legend>Split by</legend>
      {#each MODES as [value, label] (value)}
        <label class={['check', { off: isOff(value) }]}>
          <input type="radio" name="mode" {value} bind:group={mode} disabled={isOff(value)} />
          {label}{isOff(value) ? ' (this file has none)' : ''}
        </label>
      {/each}
    </fieldset>
    {#if mode === 'ranges'}
      <RangeField
        label="Ranges, one file for each"
        placeholder="1-5, 6-10"
        pageCount={file.pages.length}
        bind:value={text}
      />
      <label class="check"><input type="checkbox" bind:checked={combined} />Save as one file</label>
    {:else if mode === 'every'}
      <label class="field">
        Pages in each file
        <input type="number" min="1" step="1" bind:value={size} aria-invalid={!validSize} />
      </label>
    {/if}
    {#if parts.length > 0 && !joined}
      <ul aria-label="Files to be made">
        {#each parts.slice(0, SHOWN) as part, index (index)}
          <li><span>{part.name}.pdf</span><span>{plural(part.picks.length, 'page')}</span></li>
        {/each}
        {#if parts.length > SHOWN}<li>and {parts.length - SHOWN} more</li>{/if}
      </ul>
    {/if}
  {:else}
    <AddFiles add={([added]) => (file = added ?? null)} />
  {/if}
</ToolPage>

{#snippet action()}
  <button class="primary" disabled={parts.length === 0} onclick={save}>
    {#if parts.length === 0}Split PDF{:else if joined}Save as one file{:else}
      Split into {plural(parts.length, 'file')}
    {/if}
  </button>
{/snippet}

<style>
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

  .off {
    color: var(--muted);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 16px 0 0;
    border-top: 1px solid var(--line);
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
    font-size: 14px;
  }

  li {
    display: flex;
    justify-content: space-between;
    gap: 16px;
    font-variant-numeric: tabular-nums;
  }

  li span:first-child {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  li span:last-child {
    flex: none;
  }
</style>
