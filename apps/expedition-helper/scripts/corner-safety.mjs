// `npm run corner-safety`: draws every state of both windows in the installed
// Microsoft Edge, in both themes, and measures that what they draw keeps its
// place. The pages are drawn as the app draws them: they think they are in
// Tauri and ask it for their view, which is a fixture's.
//
// The labels (`labels-*`), with the boxes Rust would send at each display scale
// (`label-cases.mjs`), in a page as large as the label window. The scales are
// those the reveal badges of Crafting Helper are measured at, 75 to 200 %, two
// of them with Windows' text size setting on top. Each case must have
//   - every box where Rust put it, one width for the set, and at least 4 px
//     between two neighbours;
//   - every word inside its label's edge, at its full size, 12 px or more;
//   - everything inside the window, so that nothing is cut.
// Beside the fixtures, `labels-longest-*` say the longest words of a set of
// each width and type size; the run ends with how much room they had.
//
// The main window (`window-*`), scrolled to its top and to its end, at its
// default and at its smallest size, and at text 200 %: no words past its sides
// or under 12 px, nothing to scroll sideways, controls 28 px high or more,
// nothing over the frame's art, and a list of seven priced rows that needs no
// scrolling at the default size.
//
// The control: on the first case of each page at each scale the words are drawn
// at twice their size on lines that do not wrap, and that must be reported, or
// the run fails.
//
// `--only <substring>` runs the cases whose name contains it: a case is
// `<state> <theme> @<display scale>%` with ` text <size>%` where it is not 100,
// the main window's with `<width>x<height>` before the scale. Edge is driven
// headless through `playwright-core`, which downloads no browser; the pages
// come from this app's Vite dev server on a free port, never 1423, which
// `tauri dev` owns. Exit 0 only when every case held and every control was
// reported.

import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';
import { createServer } from 'vite';
import { atScale, longest } from './label-cases.mjs';

const root = fileURLToPath(new URL('..', import.meta.url));
const THEMES = ['exile', 'claude'];
/** `[the display's scale, Windows' text size]` in percent; a page's pixel is both of them times a physical one. */
const LABEL_SCALES = [[75, 100], [100, 100], [125, 100], [133, 100], [150, 100], [175, 100], [200, 100], [100, 225], [150, 150]];
const WINDOW_SCALES = [[100, 100], [150, 100], [100, 200]];
const WINDOW_SIZES = [[480, 720], [400, 480]];

const args = process.argv.slice(2);
const at = args.indexOf('--only');
const only = at < 0 ? '' : args[at + 1];
if (only === undefined || args.length !== (at < 0 ? 0 : 2)) {
  console.error('usage: corner-safety [--only <substring>]');
  process.exit(2);
}

/** Every fixture's view by its name. */
const views = Object.fromEntries(
  fs
    .readdirSync(new URL('../fixtures/views/', import.meta.url))
    .filter((file) => file.endsWith('.json'))
    .map((file) => [file.slice(0, -'.json'.length), JSON.parse(fs.readFileSync(new URL(`../fixtures/views/${file}`, import.meta.url), 'utf8'))]),
);
for (const width of ['narrow', 'wide']) {
  for (const size of ['full', 'small']) views[`labels-longest-${width}-${size}`] = { ...views['labels-best'], labels: longest(width, size) };
}
const long = views['window-long-list'];
views['window-seven-rows'] = { ...long, last: { ...long.last, rows: long.last.rows.slice(-7) } };

const named = (state, theme, size, [scale, text]) => `${state} ${theme} ${size}@${scale}%${text === 100 ? '' : ` text ${text}%`}`;
const cases = Object.keys(views)
  .flatMap((state) =>
    state.startsWith('labels-')
      ? LABEL_SCALES.flatMap((at) => THEMES.map((theme) => ({ page: 'labels', name: named(state, theme, '', at), state, theme, at })))
      : WINDOW_SCALES.flatMap((at) =>
          WINDOW_SIZES.flatMap(([width, height]) =>
            THEMES.map((theme) => ({ page: 'window', name: named(state, theme, `${width}x${height} `, at), state, theme, at, width, height })),
          ),
        ),
  )
  .filter((c) => c.name.includes(only));

/** Makes the page think it is in the app, and answers its commands with `view`. */
function inTheApp(view) {
  window.isTauri = true;
  window.__TAURI_INTERNALS__ = { transformCallback: () => 1, invoke: async (command) => (command === 'get_view' ? view : 1) };
}

/** Every run of text in `el` with its box: the lines of a wrapped one apart, `<option>`s left out. */
function runsInPage() {
  window.runsOf = (el) => {
    const walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    const out = [];
    while (walker.nextNode()) {
      const node = walker.currentNode;
      if (!node.data.trim() || node.parentElement.closest('option')) continue;
      const range = document.createRange();
      range.selectNodeContents(node);
      const size = parseFloat(getComputedStyle(node.parentElement).fontSize);
      for (const rect of range.getClientRects()) out.push({ text: node.data.trim(), rect, size, node });
    }
    return out;
  };
}

/** Runs in the label page: what is out of its place, one line each, and how wide the words are. Lengths are physical pixels. */
function labelProblems(labels) {
  const found = [];
  // Half a physical pixel of rounding is not out of place.
  const slack = 0.5;
  const scale = labels.scale_percent / 100;
  const physical = (r) => ({ left: r.left * devicePixelRatio, top: r.top * devicePixelRatio, right: r.right * devicePixelRatio, bottom: r.bottom * devicePixelRatio });
  const inside = (r, box, by = 0) =>
    r.left >= box.left + by - slack && r.top >= box.top + by - slack && r.right <= box.right - by + slack && r.bottom <= box.bottom - by + slack;
  const boxes = [...document.querySelectorAll('.label')];
  if (boxes.length !== labels.items.length) return { found: [`${boxes.length} labels drawn, the view has ${labels.items.length}`], widths: [] };

  const sheet = { left: 0, top: 0, right: labels.window.width, bottom: labels.window.height };
  // The page is a whole number of its own pixels, the window of physical ones.
  const page = { left: 0, top: 0, right: innerWidth * devicePixelRatio, bottom: innerHeight * devicePixelRatio };
  const rects = boxes.map((box) => physical(box.getBoundingClientRect()));
  const widths = [];
  // What the page draws of a word's own size: its zoom, and the scale words that outgrow their box are given.
  const drawnAt = document.querySelector('.labels').currentCSSZoom * new DOMMatrix(getComputedStyle(document.querySelector('.words')).transform).a;
  boxes.forEach((box, k) => {
    const item = labels.items[k];
    const rect = rects[k];
    const sent = { left: item.left, top: item.top, right: item.left + item.width, bottom: item.top + item.height };
    const off = Object.keys(sent).filter((side) => Math.abs(sent[side] - rect[side]) > slack);
    if (off.length > 0) found.push(`label ${k} is not where Rust put it: ${off.map((side) => `${side} ${rect[side]}, not ${sent[side]}`).join(', ')}`);
    if (item.width !== labels.items[0].width) found.push(`label ${k} has another width`);

    const drawn = physical(box.querySelector('.shape').getBoundingClientRect());
    if (!inside(drawn, sheet)) found.push(`label ${k} or its notch leaves the label window`);
    if (!inside(drawn, page)) found.push(`label ${k} or its notch is cut by the page`);
    if (item.notch && drawn.left > rect.left - item.notch.depth + slack) found.push(`label ${k} has no notch`);
    if (k > 0) {
      const apart = rect.top - rects[k - 1].bottom;
      if (apart < Math.round(4 * scale) - 1) found.push(`label ${k} is ${apart} px from the one above`);
    }

    // The tagged edge is 2 px with 1 px of the ground outside it.
    const edge = Math.round((item.tag ? 3 : 1) * scale);
    for (const run of runsOf(box)) {
      if (!inside(physical(run.rect), rect, edge)) found.push(`"${run.text}" leaves label ${k}`);
      // Its size as the display's own scale would show it, whatever the page's zoom and `--fit` make of it.
      const size = (run.size * devicePixelRatio * drawnAt) / scale;
      const full = labels.type_size === 'small' ? 12 : 14;
      if (Math.abs(size - full) > 0.05) found.push(`"${run.text}" is ${size.toFixed(1)} px type, not ${full}`);
    }
    for (const line of box.querySelectorAll('p')) {
      const range = document.createRange();
      range.selectNodeContents(line);
      const words = physical(range.getBoundingClientRect());
      widths.push({ text: line.textContent, width: (words.right - words.left) / scale, room: item.width / scale - 18 * (labels.type_size === 'small' ? 6 / 7 : 1) });
    }
  });
  return { found, widths };
}

/** Runs in the main window, as it is scrolled: what is out of its place, one line each. */
function windowProblems({ theme, still }) {
  const found = [];
  const slack = 0.5;
  // `steel.css`: where the frame's art ends, from each edge and in the corners.
  const [W, H] = [innerWidth, innerHeight];
  const art = theme === 'exile'
    ? [[0, 0, 13, H], [W - 13, 0, W, H], [0, 0, W, 11], [0, H - 16, W, H], [0, 0, 26, 31], [W - 26, 0, W, 31], [0, H - 31, 26, H], [W - 26, H - 31, W, H]]
    : [];
  const check = (what, rect, el) => {
    // What a scrolling part has scrolled away is not on the window.
    let { left, top, right, bottom } = rect;
    for (let up = el.parentElement; up; up = up.parentElement) {
      if (getComputedStyle(up).overflowY !== 'auto') continue;
      const clip = up.getBoundingClientRect();
      [left, top, right, bottom] = [Math.max(left, clip.left), Math.max(top, clip.top), Math.min(right, clip.right), Math.min(bottom, clip.bottom)];
    }
    if (right <= left || bottom <= top) return;
    if (rect.left < -slack || rect.right > W + slack) found.push(`${what} leaves the window`);
    if (art.some(([l, t, r, b]) => left < r - slack && right > l + slack && top < b - slack && bottom > t + slack)) found.push(`${what} is over the frame's art`);
  };

  for (const run of runsOf(document.body)) {
    if (run.size < 12) found.push(`"${run.text}" is ${run.size} px type`);
    check(`"${run.text}"`, run.rect, run.node.parentElement);
  }
  for (const el of document.querySelectorAll('input, select, button')) {
    const rect = el.getBoundingClientRect();
    if (rect.height < 28 - slack) found.push(`#${el.id} is ${rect.height} px high`);
    check(`#${el.id}`, rect, el);
  }
  for (const el of document.querySelectorAll('html, .body, main')) {
    if (el.scrollWidth > el.clientWidth) found.push(`<${el.localName}> scrolls sideways by ${el.scrollWidth - el.clientWidth} px`);
    if (still && el.scrollHeight > el.clientHeight) found.push(`<${el.localName}> has to be scrolled by ${el.scrollHeight - el.clientHeight} px`);
  }
  if (!document.querySelector('#league')) found.push('the settings are not drawn');
  return found;
}

const scrollTo = (end) => {
  for (const el of document.querySelectorAll('.body, main')) el.scrollTop = end ? el.scrollHeight : 0;
};

/** The controls: words that cannot keep their place. */
const CONTROL = {
  labels: '.words { transform: scale(2) !important; }',
  window: 'p { font-size: 200% !important; white-space: nowrap !important; }',
};

let failures = 0;
const controlled = new Set();
const keyOf = (c) => `${c.page} at ${c.at.join('/')}`;
const widest = {};

/** Draws one case and measures it; `control` breaks it afterwards, and that must be seen. Returns what to print. */
async function run(browser, base, c, control) {
  const [scale, text] = c.at;
  const ratio = (scale * text) / 10_000;
  const view = { ...views[c.state], theme: c.theme };
  if (view.labels) view.labels = atScale(view.labels, scale);
  const isWindow = c.page === 'window';
  // Without labels the app hides their window, which keeps its last size.
  const size = isWindow ? { width: (c.width * scale) / 100, height: (c.height * scale) / 100 } : (view.labels?.window ?? { width: 186, height: 64 });
  const context = await browser.newContext({
    viewport: { width: Math.ceil(size.width / ratio), height: Math.ceil(size.height / ratio) },
    deviceScaleFactor: ratio,
  });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (error) => errors.push(`error: ${error.message}`));
  // The pages have no icon of their own, which the browser asks for.
  page.on('console', (m) => ['warning', 'error'].includes(m.type()) && !m.location().url.endsWith('/favicon.ico') && errors.push(`${m.type()}: ${m.text()}`));
  await page.addInitScript(runsInPage);
  await page.addInitScript(inTheApp, view);

  const measure = async () => {
    if (!isWindow) {
      if (view.labels) return page.evaluate(labelProblems, view.labels);
      return { found: await page.evaluate(() => (document.querySelector('.label') || document.body.innerText.trim() ? ['something is drawn'] : [])), widths: [] };
    }
    const still = c.state === 'window-seven-rows' && c.width === 480 && text === 100;
    const found = new Set();
    for (const end of [false, true]) {
      await page.evaluate(scrollTo, end);
      for (const problem of await page.evaluate(windowProblems, { theme: c.theme, still })) found.add(problem);
    }
    return { found: [...found], widths: [] };
  };

  // A page that never draws its view times out here, which fails the run.
  const nothing = !isWindow && !view.labels;
  await page.goto(`${base}/${isWindow ? 'index' : 'labels'}.html`, { waitUntil: nothing ? 'networkidle' : 'load' });
  if (!nothing) await page.waitForSelector(isWindow ? '#league' : '.label', { timeout: 20_000 });
  await page.evaluate(() => document.fonts.ready.then(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))));
  const { found, widths } = await measure();
  found.unshift(...errors);
  if (c.state.startsWith('labels-longest-')) {
    for (const w of widths) if (!widest[c.state] || w.width > widest[c.state].width) widest[c.state] = w;
  }
  if (found.length > 0) failures += 1;
  let out = `${found.length > 0 ? 'FAIL' : 'ok  '} ${c.name}${found.map((f) => `\n       ${f}`).join('')}`;

  if (control) {
    await page.addStyleTag({ content: CONTROL[c.page] });
    if ((await measure()).found.length === 0) {
      failures += 1;
      out += `\nFAIL control: words out of their place on ${c.name} were not reported`;
    }
  }
  await context.close();
  return out;
}

const server = await createServer({ root, logLevel: 'error', server: { port: 0, strictPort: false } });
let browser = null;
try {
  await server.listen();
  const base = `http://127.0.0.1:${server.httpServer.address().port}`;
  // With the scrollbars headless Edge leaves out by default: they take room.
  browser = await chromium.launch({ channel: 'msedge', ignoreDefaultArgs: ['--hide-scrollbars'] });
  // Four cases at a time, printed in their order.
  const outputs = [];
  let next = 0;
  const worker = async () => {
    while (next < cases.length) {
      const k = next++;
      const c = cases[k];
      const control = !controlled.has(keyOf(c)) && (c.page === 'window' || views[c.state].labels !== null);
      if (control) controlled.add(keyOf(c));
      outputs[k] = await run(browser, base, c, control);
    }
  };
  await Promise.all([1, 2, 3, 4].map(worker));
  for (const output of outputs) console.log(output);
} finally {
  await browser?.close();
  await server.close();
}

for (const [state, w] of Object.entries(widest)) {
  console.log(`${state}: "${w.text}" is ${w.width.toFixed(1)} px wide at the most, in a room of ${w.room.toFixed(1)}`);
}
const uncontrolled = [...new Set(cases.map(keyOf))].filter((key) => !controlled.has(key));
for (const key of uncontrolled) console.log(`FAIL control: none ran for the ${key}`);
console.log(`corner-safety: ${cases.length} cases, ${failures} failures, ${controlled.size} controls`);
if (cases.length === 0) console.log('no case has that name');
process.exit(cases.length > 0 && failures === 0 && uncontrolled.length === 0 ? 0 : 1);
