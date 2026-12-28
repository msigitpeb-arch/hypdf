<script lang="ts">
  import { adviceFor } from '../lib/advice';
  import { showResult, type Report } from '../lib/engine';
  import { formatSize, plural } from '../lib/format';
  import { formatRanges } from '../lib/ranges';
  import { groupLosses } from '../lib/losses';
  import Icon from './Icon.svelte';
  import WorstAreas from './WorstAreas.svelte';

  interface Props {
    report: Report;
    note?: string;
    limit?: string;
    startOver: () => void;
  }
  let { report, note, limit, startOver }: Props = $props();

  const LISTED = 8;

  const first = $derived(report.files[0]);
  const missed = $derived(report.limitMet === false);
  const title = $derived.by(() => {
    const several = report.packed > 1 ? report.packed : report.files.length;
    if (several !== 1 || !first) {
      const saved = `${plural(several, 'file')} saved${report.packed > 1 ? ' in one zip' : ''}`;
      if (limit === undefined) return saved;
      return missed ? `${saved}, not all under ${limit}` : `${saved}, each under ${limit}`;
    }
    const size = formatSize(first.size);
    if (limit === undefined) return `${first.name} saved`;
    return missed ? `${size}, over your ${limit} limit` : `${size}, under your ${limit} limit`;
  });
  const readers = $derived(report.secondCheck ? ' with two PDF readers' : '');

  let error = $state('');
  const show = (inFolder: boolean) =>
    showResult(inFolder).catch((reason: unknown) => (error = String(reason)));
</script>

<div class={['headline', { missed }]} role="status">
  <Icon name={missed ? 'warning' : 'check'} size={24} />
  <div>
    <h1>{title}</h1>
    <p class="hint">
      {#if (limit === undefined || report.packed > 1) && first && report.files.length === 1}{formatSize(first.size)}.{/if}
      {note ?? ''}
    </p>
  </div>
</div>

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

{#if missed}
  <section class="advice">
    <h3>How to get below {limit}</h3>
    <p class="hint">
      Text, fonts, charts and logos take {formatSize(report.kept)} and never change.
    </p>
    <ul>
      {#each adviceFor(report) as text (text)}<li>{text}</li>{/each}
    </ul>
  </section>
{/if}

{#if report.files.length > 1}
  <ul class="files">
    {#each report.files.slice(0, LISTED) as file (file.name)}
      <li><span>{file.name}</span><span>{formatSize(file.size)}</span></li>
    {/each}
    {#if report.files.length > LISTED}<li>and {report.files.length - LISTED} more</li>{/if}
  </ul>
{/if}

{#if report.worst.length > 0}<WorstAreas areas={report.worst} />{/if}
{#if error}<p class="error" role="alert">{error}</p>{/if}

<div class="actions">
  <button class="primary" onclick={() => show(false)}>
    {report.files.length > 1 ? 'Open first file' : 'Open file'}
  </button>
  <button class="secondary" onclick={() => show(true)}><Icon name="folder-open" />Show in folder</button>
  <button class="secondary last" onclick={startOver}>Start over</button>
</div>

<style>
  .headline {
    display: flex;
    gap: 12px;
    color: var(--success);
  }

  .headline > div {
    min-width: 0;
    overflow-wrap: anywhere;
    user-select: text;
  }

  .headline :global(.icon) {
    margin-top: 4px;
  }

  .missed,
  .warn :global(.icon) {
    color: var(--warning);
  }

  .good :global(.icon) {
    color: var(--success);
  }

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

  .files li {
    display: flex;
    justify-content: space-between;
    gap: 16px;
  }

  .files span:first-child {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .files span:last-child {
    flex: none;
    font-family: var(--font-mono);
    font-weight: 500;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }

  .advice {
    border-top: 1px solid var(--line);
    margin-top: 20px;
    padding-top: 16px;
  }

  .advice ul {
    list-style: disc;
    margin-top: 12px;
    padding-left: 20px;
  }

  .files {
    border-top: 1px solid var(--line);
    padding-top: 16px;
  }

  .actions {
    display: flex;
    gap: 12px;
    margin-top: 24px;
  }

  .last {
    margin-left: auto;
  }
</style>
