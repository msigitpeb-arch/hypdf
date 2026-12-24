<script lang="ts">
  import type { Snippet } from 'svelte';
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

  $effect(() => page?.focus());
  $effect(() => {
    if (job.report) scrollTo(0, 0);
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
    background: var(--surface);
    border: 1px solid var(--raised);
    border-radius: 12px;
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
    color: var(--link);
    font-weight: 600;
    padding: 0;
    margin-bottom: 20px;
    border-radius: 4px;
  }

  .back:hover {
    color: var(--icon);
  }

  .description {
    color: var(--muted);
    margin: 8px 0 24px;
  }

  .foot {
    position: sticky;
    bottom: 0;
    z-index: 1;
    margin-top: 24px;
    padding: 16px 0;
    background: var(--page);
    border-top: 1px solid var(--line);
  }

  .panel .foot {
    background: var(--surface);
    margin-bottom: -32px;
    padding-bottom: 32px;
  }
</style>
