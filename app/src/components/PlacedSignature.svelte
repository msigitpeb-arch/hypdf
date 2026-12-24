<script lang="ts">
  import type { Bounds } from '../lib/engine';
  import { withShortcut } from '../lib/keys';
  import { moveArea, resizeArea } from '../lib/sign';
  import Icon from './Icon.svelte';

  interface Props {
    url: string;
    area: Bounds;
    /** The page in points, and pixels per point. */
    size: [number, number];
    scale: number;
    selected: boolean;
    select: () => void;
    change: (area: Bounds) => void;
    remove: () => void;
  }
  let { url, area, size, scale, selected, select, change, remove }: Props = $props();

  const STEP = 1;
  const LARGE_STEP = 10;

  let live = $state.raw<Bounds | null>(null);
  const shown = $derived(live ?? area);

  function start(event: PointerEvent, how: 'move' | 'resize') {
    if (event.button !== 0) return;
    event.stopPropagation();
    select();
    const target = event.currentTarget as HTMLElement;
    target.setPointerCapture(event.pointerId);
    const from = { x: event.clientX, y: event.clientY };
    const before = area;
    target.onpointermove = (move) => {
      const across = (move.clientX - from.x) / scale;
      const down = (move.clientY - from.y) / scale;
      live =
        how === 'move' ? moveArea(before, across, down, size) : resizeArea(before, across, size);
    };
    target.onlostpointercapture = () => {
      target.onpointermove = null;
      if (live) change(live);
      live = null;
    };
  }

  function press(event: KeyboardEvent) {
    const step = event.shiftKey ? LARGE_STEP : STEP;
    const moves: Record<string, () => void> = {
      ArrowLeft: () => change(moveArea(area, -step, 0, size)),
      ArrowRight: () => change(moveArea(area, step, 0, size)),
      ArrowUp: () => change(moveArea(area, 0, -step, size)),
      ArrowDown: () => change(moveArea(area, 0, step, size)),
      '+': () => change(resizeArea(area, LARGE_STEP, size)),
      '-': () => change(resizeArea(area, -LARGE_STEP, size)),
      Delete: remove,
    };
    const act = moves[event.key];
    if (!act || withShortcut(event) || event.altKey) return;
    event.preventDefault();
    act();
  }
</script>

<div
  class={['placed', { selected }]}
  style:left="{shown.left * scale}px"
  style:top="{shown.top * scale}px"
  style:width="{(shown.right - shown.left) * scale}px"
  style:height="{(shown.bottom - shown.top) * scale}px"
>
  <button
    class="body"
    aria-label="Signature. Arrow keys move it, plus and minus change its size, Delete removes it."
    onpointerdown={(event) => start(event, 'move')}
    onfocus={select}
    onkeydown={press}
  >
    <img src={url} alt="" draggable="false" />
  </button>
  {#if selected}
    <button class="remove" aria-label="Remove signature" title="Remove" onclick={remove}><Icon name="x" size={14} /></button>
    <span class="handle" role="presentation" onpointerdown={(event) => start(event, 'resize')}></span>
  {/if}
</div>

<style>
  .placed {
    position: absolute;
    touch-action: none;
  }

  .body {
    width: 100%;
    height: 100%;
    padding: 0;
    cursor: move;
    border-radius: 0;
    outline-offset: 4px;
  }

  .body:hover,
  .selected .body {
    outline: 2px solid var(--accent-line);
  }

  img {
    display: block;
    width: 100%;
    height: 100%;
  }

  .handle {
    position: absolute;
    right: -12px;
    bottom: -12px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--strong);
    border: 2px solid var(--accent-line);
    cursor: nwse-resize;
  }

  .remove {
    position: absolute;
    top: -16px;
    right: -16px;
    width: 24px;
    height: 24px;
    padding: 0;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--raised);
    color: var(--strong);
  }
</style>
