const isMac = /Mac/.test(navigator.userAgent);

/** The key that starts shortcuts: Command on a Mac, Ctrl elsewhere. */
export const SHORTCUT = isMac ? '⌘' : 'Ctrl';
export const withShortcut = (event: KeyboardEvent) => event.ctrlKey || event.metaKey;
