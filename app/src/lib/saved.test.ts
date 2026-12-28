import { afterEach, describe, expect, it } from 'vitest';
import { EXAMPLES, draft, isDraftUnsaved, openWorkflow, saved } from './saved.svelte';
import { newStep } from './workflow';

describe('isDraftUnsaved', () => {
  afterEach(() => {
    draft.name = '';
    draft.steps = [];
    saved.all = [];
  });

  it('is false when the draft has no steps', () => {
    expect(isDraftUnsaved()).toBe(false);
  });

  it('is false when the draft matches an example or a saved workflow', () => {
    openWorkflow(EXAMPLES[0]!);
    expect(isDraftUnsaved()).toBe(false);

    const custom = { name: 'Just split', steps: [{ kind: 'split' as const, size: 2 }] };
    saved.all = [custom];
    openWorkflow(custom);
    expect(isDraftUnsaved()).toBe(false);
  });

  it('is true when the draft has steps not matching any saved or example workflow', () => {
    draft.steps = [newStep({ kind: 'merge' })];
    expect(isDraftUnsaved()).toBe(true);
  });
});
