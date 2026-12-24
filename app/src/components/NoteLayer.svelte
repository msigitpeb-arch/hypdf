<script lang="ts">
  import type { Change, Point, Rgb } from '../lib/engine';
  import { withShortcut } from '../lib/keys';
  import { LINE_HEIGHT, noteArea } from '../lib/note';

  interface Props {
    page: number;
    size: [number, number];
    scale: number;
    colour: Rgb;
    fontSize: number;
    error: string;
    draft: (change: Change | null) => Promise<boolean>;
    add: (change: Change) => Promise<boolean>;
  }
  let { page, size, scale, colour, fontSize, error, draft, add }: Props = $props();

  let place = $state.raw<Point | null>(null);
  let text = $state('');
  const area = $derived(place && noteArea(place, text || ' ', fontSize, size));

  function begin(event: MouseEvent) {
    if (place) return;
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const x = (event.clientX - box.left) / scale;
    const y = (event.clientY - box.top) / scale;
    text = '';
    place = [x, y - (fontSize * LINE_HEIGHT) / 2];
  }

  async function finish() {
    if (!area) return;
    if (!text.trim()) return cancel();
    const works = await add({ kind: 'note', page, area, text: text.trimEnd(), size: fontSize, colour });
    if (works) place = null;
  }

  function cancel() {
    if (error) void draft(null);
    place = null;
  }

  function press(event: KeyboardEvent) {
    if (event.key === 'Escape') cancel();
    if (event.key === 'Enter' && withShortcut(event)) void finish();
  }

  const focus = (field: HTMLTextAreaElement) => field.focus();
</script>

<!-- Placing text needs a position on the page, so it works with a pointer only. -->
<div class="layer" role="presentation" onclick={begin}></div>
{#if area}
  <textarea
    aria-label="Text to add"
    aria-invalid={error !== ''}
    spellcheck="false"
    style:left="{area.left * scale}px"
    style:top="{area.top * scale}px"
    style:width="{(area.right - area.left) * scale}px"
    style:height="{(area.bottom - area.top) * scale}px"
    style:font-size="{fontSize * scale}px"
    style:line-height={LINE_HEIGHT}
    style:color="rgb({colour.map((c) => c * 255).join(' ')})"
    bind:value={text}
    onblur={finish}
    onkeydown={press}
    {@attach focus}
  ></textarea>
  <p class={{ error }} style:left="{area.left * scale}px" style:top="{area.bottom * scale + 8}px">
    {error ? error : 'Click outside to finish, Esc to cancel'}
  </p>
{/if}

<style>
  .layer {
    position: absolute;
    inset: 0;
    cursor: text;
  }

  textarea {
    position: absolute;
    padding: 0;
    border: 0;
    outline: 2px solid var(--accent-line);
    outline-offset: 2px;
    background: #ffffffd9;
    font-family: Arial, Helvetica, sans-serif;
    resize: none;
    overflow: hidden;
    caret-color: #000;
  }

  textarea::selection {
    background: var(--accent);
    color: #fff;
  }

  p {
    position: absolute;
    padding: 4px 10px;
    border-radius: 6px;
    background: var(--surface);
    font-size: 12px;
    white-space: nowrap;
    pointer-events: none;
  }
</style>
