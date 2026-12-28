// `npm run corner-safety`: renders every view fixture in the installed
// Microsoft Edge, in both themes, and measures that what it draws keeps its
// place:
//
//   - labels: the words of a box inside its edge, every box and its notch
//     inside the label window, no box on another;
//   - main window, at its default and at its smallest size: no words past the
//     window's sides, nothing to scroll sideways, controls 28 px high or more;
//   - everywhere: no type under 12 px.
//
// The control: on the first case of each page the words are drawn at twice
// their size on lines that do not wrap, and that must be reported, or the run
// fails.
//
// `--only <substring>` runs the cases whose name contains it: a case is
// `<fixture> <theme> <width>x<height> @<device scale>`. Edge is driven
// headless through `playwright-core`, which downloads no browser; the pages
// come from this app's Vite dev server on a free port, never 1423, which
// `tauri dev` owns. Exit 0 only when every case held and the controls were
// reported.

import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright-core';
import { createServer } from 'vite';

const root = fileURLToPath(new URL('..', import.meta.url));
const THEMES = ['exile', 'claude'];
const PAGES = {
  labels: { url: 'labels.html', sizes: [[640, 640]], scales: [1, 1.25, 1.5, 2] },
  window: { url: 'index.html', sizes: [[480, 680], [400, 480]], scales: [1, 1.5] },
};

const args = process.argv.slice(2);
const at = args.indexOf('--only');
const only = at < 0 ? '' : args[at + 1];
if (only === undefined || args.length !== (at < 0 ? 0 : 2)) {
  console.error('usage: corner-safety [--only <substring>]');
  process.exit(2);
}

const cases = fs
  .readdirSync(new URL('../fixtures/views/', import.meta.url))
  .filter((file) => file.endsWith('.json'))
  .flatMap((file) => {
    const fixture = file.slice(0, -'.json'.length);
    const [page, state] = [fixture.slice(0, fixture.indexOf('-')), fixture.slice(fixture.indexOf('-') + 1)];
    return PAGES[page].sizes.flatMap(([width, height]) =>
      PAGES[page].scales.flatMap((scale) =>
        THEMES.map((theme) => ({ name: `${fixture} ${theme} ${width}x${height} @${scale}`, fixture, page, state, theme, width, height, scale })),
      ),
    );
  })
  .filter((c) => c.name.includes(only));

/** Runs in the page: what is out of its place, one line each. */
function problems({ page, labels }) {
  const found = [];
  // Half a physical pixel of rounding is not out of place.
  const slack = 0.5;
  const inside = (r, box) =>
    r.left >= box.left - slack && r.top >= box.top - slack && r.right <= box.right + slack && r.bottom <= box.bottom + slack;
  const runs = (el) => {
    const walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    const out = [];
    while (walker.nextNode()) {
      const node = walker.currentNode;
      if (!node.data.trim() || node.parentElement.closest('option')) continue;
      const range = document.createRange();
      range.selectNodeContents(node);
      for (const rect of range.getClientRects()) out.push({ text: node.data.trim(), rect, size: parseFloat(getComputedStyle(node.parentElement).fontSize) });
    }
    return out;
  };

  for (const run of runs(document.body)) {
    if (run.size < 12) found.push(`"${run.text}" is ${run.size} px type`);
    if (page === 'window' && (run.rect.left < -slack || run.rect.right > innerWidth + slack)) found.push(`"${run.text}" leaves the window`);
  }

  if (page === 'window') {
    for (const el of [document.documentElement, ...document.querySelectorAll('main')]) {
      if (el.scrollWidth > el.clientWidth) found.push(`<${el.localName}> scrolls sideways by ${el.scrollWidth - el.clientWidth} px`);
    }
    for (const el of document.querySelectorAll('input, select, button')) {
      const { height } = el.getBoundingClientRect();
      if (height < 28 - slack) found.push(`#${el.id} is ${height} px high`);
    }
    if (!document.querySelector('#league')) found.push('the settings are not drawn');
    return found;
  }

  const boxes = [...document.querySelectorAll('.label')];
  if (boxes.length !== labels) found.push(`${boxes.length} labels drawn, the fixture has ${labels}`);
  const sheet = document.querySelector('.labels')?.getBoundingClientRect();
  boxes.forEach((box, k) => {
    const rect = box.getBoundingClientRect();
    if (!inside(rect, sheet)) found.push(`label ${k} leaves the label window`);
    const notch = box.querySelector('.notch')?.getBoundingClientRect();
    if (notch && !inside(notch, sheet)) found.push(`the notch of label ${k} leaves the label window`);
    for (const run of runs(box)) {
      if (!inside(run.rect, rect)) found.push(`"${run.text}" leaves label ${k}`);
    }
    for (const other of boxes.slice(k + 1)) {
      const o = other.getBoundingClientRect();
      if (rect.left < o.right - slack && o.left < rect.right - slack && rect.top < o.bottom - slack && o.top < rect.bottom - slack) {
        found.push(`label ${k} lies on another`);
      }
    }
  });
  return found;
}

/** The control: words that cannot keep their place. */
const CONTROL = 'p { font-size: 200% !important; white-space: nowrap !important; }';

let failures = 0;
const proven = new Set();
const server = await createServer({ root, logLevel: 'error', server: { port: 0, strictPort: false } });
let browser = null;
try {
  await server.listen();
  const { port } = server.httpServer.address();
  browser = await chromium.launch({ channel: 'msedge' });
  for (const c of cases) {
    const context = await browser.newContext({ viewport: { width: c.width, height: c.height }, deviceScaleFactor: c.scale });
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', (error) => errors.push(`error: ${error.message}`));
    page.on('console', (m) => m.type() === 'warning' && errors.push(`warning: ${m.text()}`));
    const view = JSON.parse(fs.readFileSync(new URL(`../fixtures/views/${c.fixture}.json`, import.meta.url), 'utf8'));
    const labels = view.labels?.items.length ?? 0;
    // A page that never draws the fixture times out here, which fails the run.
    const drawn = c.page === 'window' ? '#league' : '.label';
    const nothing = c.page === 'labels' && labels === 0;
    await page.goto(`http://127.0.0.1:${port}/${PAGES[c.page].url}?state=${c.state}&theme=${c.theme}`, { waitUntil: nothing ? 'networkidle' : 'load' });
    if (!nothing) await page.waitForSelector(drawn, { timeout: 20_000 });
    await page.evaluate(() => document.fonts.ready.then(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))));
    const found = [...errors, ...(await page.evaluate(problems, { page: c.page, labels }))];
    if (found.length > 0) failures += 1;
    console.log(`${found.length > 0 ? 'FAIL' : 'ok  '} ${c.name}${found.map((f) => `\n       ${f}`).join('')}`);

    if (!proven.has(c.page) && (c.page === 'window' || labels > 0)) {
      await page.addStyleTag({ content: CONTROL });
      proven.add(c.page);
      if ((await page.evaluate(problems, { page: c.page, labels })).length === 0) {
        failures += 1;
        console.log(`FAIL control: words out of their place on ${c.name} were not reported`);
      }
    }
    await context.close();
  }
} finally {
  await browser?.close();
  await server.close();
}

const unproven = [...new Set(cases.map((c) => c.page))].filter((page) => !proven.has(page));
console.log(`corner-safety: ${cases.length} cases, ${failures} failures, control on ${[...proven].join(' and ') || 'nothing'}`);
if (cases.length === 0) console.log('no case has that name');
process.exit(cases.length > 0 && failures === 0 && unproven.length === 0 ? 0 : 1);
