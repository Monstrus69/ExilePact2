// The theme both pages draw (`ui-design.md` § "Theme"): Exile by default, or
// Claude. The choice is one attribute, `data-theme` on the document element,
// which `../theme/exile.css` is scoped to.

import { THEMES, type Theme } from './ipc';

/** Marks the document with the view's theme; Exile until there is a view. */
export function applyTheme(root: HTMLElement, theme: Theme | undefined): void {
  root.dataset.theme = theme === 'claude' ? 'claude' : 'exile';
}

/** The theme a preview's query asks for (`theme=exile|claude`), or null for none or an unknown one. */
export function previewTheme(search: string): Theme | null {
  const theme = new URLSearchParams(search).get('theme');
  return THEMES.find((t) => t === theme) ?? null;
}
