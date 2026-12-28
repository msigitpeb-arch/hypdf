<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';
  import icon from '../assets/icon.png';
  import { updates } from '../lib/updates.svelte';
  import Icon from './Icon.svelte';

  updates.start();

  const label = $derived.by(() => {
    if (updates.stage === 'downloading') return 'Downloading update';
    if (updates.stage === 'found') return `Update to ${updates.version?.version}`;
    return 'Restart to update';
  });
</script>

<header>
  <img src={icon} alt="" width="32" height="32" />
  <b>Hyper PDF</b>
  {#await getVersion() then version}<span class="hint">{version}</span>{/await}
  {#if updates.version}
    <button class="secondary" onclick={() => updates.show()}>
      <Icon name="download-simple" />{label}
    </button>
  {/if}
</header>

<style>
  header {
    height: 64px;
    position: sticky;
    top: 0;
    z-index: 2;
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 0 24px;
    background: var(--side);
    border-bottom: 1px solid var(--line);
  }

  b {
    color: var(--strong);
    font-family: var(--font-heading);
    font-weight: 600;
    font-size: 18px;
  }

  button {
    margin-left: auto;
  }
</style>
