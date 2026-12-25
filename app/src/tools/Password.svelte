<script lang="ts">
  import AddFiles from '../components/AddFiles.svelte';
  import FileInfo from '../components/FileInfo.svelte';
  import ToolPage from '../components/ToolPage.svelte';
  import { checkPassword, chooseTarget, protect, unlock, type OpenedFile } from '../lib/engine';
  import { baseName } from '../lib/format';
  import { Job } from '../lib/job.svelte';
  import { passwordProblem } from '../lib/password';
  import { findTool } from '../lib/tools';

  let { mode }: { mode: 'protect' | 'unlock' } = $props();

  const NOTES = {
    protect: 'It opens only with your password. Keep the password somewhere safe.',
    unlock: 'It opens without a password.',
  };

  const job = new Job();
  let file = $state.raw<OpenedFile | null>(null);
  let password = $state('');
  let repeated = $state('');
  let visible = $state(false);

  const type = $derived(visible ? 'text' : 'password');
  const problem = $derived(mode === 'protect' ? passwordProblem(password, repeated) : '');
  const ready = $derived(password !== '' && problem === '' && (mode === 'unlock' || repeated === password));

  function open(added: OpenedFile | null) {
    file = added;
    password = '';
    repeated = '';
    visible = false;
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (!file || !ready || job.running) return;
    const { id, name } = file;
    const typed = password;
    if (mode === 'protect') {
      return job.run(
        () => chooseTarget(`${baseName(name)} protected`),
        (path) => protect(id, typed, path),
      );
    }
    const choose = async () => {
      await checkPassword(id, typed);
      return chooseTarget(`${baseName(name)} unlocked`);
    };
    return job.run(choose, (path) => unlock(id, typed, path));
  }
</script>

<ToolPage
  tool={findTool(mode)}
  {job}
  note={NOTES[mode]}
  restart={() => open(null)}
  action={file ? action : undefined}
>
  {#if file}
    <FileInfo {file} unlocking={mode === 'unlock'} />
    <form id="password" class="stack" onsubmit={save}>
      <label class="field">
        {mode === 'protect' ? 'New password' : 'Password'}
        <input {type} autocomplete="off" spellcheck="false" bind:value={password} />
      </label>
      {#if mode === 'protect'}
        <label class="field">
          Repeat the password
          <input
            {type}
            autocomplete="off"
            spellcheck="false"
            aria-invalid={repeated !== '' && repeated !== password}
            bind:value={repeated}
          />
        </label>
      {/if}
      <label class="check">
        <input type="checkbox" bind:checked={visible} />Show password
      </label>
      {#if problem}<p class="error" role="alert">{problem}</p>{/if}
      <p class="hint">
        {#if mode === 'protect'}
          Write the password down. Nobody can open the copy without it, and it cannot be recovered.
        {:else}
          You need the password. Hyper PDF does not guess or break passwords.
        {/if}
      </p>
    </form>
  {:else}
    <AddFiles locked={mode === 'unlock'} add={([added]) => open(added ?? null)} />
  {/if}
</ToolPage>

{#snippet action()}
  <button class="primary" type="submit" form="password" disabled={!ready}>
    {mode === 'protect' ? 'Protect PDF' : 'Unlock PDF'}
  </button>
{/snippet}

<style>
  /* Edge draws its own eye, which would repeat "Show password". */
  input::-ms-reveal {
    display: none;
  }
</style>
