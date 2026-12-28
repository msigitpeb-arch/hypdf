<script lang="ts">
  import { tick } from 'svelte';
  import { textLines, type Anchor, type Change, type TextLine } from '../lib/engine';
  import { boundsOf, isEditOf } from '../lib/edits';
  import LineEditor from './LineEditor.svelte';

  interface Props {
    file: number;
    page: number;
    /** Pixels per point. */
    scale: number;
    changes: Change[];
    error: string;
    draft: (change: Change | null) => Promise<boolean>;
    add: (change: Change) => Promise<boolean>;
    commit: (changes: Change[]) => void;
  }
  let { file, page, scale, changes, error, draft, add, commit }: Props = $props();

  let lines = $state.raw<TextLine[] | null>(null);
  const boxes = $derived((lines ?? []).map((line) => boundsOf(line.corners)));
  let problem = $state('');
  let open = $state<number | null>(null);
  const opened = $derived(open === null ? null : (lines?.[open] ?? null));
  const edits = $derived(
    new Map(
      changes.flatMap((change) =>
        change.kind === 'text' && change.page === page ? [[change.line, change] as const] : [],
      ),
    ),
  );

  $effect(() => {
    let current = true;
    lines = null;
    open = null;
    problem = '';
    textLines(file, page).then(
      (found) => current && (lines = found),
      (reason: unknown) => current && (problem = String(reason)),
    );
    return () => (current = false);
  });

  async function close() {
    const button = document.getElementById(`line-${open}`);
    open = null;
    await tick();
    // Not if a click has already moved the focus.
    if (document.activeElement === document.body) button?.focus({ preventScroll: true });
  }

  async function apply(line: number, text: string, anchor: Anchor) {
    if (text === lines?.[line]?.text) {
      commit(changes.filter((change) => !isEditOf(change, page, line)));
      await close();
    } else if (await add({ kind: 'text', page, line, text, anchor })) {
      await close();
    }
  }

  function cancel() {
    void draft(null);
    void close();
  }
</script>

{#each lines ?? [] as line, number (number)}
  <button
    id="line-{number}"
    class={{ edited: edits.has(number), open: open === number }}
    aria-label="Edit: {edits.get(number)?.text ?? line.text}"
    style:left="{boxes[number]!.left * scale}px"
    style:top="{boxes[number]!.top * scale}px"
    style:width="{(boxes[number]!.right - boxes[number]!.left) * scale}px"
    style:height="{(boxes[number]!.bottom - boxes[number]!.top) * scale}px"
    disabled={open !== null}
    onclick={() => (open = number)}
  ></button>
{/each}
{#if open !== null && opened}
  <LineEditor
    box={boundsOf(opened.corners)}
    {scale}
    {error}
    text={edits.get(open)?.text ?? opened.text}
    anchor={edits.get(open)?.anchor ?? 'left'}
    preview={(text, anchor) => open !== null && draft({ kind: 'text', page, line: open, text, anchor })}
    apply={(text, anchor) => open !== null && apply(open, text, anchor)}
    {cancel}
  />
{/if}
{#if problem}
  <p class="note error" role="alert">{problem}</p>
{:else if lines?.length === 0}
  <p class="note">No editable text on this page. Scans and drawn letters are pictures.</p>
{/if}

<style>
  button {
    position: absolute;
    padding: 0;
    border-radius: 2px;
  }

  button:disabled {
    opacity: 1;
  }

  button:hover:enabled,
  .open {
    background: color-mix(in srgb, var(--mark) 15%, transparent);
    box-shadow: 0 0 0 2px var(--mark);
  }

  .edited {
    box-shadow: 0 2px 0 var(--mark);
  }

  .note {
    position: absolute;
    inset: 16px 16px auto;
    margin: auto;
    width: fit-content;
    padding: 10px 16px;
    border-radius: 12px;
    background: var(--card);
    font-size: 14px;
  }
</style>
