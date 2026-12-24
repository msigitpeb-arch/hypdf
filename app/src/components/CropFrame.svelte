<script lang="ts">
  import { drag, SIDES, toMm, type Side } from '../lib/crop';
  import { pageUrl, type Margins } from '../lib/engine';

  interface Props {
    file: number;
    page: number;
    size: [number, number];
    /** In millimetres. */
    margins: Margins;
  }
  let { file, page, size, margins = $bindable() }: Props = $props();

  const SIDE = 1400;
  const HANDLES: [string, Side[]][] = [
    ['nw', ['top', 'left']],
    ['n', ['top']],
    ['ne', ['top', 'right']],
    ['e', ['right']],
    ['se', ['bottom', 'right']],
    ['s', ['bottom']],
    ['sw', ['bottom', 'left']],
    ['w', ['left']],
  ];

  let box = $state<HTMLElement>();
  const share = (side: Side) => {
    const length = side === 'left' || side === 'right' ? size[0] : size[1];
    return `${(Math.max(0, margins[side] || 0) / toMm(length)) * 100}%`;
  };

  function start(event: PointerEvent, sides: readonly Side[]) {
    if (!box || event.button !== 0) return;
    event.stopPropagation();
    const target = event.currentTarget as HTMLElement;
    target.setPointerCapture(event.pointerId);
    const from = { x: event.clientX, y: event.clientY };
    const before = $state.snapshot(margins);
    const scale = toMm(size[0]) / box.clientWidth;
    target.onpointermove = (move) => {
      const by = { x: (move.clientX - from.x) * scale, y: (move.clientY - from.y) * scale };
      margins = drag(before, sides, by, size);
    };
    target.onlostpointercapture = () => (target.onpointermove = null);
  }
</script>

<!-- Dragging is a shortcut; the margin fields do the same with the keyboard. -->
<div
  class="page"
  bind:this={box}
  style:aspect-ratio="{size[0]} / {size[1]}"
  style:--ratio={size[0] / size[1]}
>
  <img src={pageUrl(file, page, SIDE)} alt="Page {page + 1}" draggable="false" />
  <div class="shade">
    <div
      style:top={share('top')}
      style:right={share('right')}
      style:bottom={share('bottom')}
      style:left={share('left')}
    ></div>
  </div>
  <div
    class="frame"
    role="presentation"
    style:top={share('top')}
    style:right={share('right')}
    style:bottom={share('bottom')}
    style:left={share('left')}
    onpointerdown={(event) => start(event, SIDES)}
  >
    {#each HANDLES as [place, sides] (place)}
      <span
        class="handle"
        role="presentation"
        style:cursor="{place}-resize"
        style:left={place.includes('w') ? '0' : place.includes('e') ? '100%' : '50%'}
        style:top={place.includes('n') ? '0' : place.includes('s') ? '100%' : '50%'}
        onpointerdown={(event) => start(event, sides)}
      ></span>
    {/each}
  </div>
</div>

<style>
  .page {
    position: relative;
    width: min(100%, max(100vh - 400px, 320px) * var(--ratio));
    margin: auto;
    background: var(--raised);
    touch-action: none;
  }

  img {
    display: block;
    width: 100%;
    height: 100%;
  }

  .shade {
    position: absolute;
    inset: 0;
    overflow: hidden;
  }

  .shade div {
    position: absolute;
    box-shadow: 0 0 0 9999px #000000a6;
  }

  .frame {
    position: absolute;
    outline: 2px solid var(--accent);
    cursor: move;
  }

  .handle {
    position: absolute;
    width: 14px;
    height: 14px;
    margin: -7px;
    border-radius: 50%;
    background: var(--strong);
    border: 3px solid var(--accent);
  }
</style>
