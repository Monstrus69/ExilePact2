// The labels' entry point (`labels.html`): the family's theme, the page's base
// rules, the transparent page's own, then the bridge the main window uses.
import '../../theme/tokens.css';
import '../../theme/exile.css';
import '../app.css';
import './labels.css';
import { mount } from 'svelte';
import { isTauri } from '@tauri-apps/api/core';
import { previewBridge, tauriBridge } from '../bridge';
import { applyTheme } from '../theme';
import Labels from './Labels.svelte';

const target = document.getElementById('app');
if (!target) {
  throw new Error('expedition-helper: #app is missing from labels.html');
}

applyTheme(document.documentElement, undefined);

const bridge = isTauri() ? tauriBridge() : previewBridge('labels', window.location.search);
if (bridge.kind === 'preview') {
  // What stands in for the game behind the labels (`labels.css`): `scene=bright`, `dark` or, by default, `rows`.
  const scene = new URLSearchParams(window.location.search).get('scene');
  document.documentElement.dataset.scene = scene === 'bright' || scene === 'dark' ? scene : 'rows';
}

export default mount(Labels, { target, props: { bridge } });
