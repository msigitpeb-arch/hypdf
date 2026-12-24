<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import Segments from '../components/Segments.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { chooseTarget, compress, type OpenedFile } from '../lib/engine';
  import { baseName, formatSize, UNITS, type Unit } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { findTool } from '../lib/tools';

  const MODES = [['lossless', 'No changes'], ['target', 'Target size']] as const;

  const job = new Job();
  let file = $state.raw<OpenedFile | null>(null);
  let mode = $state<'lossless' | 'target'>('lossless');
  let amount = $state<number | null>(10);
  let unit = $state<Unit>('MB');
  let zip = $state(false);

  const valid = $derived(mode === 'lossless' || (amount !== null && amount > 0));
  const limit = $derived(
    mode === 'target' && amount !== null ? Math.floor(amount * UNITS[unit]) : null,
  );

  const save = () => {
    if (!file) return;
    const source = file;
    return job.run(
      () => chooseTarget(`${baseName(source.name)} compressed`, zip ? 'zip' : 'pdf'),
      (path) => compress({ file: source.id, limit, zip }, path),
    );
  };
</script>

<ToolPage
  tool={findTool('compress')}
  {job}
  note={file ? `${file.name} was ${formatSize(file.size)}.` : ''}
  limit={limit === null ? undefined : `${amount} ${unit}`}
  restart={() => (file = null)}
  action={file ? action : undefined}
>
  {#if file}
    <FileInfo {file} />
    <Segments label="Compression" options={MODES} bind:value={mode} />
    {#if mode === 'lossless'}
      <p class="hint">
        Packs the file tighter. Every page stays exactly the same, so the saving is often small.
      </p>
    {:else}
      <div class="size">
        <label class="field">
          Largest size
          <input type="number" min="0" step="any" bind:value={amount} aria-invalid={!valid} />
        </label>
        <select bind:value={unit} aria-label="Unit">
          {#each Object.keys(UNITS).reverse() as name (name)}<option>{name}</option>{/each}
        </select>
      </div>
      <p class="hint">
        Re-encodes scans and photos, and only as much as needed. Text, fonts, charts and logos stay
        the same. You see the worst areas next to the original afterwards.
      </p>
    {/if}
    <label class="check">
      <input type="checkbox" bind:checked={zip} />Put the result in a zip file
    </label>
  {:else}
    <AddFiles add={([added]) => (file = added ?? null)} />
  {/if}
</ToolPage>

{#snippet action()}
  <button class="primary" disabled={!valid} onclick={save}>Compress PDF</button>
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
