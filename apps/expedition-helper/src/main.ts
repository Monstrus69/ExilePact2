// The main window's entry point: the family's theme (Claude's tokens, then the
// Exile tokens over them, scoped to `:root[data-theme='exile']`), the page's
// base rules, then the bridge (the app, or a fixture in a plain browser).
// Exile's frame, masonry and controls come last, over the page's own rules.
import '../theme/tokens.css';
import '../theme/exile.css';
import './app.css';
import { mount } from 'svelte';
import { isTauri } from '@tauri-apps/api/core';
import App from './App.svelte';
import './steel.css';
import { previewBridge, tauriBridge } from './bridge';
import { applyTheme } from './theme';

const target = document.getElementById('app');
if (!target) {
  throw new Error('expedition-helper: #app is missing from index.html');
}

// Exile until the first view says otherwise.
applyTheme(document.documentElement, undefined);

const bridge = isTauri() ? tauriBridge() : previewBridge('window', window.location.search);

export default mount(App, { target, props: { bridge } });
