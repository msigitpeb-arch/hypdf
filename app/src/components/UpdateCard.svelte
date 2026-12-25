<script lang="ts">
  import { showReleaseNotes } from '../lib/engine';
  import { readNotes } from '../lib/notes';
  import { updates } from '../lib/updates.svelte';
  import Track from './Track.svelte';

  const MEGABYTE = 1e6;
  const STATES = {
    found: 'is available',
    downloading: 'is on its way',
    ready: 'is ready',
    installing: 'is being installed',
  };

  const notes = $derived(readNotes(updates.version?.notes ?? ''));
  const working = $derived(updates.stage === 'downloading' || updates.stage === 'installing');
  const share = $derived.by(() => {
    const [done, total] = updates.arrived;
    return updates.stage === 'downloading' && total ? (done / total) * 100 : null;
  });
  const status = $derived.by(() => {
    if (updates.stage === 'installing') return 'Installing';
    return share === 100 ? 'Checking the download' : 'Downloading';
  });
  const megabytes = (bytes: number) => (bytes / MEGABYTE).toFixed(1);
</script>

<div aria-live="polite">
  {#if updates.open && updates.version}
    <section aria-labelledby="update-title">
      <h2 id="update-title">Hyper PDF {updates.version.version} {STATES[updates.stage]}</h2>
      {#if notes.title}<p class="summary">{notes.title}</p>{/if}
      {#if notes.points.length > 0}
        <ul>
          {#each notes.points as { lead, text }, index (index)}
            <li>{#if lead}<b>{lead}</b>{/if} {text}</li>
          {/each}
        </ul>
      {/if}
      <button class="link" onclick={() => showReleaseNotes()}>Release notes</button>
      {#if updates.error}<p class="error" role="alert">{updates.error}</p>{/if}
      {#if working}
        <div class="status">
          <b>{status}</b>
          {#if share !== null}
            <span>{megabytes(updates.arrived[0])} of {megabytes(updates.arrived[1] ?? 0)} MB</span>
          {/if}
        </div>
        <Track label={status} {share} />
      {/if}
      {#if updates.stage === 'ready' || updates.stage === 'installing'}
        <p class="hint">The app closes and opens again as the new version.</p>
      {/if}
      {#if updates.stage === 'downloading'}
        <button class="secondary" onclick={() => updates.postpone()}>Hide</button>
      {:else if updates.stage !== 'installing'}
        <div class="actions">
          <button class="secondary" onclick={() => updates.postpone()}>Later</button>
          {#if updates.stage === 'found'}
            <button class="primary" onclick={() => updates.download()}>Update now</button>
          {:else}
            <button class="primary" onclick={() => updates.restart()}>Restart app</button>
          {/if}
        </div>
      {/if}
    </section>
  {/if}
</div>

<style>
  section {
    position: fixed;
    right: 24px;
    bottom: 24px;
    z-index: 3;
    width: 380px;
    max-height: calc(100vh - 112px);
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 20px;
    background: var(--surface);
    border: 1px solid var(--control);
    border-radius: 12px;
    box-shadow: 0 8px 24px #0006;
    font-size: 14px;
  }

  h2 {
    font-size: 16px;
    font-weight: 600;
  }

  .summary {
    color: var(--strong);
  }

  ul {
    margin: 0;
    padding-left: 18px;
    display: grid;
    gap: 8px;
    overflow-y: auto;
  }

  b {
    color: var(--strong);
    font-weight: 500;
  }

  .link {
    align-self: start;
    padding: 0;
    border-radius: 4px;
    color: var(--link);
    text-decoration: underline;
  }

  .status {
    display: flex;
    justify-content: space-between;
    font-variant-numeric: tabular-nums;
  }

  .hint {
    font-size: 12px;
  }

  .actions {
    display: grid;
    grid-template-columns: 1fr 2fr;
    gap: 8px;
  }

  .actions .primary {
    padding: 8px 16px;
  }
</style>
