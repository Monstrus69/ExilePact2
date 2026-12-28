/// <reference types="vitest/config" />
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// The Vite root is this folder; `vite build` writes `dist/`, which
// `src-tauri/tauri.conf.json` embeds as `frontendDist`.
export default defineConfig(({ mode }) => ({
  plugins: [svelte()],
  // Under vitest, resolve Svelte's client runtime (the `browser` export
  // condition) so components mount in jsdom; the dev server and the build
  // keep Vite's default conditions.
  resolve: mode === 'test' ? { conditions: ['browser'] } : undefined,
  // Four pages: the main window (`index.html`), the Settings window its
  // header's button opens (`settings.html`), the click-through overlay
  // (`overlay.html`) and the labels on the game's reveal window
  // (`reveal.html`). Paths are relative to the Vite root, this folder.
  build: {
    rolldownOptions: {
      input: { main: 'index.html', settings: 'settings.html', overlay: 'overlay.html', reveal: 'reveal.html' },
    },
  },
  // Keep Rust errors visible when run under `tauri dev`.
  clearScreen: false,
  server: {
    // The port `devUrl` in tauri.conf.json names; the quest tracker's is
    // 1420 and the waystone roller's 1421.
    port: 1422,
    strictPort: true,
    host: '127.0.0.1',
    watch: {
      ignored: ['**/src-tauri/**', '**/crates/**', '**/target/**'],
    },
    // The tests read the steel/masonry kit (its palette and component
    // colours, `src/steel-kit.test.ts`) from the quest tracker's docs.
    fs: mode === 'test' ? { allow: ['.', '../../docs/quest-tracker/design/steel-masonry-kit'] } : undefined,
  },
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.ts'],
    // Vitest starts one worker per core but one by default, each loading
    // jsdom, and gives a worker 60 s to start (not configurable). At a gate
    // with the cargo suites beside it, 11 of 14 missed that. Three take no
    // longer: 26.3 s for the suite alone against 28.8 s with eleven (measured
    // 2026-12-28, 12 cores).
    maxWorkers: 3,
    // Vitest blanks CSS by default. The components' own `<style>` blocks
    // and the shared `app.css` are kept, so a page test reads the styles
    // jsdom resolves from what ships (`src/ui-spacing.test.ts`).
    css: { include: [/\.svelte\?svelte&type=style/, /src[\\/]app\.css/] },
  },
}));
