<script lang="ts">
  import { tick } from 'svelte';
  import AddFiles from '../components/AddFiles.svelte';
  import ChangeList from '../components/ChangeList.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import Icon from '../components/Icon.svelte';
  import Pager from '../components/Pager.svelte';
  import SignPage from '../components/SignPage.svelte';
  import SignatureMaker from '../components/SignatureMaker.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import UndoButtons from '../components/UndoButtons.svelte';
  import Workspace from '../components/Workspace.svelte';
  import { commit, EMPTY, type History } from '../lib/edits';
  import { askToDiscard, chooseTarget, edit, type Change, type OpenedFile } from '../lib/engine';
  import { baseName, plural } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { firstArea, onEveryPage, type Placed, type Signature } from '../lib/sign';
  import { findTool } from '../lib/tools';

  const job = new Job();
  let file = $state.raw<OpenedFile | null>(null);
  let page = $state(0);
  let history = $state.raw<History>(EMPTY);
  let signatures = $state.raw<Signature[]>([]);
  let making = $state(true);
  let selected = $state.raw<Change | null>(null);

  const placed = $derived(history.now.filter((change) => change.kind === 'picture'));
  const current = $derived(placed.find((change) => change === selected));
  const elsewhere = $derived(
    current && file ? onEveryPage(current, placed, file.pages) : [],
  );
  const update = (next: Change[]) => (history = commit(history, next));

  function add([added]: OpenedFile[]) {
    file = added ?? null;
    page = 0;
    history = EMPTY;
  }

  async function place({ picture, ratio }: Signature) {
    const size = file?.pages[page];
    if (!size) return;
    const change: Placed = { kind: 'picture', page, picture, area: firstArea(ratio, size) };
    update([...placed, change]);
    selected = change;
    await tick();
    // Also scrolls to it, and lets the keyboard move it at once.
    document.querySelector<HTMLElement>('.placed.selected button')?.focus();
  }

  function made(signature: Signature) {
    signatures = [...signatures, signature];
    making = false;
    void place(signature);
  }

  const save = () => {
    if (!file) return;
    const source = file;
    return job.run(
      () => chooseTarget(`${baseName(source.name)} signed`),
      (path) => edit(source.id, placed, path),
    );
  };
</script>

<ToolPage
  tool={findTool('sign')}
  {job}
  wide={file !== null}
  note="{plural(placed.length, 'signature')} added. The original stays as it is."
  restart={() => (file = null)}
  mayLeave={async () => placed.length === 0 || askToDiscard()}
  action={file ? action : undefined}
>
  {#if file}
    <Workspace {options}>
      <SignPage
        file={file.id}
        {page}
        size={file.pages[page] ?? [595, 842]}
        {placed}
        {signatures}
        bind:selected
        {update}
      />
      <Pager bind:page count={file.pages.length} />
    </Workspace>
  {:else}
    <AddFiles {add} />
  {/if}
</ToolPage>

{#snippet options()}
  {#if file}<FileInfo {file} />{/if}
  {#if making}
    <SignatureMaker {made} cancel={signatures.length > 0 ? () => (making = false) : undefined} />
  {:else}
    <p class="hint">Click a signature to add it to this page.</p>
    <div class="signatures">
      {#each signatures as signature, index (signature.picture)}
        <button aria-label="Add signature {index + 1} to this page" onclick={() => place(signature)}>
          <img src={signature.url} alt="" />
        </button>
      {/each}
      <button class="new" onclick={() => (making = true)}><Icon name="plus" />New</button>
    </div>
    {#if elsewhere.length > 0}
      <button class="secondary" onclick={() => update([...placed, ...elsewhere])}>
        <Icon name="copy" />Copy to {elsewhere.length === 1 ? '1 other page' : `${elsewhere.length} other pages`}
      </button>
    {/if}
  {/if}
  <UndoButtons bind:history disabled={job.running || job.report !== null} />
  {#if placed.length > 0}
    <ChangeList
      changes={placed}
      show={(target) => (page = target)}
      remove={(change) => update(placed.filter((other) => other !== change))}
    />
  {/if}
{/snippet}

{#snippet action()}
  <div class="bar">
    <span class="hint">{placed.length > 0 ? plural(placed.length, 'signature') : 'No signature yet'}</span>
    <button class="primary" disabled={placed.length === 0} onclick={save}>Save signed PDF</button>
  </div>
{/snippet}

<style>
  .signatures {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .signatures button {
    height: 72px;
    padding: 8px;
    border-radius: 12px;
    background: var(--paper);
    border: 2px solid transparent;
    box-shadow: 0 0 0 1px var(--line);
  }

  .signatures button:hover {
    border-color: var(--focus);
  }

  .signatures .new {
    display: flex;
    gap: 8px;
    align-items: center;
    justify-content: center;
    background: none;
    border: 2px dashed var(--control);
    box-shadow: none;
    font-size: 14px;
    font-weight: 500;
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
</style>
