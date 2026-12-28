import { KINDS, newStep, type Settings, type Step } from './workflow';

export interface Saved {
  name: string;
  steps: Settings[];
}

/** The workflow on screen. It survives going back to the tools. */
export const draft = $state<{ name: string; steps: Step[] }>({ name: '', steps: [] });

export function openWorkflow(workflow: Saved) {
  draft.steps = workflow.steps.map(newStep);
  draft.name = workflow.name;
}

export function isDraftUnsaved(): boolean {
  if (draft.steps.length === 0) return false;
  const current = JSON.stringify(draft.steps.map(({ key: _, ...rest }) => rest));
  return ![...saved.all, ...EXAMPLES].some((workflow) => JSON.stringify(workflow.steps) === current);
}

const STORE = 'workflows';

export const EXAMPLES: Saved[] = [
  {
    name: 'Merge, compress to 10 MB, zip',
    steps: [
      { kind: 'merge' },
      { kind: 'compress', mode: 'target', amount: 10, unit: 'MB' },
      { kind: 'zip' },
    ],
  },
  {
    name: 'Split into single pages, zip',
    steps: [{ kind: 'split', size: 1 }, { kind: 'zip' }],
  },
  {
    name: 'Compress every file without changes',
    steps: [{ kind: 'compress', mode: 'lossless', amount: 10, unit: 'MB' }],
  },
];

/** Drops anything this version does not know, and fills in settings that are missing. */
export function readSaved(text: string | null): Saved[] {
  let found: unknown;
  try {
    found = JSON.parse(text ?? '[]');
  } catch {
    return [];
  }
  if (!Array.isArray(found)) return [];
  return found.flatMap(({ name, steps }: Partial<Saved>) => {
    if (typeof name !== 'string' || !Array.isArray(steps)) return [];
    const known = steps.filter((step) => step && Object.hasOwn(KINDS, step.kind));
    return [{ name, steps: known.map((step) => ({ ...KINDS[step.kind].start, ...step }) as Settings) }];
  });
}

/** Workflows the user saved on this computer. */
class SavedWorkflows {
  all = $state.raw<Saved[]>(readSaved(globalThis.localStorage?.getItem(STORE) ?? null));

  /** Replaces a workflow with the same name. */
  save(workflow: Saved) {
    this.#store([...this.all.filter(({ name }) => name !== workflow.name), workflow]);
  }

  remove(name: string) {
    this.#store(this.all.filter((workflow) => workflow.name !== name));
  }

  #store(all: Saved[]) {
    this.all = all;
    localStorage.setItem(STORE, JSON.stringify(all));
  }
}

export const saved = new SavedWorkflows();
