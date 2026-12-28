<script lang="ts">
  import type { Change } from '../lib/engine';
  import { describe } from '../lib/edits';
  import Icon from './Icon.svelte';

  interface Props {
    changes: Change[];
    show: (page: number) => void;
    remove: (change: Change) => void;
  }
  let { changes, show, remove }: Props = $props();
</script>

<ul aria-label="Changes">
  {#each changes as change (change)}
    <li>
      <button class="go" onclick={() => show(change.page)}>
        <span>{describe(change)}</span>
        <small>Page {change.page + 1}</small>
      </button>
      <button class="icon-button" aria-label="Remove: {describe(change)}" onclick={() => remove(change)}>
        <Icon name="x" size={16} />
      </button>
    </li>
  {/each}
</ul>

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    border: 1px solid var(--line);
    border-radius: 16px;
  }

  li {
    display: flex;
    align-items: center;
    padding-right: 6px;
  }

  li + li {
    border-top: 1px solid var(--line);
  }

  .go {
    flex: 1;
    min-width: 0;
    display: flex;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 12px;
    text-align: left;
    font-size: 14px;
  }

  .go:hover {
    color: var(--strong);
  }

  span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  small {
    flex: none;
    font-family: var(--font-mono);
    font-weight: 500;
    font-size: 12px;
    line-height: 21px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
</style>
