import { invoke } from '@tauri-apps/api/core';
import { ask } from '@tauri-apps/plugin-dialog';
import type { ToolId } from './tools';

export interface RecentEntry {
  id: number;
  tool: ToolId;
  time: number;
  path: string;
  files: number;
  size: number;
  sources: number;
  sourceSize: number;
  pages: number;
  images: number;
  packed: number;
}

export interface RecentFile extends RecentEntry {
  missing: boolean;
  name: string;
}

export const rememberRecent = (tool: ToolId) => invoke<void>('remember', { tool });
export const listRecent = () => invoke<RecentFile[]>('recent_files');
export const openRecent = (id: number, inFolder: boolean) =>
  invoke<void>('open_recent', { id, inFolder });
export const findRecent = (id: number) => invoke<boolean>('find_recent', { id });
export const forgetRecent = (id: number) => invoke<void>('forget_recent', { id });
export const clearRecent = () => invoke<void>('clear_recent');

export const askToClearRecent = () =>
  ask('Your files stay where they are.', {
    title: 'Clear the list?',
    kind: 'warning',
    okLabel: 'Clear List',
    cancelLabel: 'Cancel',
  });
