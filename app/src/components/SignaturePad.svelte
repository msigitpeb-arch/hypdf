<script lang="ts">
  import type { Point } from '../lib/engine';
  import { strokePath } from '../lib/ink';

  interface Props {
    strokes: Point[][];
    colour: string;
    line: number;
    size: Point;
  }
  let { strokes = $bindable(), colour, line, size }: Props = $props();
  let drawing = $state(false);

  function place(event: PointerEvent): Point {
    const box = (event.currentTarget as Element).getBoundingClientRect();
    return [
      ((event.clientX - box.left) / box.width) * size[0],
      ((event.clientY - box.top) / box.height) * size[1],
    ];
  }

  function start(event: PointerEvent) {
    if (event.button !== 0) return;
    (event.currentTarget as Element).setPointerCapture(event.pointerId);
    strokes = [...strokes, [place(event)]];
    drawing = true;
  }

  function move(event: PointerEvent) {
    if (!drawing) return;
    strokes = [...strokes.slice(0, -1), [...strokes.at(-1)!, place(event)]];
  }
</script>

<!-- Drawing needs a pointer; typing a name does the same with the keyboard. -->
<svg
  role="img"
  aria-label="Drawing area"
  viewBox="0 0 {size[0]} {size[1]}"
  onpointerdown={start}
  onpointermove={move}
  onlostpointercapture={() => (drawing = false)}
>
  {#if strokes.length === 0}
    <text x={size[0] / 2} y={size[1] / 2 + 5} text-anchor="middle">Draw your signature here</text>
  {/if}
  {#each strokes as points, index (index)}
    <path d={strokePath(points)} stroke={colour} stroke-width={line} />
  {/each}
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    background: var(--paper);
    border-radius: 12px;
    cursor: crosshair;
    touch-action: none;
  }

  path {
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  text {
    fill: #5f6368;
    font-size: 14px;
    pointer-events: none;
  }
</style>
