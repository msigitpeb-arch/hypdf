<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';
  import icon from '../assets/icon.png';
  import { updates } from '../lib/updates.svelte';
  import Icon from './Icon.svelte';

  updates.start();
</script>

<header>
  <img src={icon} alt="" width="32" height="32" />
  <b>Hyper PDF</b>
  {#await getVersion() then version}<span class="hint">{version}</span>{/await}
  {#if updates.ready}
    <div aria-live="polite">
      {#if updates.error}<span class="error">{updates.error}</span>{/if}
      <button class="secondary" title="Closes the app and opens the new version" onclick={() => updates.install()}>
        <Icon name="download-simple" />Update to {updates.ready}
      </button>
    </div>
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
    background: var(--page);
    border-bottom: 1px solid var(--line);
  }

  b {
    color: var(--strong);
    font-size: 18px;
  }

  div {
    margin-left: auto;
    display: flex;
    gap: 12px;
    align-items: center;
  }
</style>
