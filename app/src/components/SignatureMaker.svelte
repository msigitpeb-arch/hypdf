<script lang="ts">
  import '@fontsource/marck-script/latin-400.css';
  import '@fontsource/marck-script/latin-ext-400.css';
  import '@fontsource/caveat/latin-400.css';
  import '@fontsource/caveat/latin-ext-400.css';
  import '@fontsource/allura/latin-400.css';
  import '@fontsource/allura/latin-ext-400.css';
  import type { Point } from '../lib/engine';
  import { drawn, typed, uploaded } from '../lib/ink';
  import type { Signature } from '../lib/sign';
  import Colours from './Colours.svelte';
  import Icon from './Icon.svelte';
  import Segments from './Segments.svelte';
  import SignaturePad from './SignaturePad.svelte';

  interface Props {
    made: (signature: Signature) => void;
    cancel?: () => void;
  }
  let { made, cancel }: Props = $props();

  const WAYS = [['draw', 'Draw'], ['type', 'Type'], ['image', 'Image']] as const;
  const INKS = [['Black', '#000000'], ['Blue', '#1b3fa8']] as const;
  const FONTS = ["'Marck Script', cursive", 'Caveat, cursive', 'Allura, cursive'];
  const PAD: Point = [312, 150];
  const LINE = 2.5;

  let way = $state<'draw' | 'type' | 'image'>('draw');
  let colour = $state('#000000');
  let strokes = $state.raw<Point[][]>([]);
  let name = $state('');
  let font = $state(FONTS[0]!);
  let photo = $state.raw<File | null>(null);
  let clearPaper = $state(true);
  let error = $state('');
  let working = $state(false);

  const ready = $derived(
    way === 'draw' ? strokes.length > 0 : way === 'type' ? name.trim() !== '' : photo !== null,
  );

  function make() {
    if (way === 'draw') return drawn(strokes, PAD, colour, LINE);
    if (way === 'type') return typed(name.trim(), font, colour);
    return photo ? uploaded(photo, clearPaper) : null;
  }

  async function finish(event: SubmitEvent) {
    event.preventDefault();
    error = '';
    working = true;
    try {
      const signature = await make();
      if (signature) made(signature);
    } catch (reason) {
      error = way === 'image' ? 'This image cannot be used. Try another JPG or PNG.' : reason instanceof Error ? reason.message : String(reason);
    } finally {
      working = false;
    }
  }
</script>

<form class="stack" onsubmit={finish}>
  <Segments label="Signature" options={WAYS} bind:value={way} />
  {#if way === 'draw'}
    <SignaturePad bind:strokes {colour} line={LINE} size={PAD} />
  {:else if way === 'type'}
    <label class="field">Name <input bind:value={name} maxlength="60" spellcheck="false" /></label>
    <div class="fonts" role="group" aria-label="Style">
      {#each FONTS as option (option)}
        <button type="button" aria-pressed={font === option} style:font-family={option} style:color={colour} onclick={() => (font = option)}>
          {name.trim() || 'Your name'}
        </button>
      {/each}
    </div>
  {:else}
    <label class="secondary file">
      <Icon name="upload-simple" />{photo ? photo.name : 'Choose a JPG or PNG'}
      <input type="file" accept="image/png,image/jpeg" onchange={(event) => (photo = event.currentTarget.files?.[0] ?? null)} />
    </label>
    <label class="check">
      <input type="checkbox" bind:checked={clearPaper} />Make white paper see-through
    </label>
  {/if}
  {#if way !== 'image'}
    <div class="bar">
      <Colours options={INKS} bind:value={colour} />
      {#if way === 'draw'}
        <button type="button" class="secondary" disabled={strokes.length === 0} onclick={() => (strokes = [])}>Clear</button>
      {/if}
    </div>
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <div class="bar">
    {#if cancel}<button type="button" class="secondary" onclick={cancel}>Cancel</button>{/if}
    <button class="secondary apply" disabled={!ready || working}>Add to page</button>
  </div>
</form>

<style>
  .fonts {
    display: grid;
    gap: 8px;
  }

  .fonts button {
    padding: 8px 12px;
    border: 2px solid transparent;
    border-radius: 12px;
    background: var(--paper);
    font-size: 24px;
    line-height: 36px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .fonts [aria-pressed='true'] {
    border-color: var(--focus);
    box-shadow: 0 0 0 1px var(--focus);
  }

  .file {
    cursor: pointer;
    overflow-wrap: anywhere;
  }

  .file:hover {
    background: var(--raised-hover);
  }

  .file:focus-within {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  .file input {
    position: absolute;
    width: 1px;
    height: 1px;
    opacity: 0;
  }

  .apply {
    flex: 1;
  }

  .apply:enabled {
    background: var(--primary);
    color: var(--on-primary);
  }

  .apply:hover:enabled {
    background: var(--primary-hover);
  }
</style>
