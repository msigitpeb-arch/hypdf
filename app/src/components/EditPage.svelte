<script lang="ts">
  import { untrack } from 'svelte';
  import type { Change, Rgb } from '../lib/engine';
  import { marksText, withChange, type Mode } from '../lib/edits';
  import type { Picture } from '../lib/picture.svelte';
  import DrawLayer from './DrawLayer.svelte';
  import NoteLayer from './NoteLayer.svelte';
  import TextLayer from './TextLayer.svelte';

  interface Props {
    picture: Picture;
    file: number;
    page: number;
    size: [number, number];
    mode: Mode;
    colour: Rgb;
    /** Line width of shapes, or the font size of added text, in points. */
    thickness: number;
    changes: Change[];
    commit: (changes: Change[]) => void;
  }
  let { picture, file, page, size, mode, colour, thickness, changes, commit }: Props = $props();

  let width = $state(1);
  const scale = $derived(width / size[0]);
  const onPage = (list: Change[]) => list.filter((change) => change.page === page);

  $effect(() => {
    void mode; // Changing the tool drops a draft that could not be added.
    const shown = onPage(changes);
    const [from, number] = [file, page];
    untrack(() => void picture.show(from, number, shown));
  });
  $effect(() => () => picture.clear());

  const draft = (change: Change | null) =>
    picture.show(file, page, onPage(change ? withChange(changes, change) : changes));

  /** Adds a change only if it can be drawn. */
  async function add(change: Change): Promise<boolean> {
    const works = await draft(change);
    if (works) commit(withChange(changes, change));
    return works;
  }
</script>

<div class="page" bind:clientWidth={width} style:aspect-ratio="{size[0]} / {size[1]}">
  {#if picture.url}<img src={picture.url} alt="Page {page + 1}" draggable="false" />{/if}
  {#if mode === 'text'}
    <TextLayer {file} {page} {scale} {changes} error={picture.error} {draft} {add} {commit} />
  {:else if mode === 'note'}
    <NoteLayer {page} {size} {scale} {colour} fontSize={thickness} error={picture.error} {draft} {add} />
  {:else}
    <DrawLayer {file} {page} {size} {scale} {mode} {colour} {thickness} {add} />
  {/if}
</div>
{#if picture.error && (marksText(mode) || mode === 'pen' || mode === 'rectangle')}
  <p class="error" role="alert">{picture.error}</p>
{/if}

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
