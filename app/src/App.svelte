<script lang="ts">
  import icon from './assets/icon.png';
  import Home from './components/Home.svelte';
  import { route } from './lib/route.svelte';
  import Compress from './tools/Compress.svelte';
  import Crop from './tools/Crop.svelte';
  import Edit from './tools/Edit.svelte';
  import Images from './tools/Images.svelte';
  import Merge from './tools/Merge.svelte';
  import Organize from './tools/Organize.svelte';
  import MultiTool from './tools/MultiTool.svelte';
  import PickPages from './tools/PickPages.svelte';
  import Sign from './tools/Sign.svelte';
  import Split from './tools/Split.svelte';
  import Workflow from './tools/Workflow.svelte';
</script>

<!-- The web view's own menu offers actions like Reload that would lose the current work. -->
<svelte:window oncontextmenu={(event) => event.preventDefault()} />

<header>
  <img src={icon} alt="" width="32" height="32" />
  <b>Hyper PDF</b>
</header>
<main>
  {#if route.tool === 'merge'}
    <Merge />
  {:else if route.tool === 'split'}
    <Split />
  {:else if route.tool === 'extract' || route.tool === 'delete'}
    <PickPages mode={route.tool} />
  {:else if route.tool === 'organize'}
    <Organize />
  {:else if route.tool === 'compress'}
    <Compress />
  {:else if route.tool === 'crop'}
    <Crop />
  {:else if route.tool === 'edit'}
    <Edit />
  {:else if route.tool === 'sign'}
    <Sign />
  {:else if route.tool === 'images'}
    <Images />
  {:else if route.tool === 'multi'}
    <MultiTool />
  {:else if route.tool === 'workflow'}
    <Workflow />
  {:else}
    <Home />
  {/if}
</main>

<style>
  header {
    height: 64px;
    position: sticky;
    top: 0;
    z-index: 2;
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 0 24px;
    background: var(--page);
    border-bottom: 1px solid var(--line);
  }

  b {
    color: var(--strong);
    font-size: 18px;
  }

  main {
    max-width: 1328px;
    margin: auto;
    padding: 32px 24px;
  }
</style>
