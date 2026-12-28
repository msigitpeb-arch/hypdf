<script lang="ts">
  import { findTool, toolCategory, type ToolId } from '../lib/tools';
  import Icon from './Icon.svelte';

  let { toolId, size = 36 }: { toolId: ToolId; size?: number } = $props();

  const tool = $derived(findTool(toolId));
  const categoryId = $derived(toolCategory(toolId));
  const tile = $derived(categoryId === 'automate' ? 'var(--active)' : `var(--${categoryId})`);
  const ink = $derived(categoryId === 'automate' ? 'var(--on-active)' : 'var(--on-category)');
  const iconSize = $derived(size <= 24 ? 14 : 20);
  const radius = $derived(size <= 24 ? 6 : 10);
</script>

<span
  class="tile"
  style:width="{size}px"
  style:height="{size}px"
  style:border-radius="{radius}px"
  style:background={tile}
  style:color={ink}
  aria-hidden="true"
>
  <Icon name={tool.icon} size={iconSize} />
</span>

<style>
  .tile {
    flex: none;
    display: grid;
    place-items: center;
  }
</style>
