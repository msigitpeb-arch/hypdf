import { setTheme, type Theme } from './engine';

declare global {
  interface Window {
    __THEME__?: Theme | null;
  }
}

export function resolveTheme(saved: Theme | null | undefined, systemDark: boolean): Theme {
  return saved ?? (systemDark ? 'dark' : 'light');
}

let hasChoice = false;
let initial: Theme = 'light';

if (typeof window !== 'undefined') {
  hasChoice = window.__THEME__ === 'light' || window.__THEME__ === 'dark';
  const media = window.matchMedia('(prefers-color-scheme: dark)');
  initial = resolveTheme(window.__THEME__, media.matches);
  document.documentElement.dataset.theme = initial;

  media.addEventListener('change', (event) => {
    if (hasChoice) return;
    current = event.matches ? 'dark' : 'light';
    document.documentElement.dataset.theme = current;
  });
}

let current = $state<Theme>(initial);

export const theme = {
  get current() {
    return current;
  },
  choose(next: Theme) {
    hasChoice = true;
    current = next;
    if (typeof document !== 'undefined') {
      document.documentElement.dataset.theme = next;
    }
    void setTheme(next).catch(() => {});
  },
};
