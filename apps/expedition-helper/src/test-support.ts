// Shared by the page tests (`*.test.ts`): the view fixtures under
// `fixtures/views/`, a bridge that delivers them as the app would and records
// every change asked for, a mount helper and file reads. Never imported by the
// app.

import { type Component, flushSync, mount, unmount } from 'svelte';
import type { Bridge } from './bridge';
import type { SettingsPatch, View } from './ipc';

/** Each view fixture by name (`window-best`, `labels-best`, ...), as parsed JSON. */
export const FIXTURES: Record<string, unknown> = Object.fromEntries(
  Object.entries(import.meta.glob('../fixtures/views/*.json', { eager: true, import: 'default' })).map(([path, json]) => [
    path.replace(/^.*\/([^/]+)\.json$/, '$1'),
    json,
  ]),
);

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
export function render(page: Component<{ bridge: Bridge }>, bridge: Bridge): { root: HTMLElement; close: () => void } {
  const root = document.createElement('div');
  document.body.append(root);
  const app = mount(page, { target: root, props: { bridge } });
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
