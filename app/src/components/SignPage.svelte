<script lang="ts">
  import { pageUrl, type Bounds, type Change } from '../lib/engine';
  import type { Placed, Signature } from '../lib/sign';
  import PlacedSignature from './PlacedSignature.svelte';

  interface Props {
    file: number;
    page: number;
    size: [number, number];
    placed: Placed[];
    signatures: Signature[];
    selected: Change | null;
    update: (placed: Change[]) => void;
  }
  let { file, page, size, placed, signatures, selected = $bindable(), update }: Props = $props();

  const SIDE = 1800;
  let width = $state(1);
  const urls = $derived(new Map(signatures.map(({ picture, url }) => [picture, url])));

  function change(index: number, area: Bounds) {
    const next = { ...placed[index]!, area };
    update(placed.with(index, next));
    selected = next;
  }
</script>

<div class="page" bind:clientWidth={width} style:aspect-ratio="{size[0]} / {size[1]}">
  <img
    src={pageUrl(file, page, SIDE)}
    alt="Page {page + 1}"
    draggable="false"
    onpointerdown={() => (selected = null)}
  />
  {#each placed as item, index (index)}
    {#if item.page === page}
      <PlacedSignature
        url={urls.get(item.picture) ?? ''}
        area={item.area}
        {size}
        scale={width / size[0]}
        selected={item === selected}
        select={() => (selected = item)}
        change={(area) => change(index, area)}
        remove={() => update(placed.filter((other) => other !== item))}
      />
    {/if}
  {/each}
</div>

<style>
  .page {
    position: relative;
    width: 100%;
    background: var(--paper);
    box-shadow: 0 0 0 1px var(--line);
  }

  img {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
