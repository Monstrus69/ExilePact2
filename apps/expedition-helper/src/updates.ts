// The door for the section *Updates* of the main window, beside the one for the
// view (`bridge.ts`): the app pushes a fresh `AppSettingsView` on
// `eh:app-settings` to that window alone, and the section sends one of three
// commands and waits for the next one. Its switch is a setting like the others
// (`Bridge.update`). The label window's page does not load this file.
//
// Outside Tauri `previewUpdates` shows a fixture under `fixtures/app-settings/`,
// chosen by the query, over the view of a first start:
//
//   http://127.0.0.1:1423/?state=updates-install-downloading
//
// and `idle` for every other state.

import { invoke } from '@tauri-apps/api/core';
import { follow } from './bridge';
import { type AppSettingsView, appSettingsProblems, type InstallProgress } from './ipc';

export const APP_SETTINGS_EVENT = 'eh:app-settings';

/** *Check now*; the install button and *Try again*; *Cancel*. */
export type UpdateCommand = 'check_for_updates' | 'install_update' | 'cancel_update';

export interface Updates {
  /** Delivers what the section shows now and after every change; resolves to an unsubscribe. */
  start(onView: (view: AppSettingsView) => void): Promise<() => void>;
  /** Sends one command; the next view shows what came of it. A refusal is logged. */
  send(command: UpdateCommand): Promise<void>;
}

function checked(what: string, view: AppSettingsView): AppSettingsView {
  const problems = appSettingsProblems(view);
  if (problems.length > 0) console.warn(`expedition-helper: ${what} differs from the IPC types`, problems);
  return view;
}

/** The door inside the app. */
export function tauriUpdates(): Updates {
  return {
    start: (onView) => follow(APP_SETTINGS_EVENT, 'get_app_settings', checked, onView),
    async send(command) {
      try {
        await invoke(command);
      } catch (error) {
        console.error(`expedition-helper: ${command} was refused`, error);
      }
    },
  };
}

const PREVIEW_FIXTURES: Record<string, () => Promise<unknown>> = import.meta.env.DEV
  ? import.meta.glob('../fixtures/app-settings/*.json', { import: 'default' })
  : {};

/** The door in a browser: the fixture a query's `state=updates-<name>` names, commands logged and kept in `sent`. */
export function previewUpdates(search: string): Updates & { readonly sent: UpdateCommand[] } {
  const sent: UpdateCommand[] = [];
  const name = new URLSearchParams(search).get('state')?.replace(/^updates-/, '');
  return {
    sent,
    async start(onView) {
      const load = PREVIEW_FIXTURES[`../fixtures/app-settings/${name}.json`] ?? PREVIEW_FIXTURES['../fixtures/app-settings/idle.json'];
      if (!load) throw new Error('expedition-helper preview: no update fixtures (the preview runs on the dev server only)');
      onView(checked('a fixture', structuredClone(await load()) as AppSettingsView));
      return () => {};
    },
    async send(command) {
      sent.push(command);
      console.info(`expedition-helper preview: ${command}`);
    },
  };
}

/** `39 KB` under a megabyte, `3.3 MB` from one. */
function inWords(bytes: number): string {
  const MB = 1024 * 1024;
  return bytes < MB ? `${Math.round(bytes / 1024)} KB` : `${(bytes / MB).toFixed(1)} MB`;
}

/** The download's numbers: `6.7 MB of 12.3 MB`, or what came when the size is not known. */
export function progressText({ bytes, total }: InstallProgress): string {
  return total === null ? inWords(bytes) : `${inWords(bytes)} of ${inWords(total)}`;
}
