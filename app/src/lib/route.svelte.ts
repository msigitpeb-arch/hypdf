import type { CategoryId, ToolId } from './tools';

export type View = 'all' | CategoryId | 'workflows' | 'recent';

export const route = $state<{ tool: ToolId | null }>({ tool: null });
export const home = $state<{ view: View }>({ view: 'all' });

export function enter(tool: ToolId) {
  route.tool = tool;
  scrollTo(0, 0);
}

export function leave() {
  route.tool = null;
  scrollTo(0, 0);
}
