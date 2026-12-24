<script lang="ts">
  import { showReleaseNotes } from '../lib/engine';
  import { readNotes } from '../lib/notes';
  import { updates } from '../lib/updates.svelte';

  const notes = $derived(readNotes(updates.ready?.notes ?? ''));
</script>

<div aria-live="polite">
  {#if updates.open && updates.ready}
    <section aria-labelledby="update-title">
      <h2 id="update-title">Hyper PDF {updates.ready.version} is ready</h2>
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
      <p class="hint">The app closes and opens again.</p>
      <div class="actions">
        <button class="secondary" disabled={updates.installing} onclick={() => updates.postpone()}>Later</button>
        <button class="primary" disabled={updates.installing} onclick={() => updates.install()}>
          {updates.installing ? 'Updating' : 'Update now'}
        </button>
      </div>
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
