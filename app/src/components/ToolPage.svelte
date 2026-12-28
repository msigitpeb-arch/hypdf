<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Report } from '../lib/engine';
  import { history } from '../lib/history.svelte';
  import type { Job } from '../lib/job.svelte';
  import { leave } from '../lib/route.svelte';
  import type { Tool } from '../lib/tools';
  import Icon from './Icon.svelte';
  import ProgressBar from './ProgressBar.svelte';
  import Result from './Result.svelte';

  interface Props {
    tool: Tool;
    job: Job;
    /** Pages get the full window width instead of a form panel. */
    wide?: boolean;
    /** What the result headline is measured against, such as "report.pdf was 24.10 MB". */
    note?: string;
    limit?: string;
    restart: () => void;
    /** Asks before unsaved work is lost; `false` stays on the page. */
    mayLeave?: () => Promise<boolean>;
    children: Snippet;
    /** The primary button and what belongs next to it. */
    action?: Snippet;
  }
  let { tool, job, wide = false, note, limit, restart, mayLeave, children, action }: Props = $props();

  const showWide = $derived(wide && !job.report);
  let page = $state<HTMLElement>();

  let remembered: Report | null = null;
  $effect(() => page?.focus());
  $effect(() => {
    if (job.report && job.report !== remembered) {
      remembered = job.report;
      scrollTo(0, 0);
      void history.remember(tool.id).catch((error) => console.error(error));
    } else if (!job.report) {
      remembered = null;
    }
  });

  async function goBack() {
    if (!job.report && mayLeave && !(await mayLeave())) return;
    if (job.running) job.cancel();
    leave();
  }

  function startOver() {
    job.report = null;
    restart();
  }
</script>

<section class={{ panel: !showWide }} tabindex="-1" bind:this={page} aria-label={tool.name}>
  <button class="back" onclick={goBack}><Icon name="arrow-left" />Back to tools</button>
  {#if job.report}
    <Result report={job.report} {note} {limit} {startOver} />
  {:else}
    <h1>{tool.name}</h1>
    <p class="description">{tool.description}</p>
    <div class="stack" inert={job.running}>{@render children()}</div>
    {#if job.error || job.running || action}
      <div class="foot stack">
        {#if job.error}<p class="error" role="alert">{job.error}</p>{/if}
        {#if job.running}
          <ProgressBar progress={job.progress} cancel={() => job.cancel()} />
        {:else}
          {@render action?.()}
        {/if}
      </div>
    {/if}
  {/if}
</section>

<style>
  section:focus {
    outline: none;
  }

  .panel {
    max-width: 672px;
    margin: auto;
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: 24px;
    padding: 32px 32px 0;
  }

  .panel::after {
    content: '';
    display: block;
    height: 32px;
  }

  .back {
    display: inline-flex;
    gap: 8px;
    align-items: center;
    color: var(--focus);
    font-weight: 600;
    padding: 0;
    margin-bottom: 20px;
    border-radius: 8px;
  }

  .back:hover {
    color: var(--strong);
  }

  .description {
    color: var(--muted);
    margin: 8px 0 24px;
  }

  .foot {
    position: sticky;
    bottom: 0;
    z-index: 1;
    margin: 24px -1px 0;
    padding: 16px 1px;
    background: var(--page);
    border-top: 1px solid var(--line);
  }

  .panel .foot {
    background: var(--card);
    margin: 24px 0 -32px;
    padding: 16px 0 32px;
  }
</style>
