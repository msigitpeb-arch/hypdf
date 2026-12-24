import { askToDiscard, findUpdate, installUpdate } from './engine';
import { route } from './route.svelte';

const TRIED = 'update-tried';

/** Keeps the app current: finds, downloads and installs new versions. */
class Updates {
  /** The version that is downloaded and can be installed. */
  ready = $state<string | null>(null);
  error = $state('');
  #touched = false;
  #busy = false;

  /** Without internet nothing happens until the connection is back. */
  start() {
    const touch = () => (this.#touched = true);
    addEventListener('pointerdown', touch, { once: true });
    addEventListener('keydown', touch, { once: true });
    addEventListener('online', () => void this.#find());
    void this.#find();
  }

  async install() {
    this.error = '';
    if (route.tool !== null && !(await askToDiscard())) return;
    try {
      await installUpdate();
    } catch (error) {
      this.error = String(error);
    }
  }

  async #find() {
    if (this.#busy || this.ready) return;
    this.#busy = true;
    try {
      this.ready = await findUpdate();
      if (this.ready) await this.#installIfUnused(this.ready);
    } catch (error) {
      console.info('No update check:', error);
    } finally {
      this.#busy = false;
    }
  }

  /** Each version is tried once, so that a failing update cannot restart the app forever. */
  async #installIfUnused(version: string) {
    if (this.#touched || localStorage.getItem(TRIED) === version) return;
    localStorage.setItem(TRIED, version);
    await this.install();
  }
}

export const updates = new Updates();
