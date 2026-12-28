<script lang="ts">
  import AppHeader from './components/AppHeader.svelte';
  import Home from './components/Home.svelte';
  import UpdateCard from './components/UpdateCard.svelte';
  import { route } from './lib/route.svelte';
  import { updates } from './lib/updates.svelte';
  import Compress from './tools/Compress.svelte';
  import Crop from './tools/Crop.svelte';
  import Edit from './tools/Edit.svelte';
  import Images from './tools/Images.svelte';
  import Merge from './tools/Merge.svelte';
  import Ocr from './tools/Ocr.svelte';
  import Organize from './tools/Organize.svelte';
  import MultiTool from './tools/MultiTool.svelte';
  import Password from './tools/Password.svelte';
  import PdfToImages from './tools/PdfToImages.svelte';
  import PickPages from './tools/PickPages.svelte';
  import RunningText from './tools/RunningText.svelte';
  import Sign from './tools/Sign.svelte';
  import Split from './tools/Split.svelte';
  import Watermark from './tools/Watermark.svelte';
  import Workflow from './tools/Workflow.svelte';

  updates.start();
</script>

<!-- The web view's own menu offers actions like Reload that would lose the current work. -->
<svelte:window oncontextmenu={(event) => event.preventDefault()} />

{#if route.tool}
  <AppHeader />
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
    {:else if route.tool === 'numbers' || route.tool === 'header'}
      <RunningText mode={route.tool} />
    {:else if route.tool === 'ocr'}
      <Ocr />
    {:else if route.tool === 'watermark'}
      <Watermark />
    {:else if route.tool === 'images'}
      <Images />
    {:else if route.tool === 'export'}
      <PdfToImages />
    {:else if route.tool === 'protect' || route.tool === 'unlock'}
      <Password mode={route.tool} />
    {:else if route.tool === 'multi'}
      <MultiTool />
    {:else if route.tool === 'workflow'}
      <Workflow />
    {/if}
  </main>
{:else}
  <Home />
{/if}
<UpdateCard />

<style>
  main {
    max-width: 1328px;
    margin: auto;
    padding: 32px 24px;
  }
</style>
