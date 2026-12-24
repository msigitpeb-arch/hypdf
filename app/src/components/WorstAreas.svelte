<script lang="ts">
  import { areaUrl } from '../lib/engine';

  let { result, pages }: { result: number; pages: number[] } = $props();
</script>

<h3>Worst areas</h3>
<p class="hint">Check these before you send the file. Lowest quality first.</p>
{#each pages as page (page)}
  <div class="pair">
    {#each [['before', 'original'], ['after', 'result']] as const as [kind, label] (kind)}
      <figure>
        <img src={areaUrl(kind, result, page)} alt="Part of page {page + 1}, {label}" loading="lazy" />
        <figcaption>Page {page + 1}, {label}</figcaption>
      </figure>
    {/each}
  </div>
{/each}

<style>
  h3 {
    margin: 24px 0 4px;
  }

  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
    margin-top: 12px;
  }

  figure {
    margin: 0;
  }

  img {
    width: 100%;
    aspect-ratio: 2;
    object-fit: cover;
    display: block;
    border-radius: 8px;
    background: var(--raised);
  }

  figcaption {
    font-size: 12px;
    color: var(--muted);
    margin-top: 6px;
  }
</style>
