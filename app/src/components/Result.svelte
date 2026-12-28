<script lang="ts">
  import { adviceFor } from '../lib/advice';
  import { showResult, type Report } from '../lib/engine';
  import { formatSize, plural } from '../lib/format';
  import Icon from './Icon.svelte';
  import ResultFacts from './ResultFacts.svelte';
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

<ResultFacts {report} />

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

  .missed {
    color: var(--warning);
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
