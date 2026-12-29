// Shared by the page tests (`*.test.ts`): the fixtures under `fixtures/views/`
// and `fixtures/app-settings/`, a bridge and an updates door that deliver them as
// the app would and record what is asked for, a mount helper and file reads.
// Never imported by the app.

import { type Component, flushSync, mount, unmount } from 'svelte';
import type { Bridge } from './bridge';
import type { AppSettingsView, SettingsPatch, View } from './ipc';
import type { UpdateCommand, Updates } from './updates';

const byName = (files: Record<string, unknown>): Record<string, unknown> =>
  Object.fromEntries(Object.entries(files).map(([path, json]) => [path.replace(/^.*\/([^/]+)\.json$/, '$1'), json]));

/** Each view fixture by name (`window-best`, `labels-best`, ...), as parsed JSON. */
export const FIXTURES = byName(import.meta.glob('../fixtures/views/*.json', { eager: true, import: 'default' }));

/** Each fixture of the section *Updates* by name (`idle`, `install-downloading`, ...). */
export const UPDATE_FIXTURES = byName(import.meta.glob('../fixtures/app-settings/*.json', { eager: true, import: 'default' }));

/** The fixtures of one page: every `window-*`, or every `labels-*`. */
export function namesOf(page: 'window' | 'labels'): string[] {
  return Object.keys(FIXTURES).filter((name) => name.startsWith(`${page}-`));
}

/** A fresh copy of a fixture. */
export function fixtureView(name: string): View {
  const json = FIXTURES[name];
  if (json === undefined) throw new Error(`no fixture views/${name}.json`);
  return structuredClone(json) as View;
}

/** The same, of the section *Updates*. */
export function fixtureUpdates(name: string): AppSettingsView {
  const json = UPDATE_FIXTURES[name];
  if (json === undefined) throw new Error(`no fixture app-settings/${name}.json`);
  return structuredClone(json) as AppSettingsView;
}

export interface FakeUpdates extends Updates {
  sent: UpdateCommand[];
  push(view: AppSettingsView): void;
}

/** A door that delivers `initial` as the app would. */
export function fakeUpdates(initial: AppSettingsView = fixtureUpdates('idle')): FakeUpdates {
  let onView: ((view: AppSettingsView) => void) | null = null;
  return {
    sent: [],
    async start(deliver) {
      onView = deliver;
      deliver(initial);
      return () => {
        onView = null;
      };
    },
    async send(command) {
      this.sent.push(command);
    },
    push(view) {
      onView?.(view);
      flushSync();
    },
  };
}

export interface FakeBridge extends Bridge {
  updates: SettingsPatch[];
  /** What `update` answers from now on. */
  accepts: boolean;
  push(view: View): void;
}

/** A bridge that delivers `initial` as the app would; null delivers none. */
export function fakeBridge(initial: View | null): FakeBridge {
  let onView: ((view: View) => void) | null = null;
  return {
    kind: 'tauri',
    updates: [],
    accepts: true,
    async start(deliver) {
      onView = deliver;
      if (initial) deliver(initial);
      return () => {
        onView = null;
      };
    },
    async update(patch) {
      this.updates.push(patch);
      return this.accepts;
    },
    push(view) {
      onView?.(view);
      flushSync();
    },
  };
}

/** Mounts a page into the document; call what it returns to take it down. */
export function render<Props extends Record<string, unknown>>(page: Component<Props>, props: Props): { root: HTMLElement; close: () => void } {
  const root = document.createElement('div');
  document.body.append(root);
  const app = mount(page as Component<Record<string, unknown>>, { target: root, props });
  flushSync();
  return {
    root,
    close: () => {
      void unmount(app);
      root.remove();
    },
  };
}

/** An element's text with every run of white space as one space. */
export const words = (el: Element | null | undefined): string => (el?.textContent ?? '').replace(/\s+/g, ' ').trim();

interface NodeFs {
  readFileSync(path: URL): Uint8Array;
  readdirSync(path: URL): string[];
}
const nodeFs = async () => (await import(/* @vite-ignore */ 'node:fs' as string)) as NodeFs;

/** A file's bytes, its path relative to this folder. */
export async function readBytes(path: string): Promise<Uint8Array> {
  return new Uint8Array((await nodeFs()).readFileSync(new URL(path, import.meta.url)));
}

/** A folder's file names, sorted, its path relative to this folder. */
export async function listFiles(path: string): Promise<string[]> {
  return (await nodeFs()).readdirSync(new URL(path, import.meta.url)).sort();
}
