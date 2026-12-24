<script module lang="ts">
  import type { OpenedFile } from '../lib/engine';

  export interface Entry {
    file: OpenedFile;
    range: string;
  }
</script>

<script lang="ts">
  import { parseRanges } from '../lib/ranges';
  import { sortable } from '../lib/sortable';
  import FileInfo from './FileInfo.svelte';
  import Icon from './Icon.svelte';

  let { entries = $bindable() }: { entries: Entry[] } = $props();
  let drag = $state.raw<{ from: number; to: number } | null>(null);

  function move(from: number, to: number) {
    const moved = entries[from];
    if (!moved) return;
    const next = entries.filter((_, index) => index !== from);
    next.splice(to > from ? to - 1 : to, 0, moved);
    entries = next;
  }

  function moveByKey(event: KeyboardEvent, index: number) {
    if (!event.altKey) return;
    if (event.key === 'ArrowUp' && index > 0) move(index, index - 1);
    else if (event.key === 'ArrowDown') move(index, index + 2);
    else return;
    event.preventDefault();
    const handle = event.currentTarget as HTMLElement;
    requestAnimationFrame(() => handle.focus());
  }

  const problem = ({ file, range }: Entry) => parseRanges(range, file.pages.length).error;
</script>

<ul
  {@attach sortable({ handle: '.handle', axis: 'y', hover: (next) => (drag = next), move })}
  aria-label="Files in merge order"
>
  {#each entries as entry, index (entry.file.id)}
    <li
      data-index={index}
      class={{
        dragged: drag?.from === index,
        before: drag?.to === index,
        after: drag?.to === index + 1 && index + 1 === entries.length,
      }}
    >
      <FileInfo file={entry.file}>
        {#snippet before()}
          <button
            class="icon-button handle"
            aria-label="Move {entry.file.name}. Use Alt and the arrow keys."
            title="Drag, or press Alt+Up and Alt+Down"
            onkeydown={(event) => moveByKey(event, index)}
          >
            <Icon name="dots-six-vertical" />
          </button>
        {/snippet}
        {#if !entry.file.problem}
          <input
            bind:value={entry.range}
            placeholder="All pages"
            aria-label="Pages from {entry.file.name}"
            aria-invalid={problem(entry) !== null}
            title="For example 1-5, 8"
            spellcheck="false"
          />
        {/if}
        <button
          class="icon-button"
          aria-label="Remove {entry.file.name}"
          title="Remove"
          onclick={() => (entries = entries.filter((other) => other !== entry))}
        >
          <Icon name="x" />
        </button>
      </FileInfo>
      {#if !entry.file.problem && problem(entry)}<p class="error">{problem(entry)}</p>{/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 8px;
  }

  li {
    position: relative;
    min-width: 0;
  }

  input {
    width: 130px;
    background: var(--surface);
    font-size: 14px;
  }

  .handle {
    cursor: grab;
    touch-action: none;
  }

  .error {
    margin: 6px 0 4px;
  }

  .dragged {
    opacity: 0.4;
  }

  .before::before,
  .after::after {
    content: '';
    position: absolute;
    left: 0;
    right: 0;
    top: -6px;
    height: 4px;
    border-radius: 2px;
    background: var(--icon);
  }

  .after::after {
    top: auto;
    bottom: -6px;
  }
</style>
