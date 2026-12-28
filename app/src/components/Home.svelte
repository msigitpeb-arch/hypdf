<script lang="ts">
  import { onDestroy } from 'svelte';
  import { onDrop } from '../lib/engine';
  import { history } from '../lib/history.svelte';
  import { quickDrop } from '../lib/quickdrop.svelte';
  import { home } from '../lib/route.svelte';
  import { CATEGORIES, searchTools, type Category } from '../lib/tools';
  import QuickDrop from './QuickDrop.svelte';
  import QuickDropFiles from './QuickDropFiles.svelte';
  import RecentCard from './RecentCard.svelte';
  import RecentFiles from './RecentFiles.svelte';
  import Sidebar from './Sidebar.svelte';
  import ToolPanel from './ToolPanel.svelte';
  import WorkflowCard from './WorkflowCard.svelte';
  import WorkflowList from './WorkflowList.svelte';

  let query = $state('');
  let over = $state(false);
  let overCount = $state(0);

  $effect(() => {
    if (!history.loaded) void history.load();
  });

  $effect(() => {
    const listening = onDrop(
      (state, count) => {
        over = state === 'over';
        overCount = count;
        if (state === 'over') {
          if (home.view !== 'all') home.view = 'all';
          if (query) query = '';
        }
      },
      (paths) => {
        if (paths.length === 0) return;
        query = '';
        home.view = 'all';
        void quickDrop.add(paths);
      },
    );
    return () => void listening.then((stop) => stop());
  });

  onDestroy(() => quickDrop.clear());

  const wanted = $derived(query.trim());
  const results = $derived(wanted ? searchTools(wanted) : []);
  const selected = $derived(CATEGORIES.find((category) => category.id === home.view));
  const hasFiles = $derived(quickDrop.files.length > 0);
  const fittingSet = $derived(new Set(quickDrop.fitting));
  const showWorkflowCard = $derived(!hasFiles || fittingSet.has('workflow'));

  const panelsById = (ids: string[]): Category[] =>
    ids.flatMap((id) => {
      const found = CATEGORIES.find((category) => category.id === id);
      if (!found) return [];
      if (!hasFiles) return [found];
      const tools = found.tools.filter((tool) => fittingSet.has(tool.id));
      return tools.length > 0 ? [{ ...found, tools }] : [];
    });

  const pairPanels = $derived(panelsById(['to-pdf', 'from-pdf']));
</script>

<svelte:window onfocus={() => void history.load()} />

<div class="shell">
  <Sidebar bind:query firstMatch={results[0]?.tools[0]} />

  <main class="content">
    {#if wanted}
      {#if results.length > 0}
        <h1>Results for "{wanted}"</h1>
        <div class="sections">
          {#each results as category (category.id)}
            <ToolPanel {category} />
          {/each}
        </div>
      {:else}
        <h1>No tool matches "{wanted}"</h1>
        <p class="subtitle">Try a task, such as merge, sign or compress.</p>
      {/if}
    {:else if home.view === 'all'}
      <header class="intro">
        <h1>PDF Tools Workspace</h1>
        <p class="subtitle">Run several steps at once, edit pages, or convert files.</p>
      </header>
      <div class="sections">
        {#if hasFiles}
          <QuickDropFiles {over} count={overCount} />
          {#if showWorkflowCard}
            <div class="hero-cards single">
              <WorkflowCard />
            </div>
          {/if}
        {:else}
          <div class="hero-cards">
            <WorkflowCard />
            <QuickDrop {over} count={overCount} />
            <RecentCard />
          </div>
        {/if}
        {#each panelsById(['edit', 'organize']) as category (category.id)}
          <ToolPanel {category} />
        {/each}
        {#if pairPanels.length > 0}
          <div class={['pair', { single: pairPanels.length === 1 }]}>
            {#each pairPanels as category (category.id)}
              <ToolPanel {category} />
            {/each}
          </div>
        {/if}
        {#each panelsById(['optimize', 'password']) as category (category.id)}
          <ToolPanel {category} />
        {/each}
      </div>
    {:else if home.view === 'workflows'}
      <h1>Saved Workflows</h1>
      <div class="sections">
        <WorkflowList />
      </div>
    {:else if home.view === 'recent'}
      <RecentFiles />
    {:else if selected}
      <h1>{selected.name}</h1>
      <div class="sections">
        {#if selected.id === 'automate'}
          <WorkflowCard />
        {:else}
          <ToolPanel category={selected} bare />
        {/if}
      </div>
    {/if}
  </main>
</div>

<style>
  .shell {
    display: grid;
    grid-template-columns: 240px minmax(0, 1fr);
    min-height: 100dvh;
  }

  .content {
    width: 100%;
    max-width: 1680px;
    margin-inline: auto;
    padding: 28px 32px 32px;
    display: grid;
    align-content: start;
    gap: 20px;
  }

  .intro {
    display: grid;
    gap: 4px;
  }

  .subtitle {
    color: var(--muted);
  }

  .sections {
    display: grid;
    gap: 16px;
  }

  .hero-cards {
    display: grid;
    grid-template-columns: 1.1fr 1fr 1fr;
    gap: 16px;
  }

  @media (max-width: 1259px) {
    .hero-cards {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .hero-cards > :global(:first-child) {
      grid-column: 1 / -1;
    }
  }

  .hero-cards.single,
  .pair.single {
    grid-template-columns: minmax(0, 1fr);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 16px;
  }

  @media (max-width: 1020px) {
    .pair {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
