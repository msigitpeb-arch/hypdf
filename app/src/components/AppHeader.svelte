<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';
  import icon from '../assets/icon.png';
  import UpdateButton from './UpdateButton.svelte';
</script>

<header>
  <img src={icon} alt="" width="32" height="32" />
  <b>Hyper PDF</b>
  {#await getVersion() then version}<span class="hint">{version}</span>{/await}
  <div class="actions">
    <UpdateButton />
  </div>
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

  .actions {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 12px;
  }
</style>
