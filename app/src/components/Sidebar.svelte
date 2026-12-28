<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';
  import icon from '../assets/icon.png';
  import { SHORTCUT, withShortcut } from '../lib/keys';
  import { openFromHome } from '../lib/quickdrop.svelte';
  import { home, type View } from '../lib/route.svelte';
  import { CATEGORIES, TOOLS, type Tool } from '../lib/tools';
  import Icon from './Icon.svelte';
  import RecentShortcuts from './RecentShortcuts.svelte';
  import SearchField from './SearchField.svelte';
  import ThemeSwitch from './ThemeSwitch.svelte';
  import UpdateButton from './UpdateButton.svelte';

  let { query = $bindable(), firstMatch }: { query: string; firstMatch?: Tool } = $props();
  let search = $state<SearchField>();

  const total = TOOLS.size;
  const navItems: { view: View; label: string; count?: number }[] = [
    { view: 'all', label: 'All Tools', count: total },
    ...CATEGORIES.map(({ id, name, tools }) => ({ view: id, label: name, count: tools.length })),
    { view: 'workflows', label: 'Saved Workflows' },
  ];

  function shortcuts(event: KeyboardEvent) {
    if (withShortcut(event) && event.key.toLowerCase() === 'k') {
      event.preventDefault();
      search?.select();
    }
  }

  function searchKey(event: KeyboardEvent) {
    if (event.key === 'Enter' && query.trim() && firstMatch) openFromHome(firstMatch.id);
  }

  function selectView(view: View) {
    home.view = view;
    query = '';
    scrollTo(0, 0);
  }

  const isCurrent = (view: View) => !query.trim() && home.view === view;
</script>

<svelte:window onkeydown={shortcuts} />

<aside>
  <div class="brand">
    <img src={icon} alt="" width="36" height="36" />
    <div>
      <b>Hyper PDF</b>
      {#await getVersion() then version}<span>Version {version}</span>{/await}
    </div>
  </div>

  <SearchField bind:this={search} bind:value={query} label="Search tools" onkeydown={searchKey}>
    {#snippet trailing()}
      <kbd>{query ? 'Esc' : `${SHORTCUT} K`}</kbd>
    {/snippet}
  </SearchField>

  <nav aria-label="Tools">
    {#each navItems as item (item.view)}
      <button
        type="button"
        class={{ active: isCurrent(item.view) }}
        aria-current={isCurrent(item.view) ? 'page' : undefined}
        onclick={() => selectView(item.view)}
      >
        <span class="label">{item.label}</span>
        {#if item.count !== undefined}
          <span class="count">{item.count}</span>
        {/if}
      </button>
    {/each}

    <hr class="divider" />
    <button
      type="button"
      class={{ active: isCurrent('recent') }}
      aria-current={isCurrent('recent') ? 'page' : undefined}
      onclick={() => selectView('recent')}
    >
      <span class="label">Recent Files</span>
    </button>
    <RecentShortcuts onOpenRecent={() => selectView('recent')} />
  </nav>

  <div class="bottom">
    <UpdateButton full />
    <p class="privacy">
      <Icon name="shield-check" size={16} />
      <span>Files stay on this computer</span>
    </p>
    <ThemeSwitch />
  </div>
</aside>

<style>
  aside {
    position: sticky;
    top: 0;
    height: 100dvh;
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 20px 16px;
    background: var(--side);
    border-right: 1px solid var(--line);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .brand div {
    display: grid;
  }

  .brand b {
    color: var(--strong);
    font-family: var(--font-heading);
    font-weight: 600;
    font-size: 16px;
    line-height: 20px;
  }

  .brand span {
    font-size: 12px;
    color: var(--muted);
  }

  kbd {
    position: absolute;
    right: 8px;
    top: 50%;
    transform: translateY(-50%);
    font-family: var(--font-mono);
    font-weight: 500;
    font-size: 11px;
    line-height: 16px;
    padding: 2px 6px;
    border-radius: 6px;
    background: var(--raised);
    color: var(--muted);
    pointer-events: none;
  }

  nav {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0 -4px;
    padding: 0 4px;
  }

  nav button {
    width: 100%;
    height: 38px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 0 14px;
    border-radius: 999px;
    font-size: 14px;
    color: var(--text);
    text-align: left;
    transition: background-color 150ms, color 150ms;
  }

  nav button:hover:not(.active) {
    background: var(--row);
    color: var(--strong);
  }

  nav button:active:not(.active) {
    background: var(--raised);
  }

  nav button.active {
    background: var(--nav);
    color: var(--on-nav);
    font-weight: 500;
  }

  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .count {
    font-family: var(--font-mono);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    color: var(--muted);
  }

  nav button.active .count {
    color: var(--nav-count);
  }

  .divider {
    width: 100%;
    border: 0;
    border-top: 1px solid var(--line);
    margin: 8px 0;
  }

  .bottom {
    display: grid;
    gap: 10px;
  }

  .privacy {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--muted);
  }
</style>
