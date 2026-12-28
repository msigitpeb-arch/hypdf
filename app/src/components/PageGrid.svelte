<script lang="ts">
  import type { OpenedFile } from '../lib/engine';
  import { withShortcut } from '../lib/keys';
  import type { PageList } from '../lib/pages.svelte';
  import { sortable } from '../lib/sortable';
  import PageCard from './PageCard.svelte';

  interface Props {
    list: PageList;
    files: OpenedFile[];
    /** Whether pages can be moved, copied, rotated and deleted, or only selected. */
    editable?: boolean;
    /** Marks selected pages as going away. */
    removing?: boolean;
    /** Shows file names instead of page numbers. */
    named?: boolean;
  }
  let { list, files, editable = false, removing = false, named = false }: Props = $props();

  let drag = $state.raw<{ from: number; to: number } | null>(null);
  const DEFAULT_SIZE: [number, number] = [595, 842];
  const byId = $derived(new Map(files.map((file) => [file.id, file])));
  const dragged = $derived.by(() => {
    const item = drag && list.items[drag.from];
    return item ? list.affected(item.key) : null;
  });

  function drop(from: number, to: number) {
    const item = list.items[from];
    if (item) list.move(list.affected(item.key), to);
  }

  function shortcuts(event: KeyboardEvent) {
    const target = event.target as Element;
    if (target.matches('input:not([type=checkbox]), select') || target.closest('[inert]')) return;
    const key = event.key.toLowerCase();
    const focused = target.closest<HTMLElement>('[data-key]')?.dataset.key;
    const keys = focused === undefined ? list.selected : list.affected(Number(focused));
    if (withShortcut(event)) {
      if (key === 'a') list.selectAll();
      else if (!editable) return;
      else if (key === 'y' || (key === 'z' && event.shiftKey)) list.redo();
      else if (key === 'z') list.undo();
      else if (key === 'd') list.duplicate(keys);
      else return;
    } else if (key === 'escape') list.selectNone();
    else if (!editable) return;
    else if (key === 'delete') list.remove(keys);
    else if (key === 'r') list.rotate(keys, event.shiftKey ? 270 : 90);
    else if (event.altKey && (key === 'arrowleft' || key === 'arrowup')) list.shift(keys, -1);
    else if (event.altKey && (key === 'arrowright' || key === 'arrowdown')) list.shift(keys, 1);
    else return;
    event.preventDefault();
  }
</script>

<svelte:window onkeydown={shortcuts} />

<div
  class="pages"
  {@attach editable &&
    sortable({ handle: '.pick', axis: 'x', hover: (next) => (drag = next), move: drop })}
>
  {#each list.items as item, index (item.key)}
    <div
      data-index={index}
      data-key={item.key}
      class={{
        dragged: dragged?.has(item.key),
        before: drag?.to === index,
        after: drag?.to === index + 1 && index + 1 === list.items.length,
      }}
    >
      <PageCard
        {item}
        size={item.blank ?? byId.get(item.file)?.pages[item.page] ?? DEFAULT_SIZE}
        fileName={named || files.length > 1 ? byId.get(item.file)?.name : undefined}
        position={index + 1}
        selected={list.selected.has(item.key)}
        {removing}
        {named}
        list={editable ? list : null}
        select={(extend) => list.toggle(item.key, extend)}
      />
    </div>
  {/each}
</div>

<style>
  .pages {
    display: grid;
    grid-template-columns: repeat(auto-fill, 150px);
    gap: 24px 16px;
    justify-content: space-between;
    touch-action: pan-y;
  }

  .pages > div {
    position: relative;
    content-visibility: auto;
    contain-intrinsic-size: 150px 216px;
    overflow-clip-margin: 12px;
  }

  .dragged {
    opacity: 0.4;
  }

  .before::before,
  .after::after {
    content: '';
    position: absolute;
    top: 0;
    bottom: 0;
    left: -10px;
    width: 4px;
    border-radius: 2px;
    background: var(--focus);
  }

  .after::after {
    left: auto;
    right: -10px;
  }
</style>
