// The reveal badges' entry point (`reveal.html`): the theme copied from the
// quest tracker (Claude's tokens, then the Exile tokens over them), the main
// page's base rules and the badges' own (a transparent page), then the bridge
// the main window uses (`ch:view` and `get_view` inside the app, a view
// fixture in a plain browser, with an optional stand-in scene behind it),
// then the root component. The Exile rules (`../steel.css`) are left out:
// they are the kit's frame, masonry and controls, none of which is on a
// badge, and they paint the page.
import '../../theme/tokens.css';
import '../../theme/exile.css';
import '../app.css';
import './reveal.css';
import { mount } from 'svelte';
import { isTauri } from '@tauri-apps/api/core';
import Reveal from './Reveal.svelte';
import { DEFAULT_REVEAL_PREVIEW_VIEW, previewBridge, tauriBridge } from '../bridge';
import { applyPreview, previewScene, showRows } from './preview';
import { applyTheme } from '../theme';

const target = document.getElementById('app');
if (!target) {
  throw new Error('crafting-helper: #app is missing from reveal.html');
}

// Exile until the first view says otherwise.
applyTheme(document.documentElement, undefined);

const search = window.location.search;
const inApp = isTauri();
const bridge = inApp ? tauriBridge() : previewBridge(search, DEFAULT_REVEAL_PREVIEW_VIEW);
if (!inApp) {
  applyPreview(search);
  if (previewScene(search) === 'rows') void showRows(bridge, target);
}

export default mount(Reveal, { target, props: { bridge } });
