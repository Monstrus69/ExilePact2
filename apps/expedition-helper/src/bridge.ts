// The one door between a page and the Rust app. Rust decides, the page
// renders: the app pushes a fresh `View` on `eh:view` to both windows after
// every change; the page sends a command and waits for the next one, never
// patching its copy.
//
// Outside Tauri (`npm run dev`), `previewBridge` renders one of the view
// fixtures under `fixtures/views/`, chosen by the query:
//
//   http://127.0.0.1:1423/?state=highest-known
//   http://127.0.0.1:1423/labels.html?state=highest-known&theme=claude
//
// The main window shows `window-<state>`, the labels `labels-<state>`, and
// `theme` overrides the fixture's own. A state of the section *Updates*
// (`updates.ts`) is drawn over `window-prices-off`, a first start. Commands are
// logged, not acted on. The fixtures are reached only behind
// `import.meta.env.DEV`, which is false in `vite build`, so the release bundle
// carries none of them.

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { type SettingsPatch, type View, viewProblems } from './ipc';
import { previewTheme } from './theme';

export const VIEW_EVENT = 'eh:view';

export interface Bridge {
  /** `tauri` inside the app, `preview` in a browser over the dev server. */
  readonly kind: 'tauri' | 'preview';
  /** Delivers the view now and after every change; resolves to an unsubscribe. */
  start(onView: (view: View) => void): Promise<() => void>;
  /** Changes settings; the next view shows them. False when the app refused, which is logged. */
  update(patch: SettingsPatch): Promise<boolean>;
}

function checked(what: string, view: View): View {
  const problems = viewProblems(view);
  if (problems.length > 0) console.warn(`expedition-helper: ${what} differs from the IPC types`, problems);
  return view;
}

/** How often, and for how long, the first question is asked again while the app is not ready. */
export interface RetryTiming {
  /** Milliseconds between tries. */
  every: number;
  /** Milliseconds after the first try at which the last rejection is passed on. */
  giveUpAfter: number;
}

const START_RETRY: RetryTiming = { every: 150, giveUpAfter: 10_000 };

/**
 * Runs a page's first command, asking again while the app's state is not
 * managed yet (Tauri then answers `state not managed for field ...`): a window
 * can load before the app has finished setting up. Any other rejection is
 * passed on at once, and so is that one after `giveUpAfter`.
 */
export async function untilManaged<T>(call: () => Promise<T>, timing: RetryTiming = START_RETRY): Promise<T> {
  const started = Date.now();
  for (;;) {
    try {
      return await call();
    } catch (error) {
      if (!String(error).includes('state not managed') || Date.now() - started >= timing.giveUpAfter) throw error;
    }
    await new Promise((resolve) => setTimeout(resolve, timing.every));
  }
}

/** Delivers what `command` answers now and every push of `event`, each through `check`; resolves to an unsubscribe. */
export async function follow<T>(event: string, command: string, check: (what: string, view: T) => T, onView: (view: T) => void): Promise<() => void> {
  let pushed = false;
  const off = await listen<T>(event, ({ payload }) => {
    pushed = true;
    onView(check(event, payload));
  });
  const view = await untilManaged(() => invoke<T>(command));
  // Every change is pushed, so a view that came while the question was out is
  // as new as its answer or newer.
  if (!pushed) onView(check(command, view));
  return off;
}

/** The bridge inside the app, for both windows. */
export function tauriBridge(): Bridge {
  return {
    kind: 'tauri',
    start: (onView) => follow(VIEW_EVENT, 'get_view', checked, onView),
    async update(patch) {
      try {
        await invoke('update_settings', { patch });
        return true;
      } catch (error) {
        console.error('expedition-helper: the change was refused', error);
        return false;
      }
    },
  };
}

const PREVIEW_FIXTURES: Record<string, () => Promise<unknown>> = import.meta.env.DEV
  ? import.meta.glob('../fixtures/views/*.json', { import: 'default' })
  : {};

/** Which page is previewed: the first part of its fixtures' names. */
export type Page = 'window' | 'labels';

/** The fixture a query's `state` names on `page`; `best` for none or an unknown one. */
export function previewName(page: Page, search: string): string {
  const state = new URLSearchParams(search).get('state');
  const name = page === 'window' && state?.startsWith('updates-') ? 'window-prices-off' : `${page}-${state}`;
  return PREVIEW_FIXTURES[`../fixtures/views/${name}.json`] ? name : `${page}-best`;
}

/** The bridge in a browser: a fixture chosen by the query, changes logged and kept in `updates`. */
export function previewBridge(page: Page, search: string): Bridge & { readonly updates: SettingsPatch[] } {
  const updates: SettingsPatch[] = [];
  return {
    kind: 'preview',
    updates,
    async start(onView) {
      const load = PREVIEW_FIXTURES[`../fixtures/views/${previewName(page, search)}.json`];
      if (!load) throw new Error('expedition-helper preview: no view fixtures (the preview runs on the dev server only)');
      // A fresh copy, so nothing leaks into the module's cached JSON.
      const view = structuredClone(await load()) as View;
      onView(checked('a fixture', { ...view, theme: previewTheme(search) ?? view.theme }));
      return () => {};
    },
    async update(patch) {
      updates.push(patch);
      console.info('expedition-helper preview: update_settings', patch);
      return true;
    },
  };
}
