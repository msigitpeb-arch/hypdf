<script lang="ts">
  import { untrack } from 'svelte';
  import type { Change, OpenedFile } from '../lib/engine';
  import type { Picture } from '../lib/picture.svelte';
  import Pager from './Pager.svelte';

  interface Props {
    picture: Picture;
    file: OpenedFile;
    changes: Change[];
  }
  let { picture, file, changes }: Props = $props();

  let page = $state(0);
  const size = $derived<[number, number]>(file.pages[page] ?? [595, 842]);

  $effect(() => {
    const shown = changes.filter((change) => change.page === page);
    const [id, number] = [file.id, page];
    untrack(() => void picture.show(id, number, shown));
  });
  $effect(() => () => picture.clear());
</script>

<div class="view">
  <div class="page" style:--ratio="{size[0] / size[1]}">
    {#if picture.url}<img src={picture.url} alt="Page {page + 1}" draggable="false" />{/if}
  </div>
  <Pager bind:page count={file.pages.length} />
</div>

<style>
  /* Both edges of the page stay in view, since the text is added there. */
  .view {
    position: sticky;
    top: 80px;
    min-width: 0;
  }

  .page {
    width: min(100%, max(240px, (100vh - 250px) * var(--ratio)));
    aspect-ratio: var(--ratio);
    margin: auto;
    background: var(--paper);
    box-shadow: 0 0 0 1px var(--line);
  }

  img {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
