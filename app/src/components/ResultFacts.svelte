<script lang="ts">
  import type { Report } from '../lib/engine';
  import { plural } from '../lib/format';
  import { groupLosses } from '../lib/losses';
  import { formatRanges } from '../lib/ranges';
  import Icon from './Icon.svelte';

  let { report }: { report: Report } = $props();

  const readers = $derived(report.secondCheck ? ' with two PDF readers' : '');
</script>

<ul class="facts">
  {#if report.images > 0}
    <li class="good">
      <Icon name="check" />{plural(report.images, 'image')} compared with the {report.images === 1 ? 'page' : 'pages'}, 0 problems
    </li>
  {:else}
    <li class="good"><Icon name="check" />{plural(report.pages, 'page')} compared{readers}, 0 problems</li>
  {/if}
  {#if report.readPages > 0}
    <li class="good">
      <Icon name="check" />Text on {plural(report.readPages, 'page')} can now be found and copied
    </li>
  {/if}
  {#if report.hadText > 0}
    <li class="good"><Icon name="check" />{plural(report.hadText, 'page')} left out, with text already there</li>
  {/if}
  {#if report.unclear.length > 0}
    <li class="warn">
      <Icon name="warning" />Hard to read: {report.unclear.length === 1 ? 'page' : 'pages'}
      {formatRanges(report.unclear)}. Text there can be wrong or missing
    </li>
  {/if}
  {#if report.images > 0}
    <li class="good"><Icon name="check" />The PDF stays as it is</li>
  {:else if report.editedPages > 0}
    <li class="good">
      <Icon name="check" />{plural(report.editedPages, 'page')} edited. Nothing outside your edits changed
    </li>
  {:else if report.changedPages === 0}
    <li class="good"><Icon name="check" />The content of every page looks exactly like the original</li>
  {:else}
    <li class="good"><Icon name="check" />Text, fonts, charts and logos are unchanged</li>
    <li class="warn">
      <Icon name="warning" />{plural(report.changedPages, 'page')} with re-encoded scans or photos
    </li>
  {/if}
  {#if report.covered.length > 0}
    <li class="warn">
      <Icon name="warning" />The new text is on top of something on {report.covered.length === 1 ? 'page' : 'pages'}
      {formatRanges(report.covered)}. Look there, or try another position
    </li>
  {/if}
  {#if report.blurry}
    <li class="warn">
      <Icon name="warning" />Scans and photos are blurrier than in the original. Check small text in them
    </li>
  {/if}
  {#each groupLosses(report.losses) as { kind, text, files } (kind)}
    <li class="warn">
      <Icon name="warning" />
      {#if files.length === 1}
        {text}
      {:else}
        <details open={kind === 'signature'}>
          <summary>{text} <span class="toggle">File names</span></summary>
          <ul class="names">
            {#each files as file (file)}<li>{file}</li>{/each}
          </ul>
        </details>
      {/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    list-style: none;
    margin: 20px 0 0;
    padding: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    font-size: 14px;
  }

  .facts li {
    display: flex;
    gap: 10px;
  }

  .good :global(.icon) {
    color: var(--success);
  }

  .warn :global(.icon) {
    color: var(--warning);
  }

  details {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  summary {
    list-style: none;
    border-radius: 4px;
    cursor: pointer;
  }

  .toggle {
    color: var(--focus);
    text-decoration: underline;
    white-space: nowrap;
  }

  .names {
    margin-top: 8px;
    gap: 4px;
    color: var(--muted);
    user-select: text;
  }
</style>
