<script lang="ts">
  import type { PageItem, PageList } from '../lib/pages.svelte';
  import { baseName } from '../lib/format';
  import Icon from './Icon.svelte';
  import PageThumb from './PageThumb.svelte';

  interface Props {
    item: PageItem;
    size: [number, number];
    fileName?: string;
    position: number;
    selected: boolean;
    removing: boolean;
    named: boolean;
    /** The list to change with the buttons on the page, or null to only select. */
    list: PageList | null;
    select: (extend: boolean) => void;
  }
  let { item, size, fileName, position, selected, removing, named, list, select }: Props = $props();

  const only = $derived(new Set([item.key]));
  const label = $derived.by(() => {
    if (item.blank) return 'empty page';
    if (!fileName) return `page ${item.page + 1}`;
    return named ? fileName : `page ${item.page + 1} of ${fileName}`;
  });
  const caption = $derived.by(() => {
    if (item.blank) return 'Empty';
    if (!fileName) return `${item.page + 1}`;
    return named ? fileName : `${item.page + 1}, ${baseName(fileName)}`;
  });
</script>

<div class={['card', { selected, removing: selected && removing }]}>
  <button
    class="pick"
    aria-pressed={selected}
    aria-label={`Position ${position}, ${label}${item.cut && position > 1 ? ', starts a new file' : ''}`}
    title={fileName}
    onclick={(event) => select(event.shiftKey)}
  >
    <PageThumb file={item.file} page={item.page} rotate={item.rotate} empty={item.blank !== undefined} {size} />
    <span class="number">{caption}</span>
  </button>
  {#if item.cut && position > 1}
    <span class="cut"><Icon name="scissors" size={12} />New file</span>
  {/if}
  {#if selected}
    <span class="tick"><Icon name={removing ? 'x' : 'check'} size={14} /></span>
  {/if}
  {#if list}
    <div class="tools">
      <button aria-label="Duplicate {label}" title="Duplicate" onclick={() => list.duplicate(only)}>
        <Icon name="copy" size={16} />
      </button>
      <button aria-label="Rotate {label}" title="Rotate" onclick={() => list.rotate(only)}>
        <Icon name="arrow-clockwise" size={16} />
      </button>
      <button aria-label="Delete {label}" title="Delete" onclick={() => list.remove(only)}>
        <Icon name="trash" size={16} />
      </button>
    </div>
  {/if}
</div>

<style>
  .card {
    position: relative;
    border: 2px solid var(--line);
    border-radius: 8px;
    background: var(--raised);
    transition: border-color 150ms;
  }

  .card:hover,
  .card:focus-within,
  .selected {
    border-color: var(--focus);
  }

  .selected {
    background: var(--selected);
  }

  .card.removing {
    border-color: var(--danger);
    background: var(--raised);
  }

  .removing :global(img) {
    opacity: 0.35;
  }

  .pick {
    display: block;
    width: 100%;
    padding: 10px 10px 6px;
    border-radius: 6px;
  }

  .number {
    display: block;
    margin-top: 8px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-weight: 500;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }

  .tick {
    position: absolute;
    top: -8px;
    left: -8px;
    width: 24px;
    height: 24px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--active);
    color: var(--on-active);
  }

  .cut {
    position: absolute;
    top: -10px;
    right: -2px;
    display: flex;
    gap: 4px;
    align-items: center;
    padding: 1px 8px;
    border-radius: 8px;
    background: var(--strong);
    color: var(--page);
    font-size: 12px;
    font-weight: 500;
  }

  .removing .tick {
    background: var(--danger-fill);
    color: var(--on-danger-fill);
  }

  .tools {
    position: absolute;
    bottom: 40px;
    left: 0;
    right: 0;
    display: flex;
    justify-content: center;
    gap: 6px;
    opacity: 0;
    pointer-events: none;
    transition: opacity 150ms;
  }

  .card:hover .tools,
  .card:focus-within .tools {
    opacity: 1;
    pointer-events: auto;
  }

  .tools button {
    width: 32px;
    height: 32px;
    padding: 0;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: var(--raised);
    color: var(--strong);
  }

  .tools button:hover {
    background: var(--active);
    color: var(--on-active);
  }
</style>
