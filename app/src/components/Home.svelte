<script lang="ts">
  import { history } from '../lib/history.svelte';
  import { home } from '../lib/route.svelte';
  import { CATEGORIES, searchTools, type Category } from '../lib/tools';
  import RecentCard from './RecentCard.svelte';
  import RecentFiles from './RecentFiles.svelte';
  import Sidebar from './Sidebar.svelte';
  import ToolPanel from './ToolPanel.svelte';
  import WorkflowCard from './WorkflowCard.svelte';
  import WorkflowList from './WorkflowList.svelte';

  let query = $state('');

  $effect(() => {
    if (!history.loaded) void history.load();
  });

  const wanted = $derived(query.trim());
  const results = $derived(wanted ? searchTools(wanted) : []);
  const selected = $derived(CATEGORIES.find((category) => category.id === home.view));

  const panelsById = (ids: string[]): Category[] =>
    ids.flatMap((id) => {
      const found = CATEGORIES.find((category) => category.id === id);
      return found ? [found] : [];
    });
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
        <div class="hero-cards">
          <WorkflowCard />
          <RecentCard />
        </div>
        {#each panelsById(['edit', 'organize']) as category (category.id)}
          <ToolPanel {category} />
        {/each}
        <div class="pair">
          {#each panelsById(['to-pdf', 'from-pdf']) as category (category.id)}
            <ToolPanel {category} />
          {/each}
        </div>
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
    max-width: 1040px;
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
    grid-template-columns: 1.1fr 1fr;
    gap: 16px;
  }

  @media (max-width: 1099px) {
    .hero-cards {
      grid-template-columns: minmax(0, 1fr);
    }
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
