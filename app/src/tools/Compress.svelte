<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import Segments from '../components/Segments.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { compressionOf, HINTS, MODES, type Mode } from '../lib/compression';
  import { chooseTarget, compress, type OpenedFile } from '../lib/engine';
  import { baseName, formatSize, UNITS, type Unit } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { findTool } from '../lib/tools';

  const job = new Job();
  let file = $state.raw<OpenedFile | null>(null);
  let mode = $state<Mode>('lossless');
  let amount = $state<number | null>(10);
  let unit = $state<Unit>('MB');
  let zip = $state(false);

  const compression = $derived(compressionOf({ mode, amount, unit }));

  const save = () => {
    if (!file || !compression) return;
    const options = { file: file.id, compression, zip };
    const name = `${baseName(file.name)} compressed`;
    return job.run(
      () => chooseTarget(name, zip ? 'zip' : 'pdf'),
      (path) => compress(options, path),
    );
  };
</script>

<ToolPage
  tool={findTool('compress')}
  {job}
  note={file ? `${file.name} was ${formatSize(file.size)}.` : ''}
  limit={mode === 'target' ? `${amount} ${unit}` : undefined}
  restart={() => (file = null)}
  action={file ? action : undefined}
>
  {#if file}
    <FileInfo {file} />
    <Segments label="Compression" options={MODES} bind:value={mode} />
    {#if mode === 'target'}
      <div class="size">
        <label class="field">
          Largest size
          <input type="number" min="0" step="any" bind:value={amount} aria-invalid={!compression} />
        </label>
        <select bind:value={unit} aria-label="Unit">
          {#each Object.keys(UNITS).reverse() as name (name)}<option>{name}</option>{/each}
        </select>
      </div>
    {/if}
    <p class="hint">{HINTS[mode]}</p>
    <label class="check">
      <input type="checkbox" bind:checked={zip} />Put the result in a zip file
    </label>
  {:else}
    <AddFiles add={([added]) => (file = added ?? null)} />
  {/if}
</ToolPage>

{#snippet action()}
  <button class="primary" disabled={!compression} onclick={save}>Compress PDF</button>
{/snippet}

<style>
  .size {
    display: flex;
    gap: 8px;
    align-items: end;
  }

  .size input {
    width: 140px;
  }
</style>
