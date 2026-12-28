<script lang="ts">
  import Icon from './Icon.svelte';

  let { icon, title, text }: { icon: string; title: string; text: string } = $props();
</script>

<div class="top">
  <span class="disc" aria-hidden="true">
    <Icon name={icon} size={20} />
  </span>
  <div class="text">
    <b>{title}</b>
    <span>{text}</span>
  </div>
</div>

<style>
  .top {
    display: flex;
    align-items: start;
    gap: 14px;
  }

  .disc {
    width: 40px;
    height: 40px;
    border-radius: 999px;
    flex: none;
    display: grid;
    place-items: center;
    background: var(--lime-disc);
    color: var(--on-disc);
  }

  .text {
    display: grid;
    gap: 2px;
  }

  .text b {
    font-family: var(--font-heading);
    font-weight: 600;
    font-size: 18px;
    line-height: 24px;
    color: var(--strong);
  }

  .text span {
    font-size: 14px;
    color: var(--muted);
  }
</style>
