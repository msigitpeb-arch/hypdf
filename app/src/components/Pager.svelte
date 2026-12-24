<script lang="ts">
  import Icon from './Icon.svelte';

  let { page = $bindable(), count }: { page: number; count: number } = $props();

  function jump(event: Event) {
    const field = event.currentTarget as HTMLInputElement;
    const wanted = Math.round(Number(field.value));
    if (wanted >= 1 && wanted <= count) page = wanted - 1;
    field.value = String(page + 1);
  }
</script>

<div class="pager">
  <button class="icon-button" aria-label="Previous page" disabled={page === 0} onclick={() => page--}>
    <Icon name="caret-left" />
  </button>
  <label>Page <input inputmode="numeric" value={page + 1} onchange={jump} /></label>
  <span>of {count}</span>
  <button class="icon-button" aria-label="Next page" disabled={page + 1 >= count} onclick={() => page++}>
    <Icon name="caret-right" />
  </button>
</div>

<style>
  .pager {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 8px;
    margin-top: 16px;
    font-size: 14px;
    font-variant-numeric: tabular-nums;
  }

  input {
    width: 56px;
    padding: 5px 8px;
    text-align: center;
  }
</style>
