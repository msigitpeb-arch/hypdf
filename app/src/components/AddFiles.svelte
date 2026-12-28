<script lang="ts">
  import { onMount } from 'svelte';
  import { chooseFiles, onDrop, openFiles, type OpenedFile } from '../lib/engine';
  import { takeHandedOff } from '../lib/handoff.svelte';
  import Icon from './Icon.svelte';

  interface Props {
    multiple?: boolean;
    /** JPG and PNG instead of PDF. */
    images?: boolean;
    /** Only PDFs that need a password. */
    locked?: boolean;
    /** A small button instead of the large drop area. Dropping works anywhere either way. */
    compact?: boolean;
    disabled?: boolean;
    add: (files: OpenedFile[]) => void;
  }
  let {
    multiple = false,
    images = false,
    locked = false,
    compact = false,
    disabled = false,
    add,
  }: Props = $props();

  const REASONS = {
    locked: 'is locked. Remove its password with Unlock PDF, then add it again.',
    unreadable: 'is damaged or not a PDF.',
  };

  function refusal({ name, problem }: OpenedFile): string {
    if (locked && problem === 'locked') return '';
    if (locked && !problem) return `${name} opens without a password already.`;
    return problem ? `${name} ${REASONS[problem]}` : '';
  }

  let over = $state(false);
  let loading = $state(false);
  let error = $state('');

  const handedOff = takeHandedOff();

  function accept(files: OpenedFile[]) {
    if (files.length === 0) return;
    if (!multiple && files.length > 1) {
      error = 'This tool works on one file at a time.';
      return;
    }
    if (!multiple) error = files.map(refusal).join('');
    if (!error) add(files);
  }

  onMount(() => {
    if (handedOff.length > 0 && !disabled) accept(handedOff);
  });

  async function load(paths: string[]) {
    if (paths.length === 0 || loading || disabled) return;
    error = '';
    if (!multiple && paths.length > 1) {
      error = 'This tool works on one file at a time.';
      return;
    }
    loading = true;
    try {
      accept(await openFiles(paths, images));
    } catch (reason) {
      error = String(reason);
    } finally {
      loading = false;
    }
  }

  const choose = async () => load(await chooseFiles(multiple, images));

  $effect(() => {
    const listening = onDrop((state) => (over = state === 'over'), (paths) => void load(paths));
    return () => void listening.then((stop) => stop());
  });
</script>

<div class="add">
  {#if compact}
    <button class={['secondary', { over }]} disabled={loading || disabled} onclick={choose}>
      <Icon name="plus" />{loading ? 'Opening' : images ? 'Add images' : 'Add files'}
    </button>
  {:else}
    <button class={['drop', { over }]} disabled={loading} onclick={choose}>
      <Icon name="upload-simple" size={36} />
      <b>{loading ? 'Opening' : `Click to select ${images ? 'images' : multiple ? 'files' : 'a file'} or drag and drop`}</b>
      <small>Files stay on this computer.</small>
    </button>
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
</div>

<style>
  .add {
    display: grid;
    gap: 12px;
  }

  .drop {
    width: 100%;
    height: 256px;
    border: 2px dashed var(--control);
    border-radius: 16px;
    background: var(--row);
    color: var(--muted);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    transition:
      background 150ms,
      border-color 150ms;
  }

  .drop:hover:enabled,
  .over {
    border-color: var(--focus);
    background: var(--selected);
  }

  b {
    color: var(--strong);
    font-weight: 600;
    margin-top: 8px;
  }

  small {
    font-size: 12px;
  }
</style>
