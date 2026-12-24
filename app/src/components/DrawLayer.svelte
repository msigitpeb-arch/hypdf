<script lang="ts">
  import { selectText, type Change, type Corners, type Point, type Rgb } from '../lib/engine';
  import { boundsOf, marksText, outline, type Mode } from '../lib/edits';

  interface Props {
    file: number;
    page: number;
    size: [number, number];
    scale: number;
    mode: Exclude<Mode, 'text' | 'note'>;
    colour: Rgb;
    thickness: number;
    add: (change: Change) => Promise<boolean>;
  }
  let { file, page, size, scale, mode, colour, thickness, add }: Props = $props();

  /** Shorter drags are clicks. In points. */
  const SHORTEST = 2;

  let points = $state.raw<Point[]>([]);
  let areas = $state.raw<Corners[]>([]);
  let drawing = $state(false);
  let asking = false;
  const paint = $derived(`rgb(${colour.map((c) => c * 255).join(' ')})`);
  const box = $derived(points.length > 0 ? boundsOf(points) : null);

  function place(event: PointerEvent): Point {
    const corner = (event.currentTarget as Element).getBoundingClientRect();
    const x = (event.clientX - corner.left) / scale;
    const y = (event.clientY - corner.top) / scale;
    return [Math.min(Math.max(x, 0), size[0]), Math.min(Math.max(y, 0), size[1])];
  }

  function start(event: PointerEvent) {
    if (event.button !== 0 || drawing) return;
    (event.currentTarget as Element).setPointerCapture(event.pointerId);
    points = [place(event)];
    areas = [];
    drawing = true;
  }

  function move(event: PointerEvent) {
    if (!drawing) return;
    const next = place(event);
    points = mode === 'pen' ? [...points, next] : [points[0]!, next];
    if (marksText(mode)) void look();
  }

  /** Shows what is selected so far; asks again only after the last answer. */
  async function look() {
    if (asking) return;
    asking = true;
    try {
      const found = await selectText(file, page, points[0]!, points.at(-1)!);
      if (drawing) areas = found;
    } catch {
      areas = [];
    } finally {
      asking = false;
    }
  }

  async function finish() {
    if (!drawing) return;
    drawing = false;
    const change = await toChange();
    if (change) await add(change);
    points = [];
    areas = [];
  }

  async function toChange(): Promise<Change | null> {
    const drawn = points;
    const area = boundsOf(drawn);
    const [wide, tall] = [area.right - area.left, area.bottom - area.top];
    if (Math.max(wide, tall) < SHORTEST) return null;
    if (mode === 'pen') return { kind: mode, page, strokes: [drawn], width: thickness, colour };
    if (mode === 'rectangle') {
      if (Math.min(wide, tall) < SHORTEST) return null;
      return { kind: mode, page, area, width: thickness, colour };
    }
    const found = await selectText(file, page, drawn[0]!, drawn.at(-1)!).catch(() => []);
    return found.length > 0 ? { kind: mode, page, areas: found, colour } : null;
  }
</script>

<svg
  class={mode}
  role="presentation"
  viewBox="0 0 {size[0]} {size[1]}"
  onpointerdown={start}
  onpointermove={move}
  onpointerup={finish}
  onpointercancel={() => (drawing = false)}
>
  {#if marksText(mode)}
    {#each areas as area, index (index)}
      <polygon points={outline(area)} fill={paint} opacity="0.35" />
    {/each}
  {:else if mode === 'pen'}
    <polyline points={points.map((p) => p.join(',')).join(' ')} fill="none" stroke={paint} stroke-width={thickness} />
  {:else if box}
    <rect
      x={box.left}
      y={box.top}
      width={box.right - box.left}
      height={box.bottom - box.top}
      fill="none"
      stroke={paint}
      stroke-width={thickness}
    />
  {/if}
</svg>

<style>
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    cursor: text;
    touch-action: none;
  }

  .pen,
  .rectangle {
    cursor: crosshair;
  }
</style>
