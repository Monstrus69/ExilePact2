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
  // Two pages: the main window (`index.html`) and the click-through labels
  // over the game (`labels.html`). Paths are relative to the Vite root, this
  // folder.
  build: {
    rolldownOptions: {
      input: { main: 'index.html', labels: 'labels.html' },
    },
  },
  // Keep Rust errors visible when run under `tauri dev`.
  clearScreen: false,
  server: {
    // The port `devUrl` in tauri.conf.json names; the quest tracker's is
    // 1420, the waystone roller's 1421 and the crafting helper's 1422.
    port: 1423,
    strictPort: true,
    host: '127.0.0.1',
    watch: {
      ignored: ['**/src-tauri/**', '**/crates/**', '**/target/**'],
    },
    // The tests compare the theme's copies with the quest tracker's, and may
    // read the steel/masonry kit from its docs.
    fs:
      mode === 'test'
        ? { allow: ['.', '../quest-tracker/theme', '../../docs/quest-tracker/design/steel-masonry-kit'] }
        : undefined,
  },
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.ts'],
    // Vitest starts one worker per core but one by default, each loading
    // jsdom, and gives a worker 60 s to start (not configurable). At a gate
    // with the cargo suites beside it, many of the crafting helper's missed
    // that; three took no longer (its `vite.config.ts` has the figures).
    maxWorkers: 3,
    // Vitest blanks CSS by default. The components' own `<style>` blocks
    // and the shared `app.css` are kept, so a page test reads the styles
    // jsdom resolves from what ships.
    css: { include: [/\.svelte\?svelte&type=style/, /src[\\/]app\.css/] },
  },
}));
