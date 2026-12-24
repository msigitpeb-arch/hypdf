import type { ToolId } from './tools';

export const route = $state<{ tool: ToolId | null }>({ tool: null });

export function enter(tool: ToolId) {
  route.tool = tool;
  scrollTo(0, 0);
}

export function leave() {
  route.tool = null;
  scrollTo(0, 0);
}
