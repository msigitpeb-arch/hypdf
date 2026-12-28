import {
  askToClearRecent,
  clearRecent,
  findRecent,
  forgetRecent,
  listRecent,
  openRecent,
  rememberRecent,
  type RecentFile,
} from './history-engine';
import type { ToolId } from './tools';

class HistoryStore {
  items = $state.raw<RecentFile[]>([]);
  error = $state('');
  loaded = $state(false);
  private loadFailed = false;

  async load() {
    try {
      this.items = await listRecent();
      this.loaded = true;
      if (this.loadFailed) {
        this.error = '';
        this.loadFailed = false;
      }
    } catch (error) {
      this.error = String(error);
      this.loadFailed = true;
    }
  }

  async remember(tool: ToolId) {
    await rememberRecent(tool);
    await this.load();
  }

  private async run(work: () => Promise<boolean>, reloadOnError = false): Promise<boolean> {
    this.error = '';
    this.loadFailed = false;
    try {
      return await work();
    } catch (error) {
      this.error = String(error);
      this.loadFailed = false;
      if (reloadOnError) await this.load();
      return false;
    }
  }

  open(id: number, inFolder = false): Promise<boolean> {
    return this.run(async () => {
      await openRecent(id, inFolder);
      return true;
    }, true);
  }

  find(id: number): Promise<boolean> {
    return this.run(async () => {
      if (!(await findRecent(id))) return false;
      await this.load();
      return true;
    });
  }

  forget(id: number): Promise<boolean> {
    return this.run(async () => {
      await forgetRecent(id);
      await this.load();
      return true;
    });
  }

  clear(): Promise<boolean> {
    return this.run(async () => {
      if (!(await askToClearRecent())) return false;
      await clearRecent();
      await this.load();
      return true;
    });
  }
}

export const history = new HistoryStore();
