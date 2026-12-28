<script lang="ts">
  import { pageUrl } from '../lib/engine';

  interface Props {
    file: number;
    page: number;
    rotate: number;
    size: [number, number];
    /** White paper instead of a page of the file. */
    empty?: boolean;
  }
  let { file, page, rotate, size, empty = false }: Props = $props();

  const BOX = { width: 126, height: 166 };
  /** Sharp on screens with 200% scaling. */
  const SIDE = 360;

  const fit = (width: number, height: number) =>
    Math.min(BOX.width / width, BOX.height / height);
  const sideways = $derived(rotate % 180 !== 0);
  const scale = $derived(fit(size[0], size[1]));
  const turned = $derived(sideways ? fit(size[1], size[0]) / scale : 1);
  let status = $state<'loading' | 'ready' | 'failed'>('loading');
</script>

<span class="box">
  {#if empty}
    <span
      class="paper"
      style:width="{size[0] * scale}px"
      style:height="{size[1] * scale}px"
      style:transform="rotate({rotate}deg) scale({turned})"
    ></span>
  {:else}
  <img
    class={status}
    src={pageUrl(file, page, SIDE)}
    alt=""
    loading="lazy"
    draggable="false"
    style:width="{size[0] * scale}px"
    style:height="{size[1] * scale}px"
    style:transform="rotate({rotate}deg) scale({turned})"
    onload={() => (status = 'ready')}
    onerror={() => (status = 'failed')}
  />
  {/if}
  {#if status === 'failed'}<small>No preview</small>{/if}
</span>

<style>
  .box {
    height: 166px;
    display: grid;
    place-items: center;
    position: relative;
  }

  img,
  .paper {
    border-radius: 8px;
    background: var(--raised);
    box-shadow: 0 0 0 1px var(--line);
    transition: transform 150ms;
  }

  .paper {
    background: var(--paper);
  }

  .failed {
    opacity: 0;
  }

  small {
    position: absolute;
    font-size: 12px;
    color: var(--muted);
  }
</style>
