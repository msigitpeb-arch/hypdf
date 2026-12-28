<script lang="ts">
  /** Without a share in percent the bar moves back and forth. */
  let { label, share }: { label: string; share: number | null } = $props();
</script>

<div
  class="track"
  role="progressbar"
  aria-label={label}
  aria-valuenow={share === null ? undefined : Math.round(share)}
>
  <div class={{ unknown: share === null }} style:width={share === null ? undefined : `${share}%`}></div>
</div>

<style>
  .track {
    height: 6px;
    border-radius: 3px;
    background: var(--raised);
    overflow: hidden;
  }

  .track div {
    height: 100%;
    border-radius: 3px;
    background: var(--focus);
    transition: width 150ms;
  }

  .unknown {
    width: 30%;
    animation: slide 1.4s ease-in-out infinite alternate;
  }

  @keyframes slide {
    to {
      transform: translateX(233%);
    }
  }
</style>
