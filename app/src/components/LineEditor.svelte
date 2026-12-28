<script lang="ts">
  import { untrack } from 'svelte';
  import type { Anchor, Bounds } from '../lib/engine';
  import Icon from './Icon.svelte';

  interface Props {
    /** The line being edited, in points. */
    box: Bounds;
    scale: number;
    error: string;
    text: string;
    anchor: Anchor;
    preview: (text: string, anchor: Anchor) => void;
    apply: (text: string, anchor: Anchor) => void;
    cancel: () => void;
  }
  let { box, scale, error, text, anchor, preview, apply, cancel }: Props = $props();

  const PAUSE = 150;
  const SIDES: [Anchor, string, string][] = [
    ['left', 'Keep the left edge in place', 'text-align-left'],
    ['centre', 'Keep the middle in place', 'text-align-center'],
    ['right', 'Keep the right edge in place', 'text-align-right'],
  ];

  let value = $state(untrack(() => text));
  let side = $state(untrack(() => anchor));
  let form: HTMLFormElement | null = null;
  let waiting: ReturnType<typeof setTimeout> | undefined;
  let finished = false;

  function changed() {
    finished = false;
    clearTimeout(waiting);
    waiting = setTimeout(() => preview(value, side), PAUSE);
  }

  $effect(() => () => clearTimeout(waiting));

  function choose(next: Anchor) {
    side = next;
    changed();
  }

  function finish() {
    finished = true;
    clearTimeout(waiting);
    apply(value, side);
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    finish();
  }

  /** Clicking or tabbing elsewhere keeps the new text. A click causes both events. */
  function leave({ target }: Event) {
    if (finished || (target instanceof Node && form?.contains(target))) return;
    if (value === text && side === anchor) cancel();
    else finish();
  }

  function start(field: HTMLInputElement) {
    form = field.form;
    field.focus({ preventScroll: true });
    form?.scrollIntoView({ block: 'nearest' });
  }
</script>

<svelte:window
  onkeydown={(event) => event.key === 'Escape' && cancel()}
  onpointerdown={leave}
  onfocusin={leave}
/>

<form
  style:top="{box.bottom * scale + 8}px"
  style:--left="{box.left * scale}px"
  onsubmit={submit}
>
  <input
    aria-label="New text"
    aria-invalid={error !== ''}
    spellcheck="false"
    autocomplete="off"
    bind:value
    oninput={changed}
    {@attach start}
  />
  {#if error}
    <p class="error" role="alert">{error} Use other letters, or add a text box instead.</p>
  {/if}
  <div class="bar">
    <div class="sides" role="group" aria-label="When the width changes">
      {#each SIDES as [key, label, icon] (key)}
        <button
          type="button"
          class="icon-button"
          aria-pressed={side === key}
          aria-label={label}
          title={label}
          onclick={() => choose(key)}
        >
          <Icon name={icon} />
        </button>
      {/each}
    </div>
    <div class="sides">
      <button type="button" class="secondary" onclick={cancel}>Cancel</button>
      <button class="secondary apply">Apply</button>
    </div>
  </div>
</form>

<style>
  form {
    --width: min(440px, 100%);
    position: absolute;
    z-index: 1;
    left: min(var(--left), 100% - var(--width));
    width: var(--width);
    display: grid;
    gap: 10px;
    padding: 12px;
    background: var(--card);
    border: 1px solid var(--control);
    border-radius: 16px;
    box-shadow: var(--shadow);
  }

  .sides {
    display: flex;
    gap: 6px;
  }

  [aria-pressed='true'],
  [aria-pressed='true']:hover:enabled {
    background: var(--selected);
    color: var(--strong);
  }

  .apply {
    background: var(--primary);
    color: var(--on-primary);
  }

  .apply:hover:enabled {
    background: var(--primary-hover);
  }
</style>
