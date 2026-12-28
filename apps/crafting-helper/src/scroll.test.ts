// The main window never scrolls past its content. Measured in headless Edge
// (`scripts/scroll-height.mjs`): the window scrolled up to 2,222 px past the
// views with long lists, because each visually hidden span (`app.css`'s
// `.visually-hidden`, `position: absolute`) had no positioned ancestor, so
// its containing block was the page itself. Laid out at its static place far
// down a scroll pane's list, the span stood outside the pane's clipping and
// stretched the document below the window.
//
// jsdom does no layout, so this pins the structure, in the cascade-reading
// style of `src/ui-spacing.test.ts`: every element positioned out of the flow
// either has a positioned box at or inside its nearest scroll pane (so the
// pane holds it), or is pinned to its containing block's top left corner (so
// wherever that block is, the element adds nothing below it). A scroll pane
// is any element a rule gives `overflow` or `overflow-y` `auto` or `scroll`,
// at any width: the rules inside `@media` count here, since a pane at one
// width is a pane.

import { afterEach, describe, expect, it } from 'vitest';
import './app.css';
import { type Rendered, fixtureView, renderView } from './test-support';

/** Every style rule on the page, in order, with whether it sits inside a grouping rule such as `@media`. */
function styleRules(): Array<{ rule: CSSStyleRule; grouped: boolean }> {
  const out: Array<{ rule: CSSStyleRule; grouped: boolean }> = [];
  const walk = (rules: CSSRuleList, grouped: boolean) => {
    for (const rule of Array.from(rules)) {
      if (rule instanceof CSSStyleRule) out.push({ rule, grouped });
      else if ('cssRules' in rule) walk((rule as CSSGroupingRule).cssRules, true);
    }
  };
  for (const sheet of Array.from(document.styleSheets)) walk(sheet.cssRules, false);
  return out;
}

/** A selector's specificity as one comparable number (ids, classes, types); `:where()` counts nothing. */
function specificity(selector: string): number {
  const s = selector
    .replace(/:where\((?:[^()]|\([^()]*\))*\)/g, '')
    .replace(/::?[a-z-]+\(/gi, (m) => (m.startsWith('::') ? ' ' : ' .x '))
    .replace(/[()]/g, ' ');
  const ids = (s.match(/#[\w-]+/g) ?? []).length;
  const classes = (s.match(/\.[\w-]+|\[[^\]]*\]|(?<!:):[a-z-]+/gi) ?? []).length;
  const types = (s.match(/(?:^|[\s>+~])[a-z][\w-]*/gi) ?? []).length;
  return ids * 10000 + classes * 100 + types;
}

function matches(el: Element, selector: string): boolean {
  try {
    return el.matches(selector);
  } catch {
    // A selector jsdom cannot parse matches nothing here.
    return false;
  }
}

/** The properties the check reads. */
const PROPERTIES = ['position', 'overflow', 'overflow-y', 'inset', 'top', 'left'] as const;
type Property = (typeof PROPERTIES)[number];

/** For each property, the rules that declare it, in order: the value, each selector with its specificity, and whether the rule is grouped. */
type Styles = Record<Property, Array<{ value: string; selectors: Array<{ selector: string; spec: number }>; grouped: boolean }>>;

/**
 * The page's style rules as `declarations` needs them. Read once for a whole
 * view, not per element and property: reading a rule through jsdom is slow,
 * and that was most of this test's time.
 */
function readStyles(): Styles {
  const styles: Styles = { position: [], overflow: [], 'overflow-y': [], inset: [], top: [], left: [] };
  for (const { rule, grouped } of styleRules()) {
    const selectors = rule.selectorText.split(',').map((selector) => ({ selector, spec: specificity(selector) }));
    for (const property of PROPERTIES) {
      const value = rule.style.getPropertyValue(property).trim();
      if (value) styles[property].push({ value, selectors, grouped });
    }
  }
  return styles;
}

/**
 * Every value of `property` a rule matching `el` declares, the winner of the
 * plain rules' cascade first (`undefined` when none declares it), then the
 * values of the rules inside `@media` and the like. An inline style wins.
 */
function declarations(styles: Styles, el: Element, property: Property): { winner: string | undefined; grouped: string[] } {
  const inline = (el as HTMLElement).style?.getPropertyValue(property).trim();
  let best: { spec: number; value: string } | undefined;
  const grouped: string[] = [];
  for (const { value, selectors, grouped: inGroup } of styles[property]) {
    const spec = Math.max(-1, ...selectors.map((s) => (matches(el, s.selector) ? s.spec : -1)));
    if (spec < 0) continue;
    if (inGroup) grouped.push(value);
    // The rules come in order, so of two as specific the later one wins.
    else if (!best || spec >= best.spec) best = { spec, value };
  }
  return { winner: inline || best?.value, grouped };
}

const OUT_OF_FLOW = new Set(['absolute', 'fixed']);
const SCROLLS = /^(auto|scroll)$/;

/** Whether any rule, at any width, lets `el` scroll vertically. */
function isScrollPane(styles: Styles, el: Element): boolean {
  for (const property of ['overflow', 'overflow-y'] as const) {
    const { winner, grouped } = declarations(styles, el, property);
    // `overflow: hidden auto` scrolls on y, its second value.
    const values = [winner, ...grouped].filter((v): v is string => !!v).map((v) => v.split(/\s+/).at(-1) ?? v);
    if (values.some((v) => SCROLLS.test(v))) return true;
  }
  return false;
}

/** Whether a rule gives `el` a position other than static, so it is a containing block for absolute boxes. */
function isPositioned(styles: Styles, el: Element): boolean {
  const position = declarations(styles, el, 'position').winner;
  return position !== undefined && position !== 'static';
}

/** Whether `el` is placed at its containing block's top left corner (`top` and `left`, or `inset`, of 0). */
function isPinned(styles: Styles, el: Element): boolean {
  const zero = (v: string | undefined) => v !== undefined && /^0(px)?$/.test(v);
  const inset = declarations(styles, el, 'inset').winner?.split(/\s+/);
  if (inset && zero(inset[0]) && zero(inset[3] ?? inset[1] ?? inset[0])) return true;
  return zero(declarations(styles, el, 'top').winner) && zero(declarations(styles, el, 'left').winner);
}

/**
 * Why each element under `root` positioned out of the flow could stretch the
 * page past its scroll pane, or nothing: it is neither held by a positioned
 * box at or inside its nearest scroll pane nor pinned to its containing
 * block's corner.
 */
function escapes(root: Element): string[] {
  const styles = readStyles();
  const problems: string[] = [];
  for (const el of Array.from(root.querySelectorAll('*'))) {
    const position = declarations(styles, el, 'position').winner;
    if (!position || !OUT_OF_FLOW.has(position)) continue;
    if (isPinned(styles, el)) continue;
    let held = false;
    for (let at = el.parentElement; at && at !== root; at = at.parentElement) {
      if (position === 'absolute' && isPositioned(styles, at)) {
        held = true;
        break;
      }
      if (isScrollPane(styles, at)) break;
    }
    if (!held) {
      const name = `${el.tagName.toLowerCase()}${el.id ? `#${el.id}` : ''}.${Array.from(el.classList).join('.')}`;
      problems.push(`${name} (${position}): no positioned box holds it in its scroll pane, and it is not pinned`);
    }
  }
  return problems;
}

describe('the main view never scrolls past its content', () => {
  const mounted: Rendered[] = [];
  afterEach(() => {
    while (mounted.length) mounted.pop()?.destroy();
    for (const el of Array.from(document.querySelectorAll('style[data-probe]'))) el.remove();
  });

  // At a gate with the cargo suites beside it this took 36.3 s and failed this
  // limit, when it read the style sheets again for every element. Measured
  // 2026-12-28 with one reading per view: under 1 s run alone, 11.4 s beside
  // 40 busy processes on 12 cores.
  it('no_positioned_element_escapes_its_scroll_pane', { timeout: 25_000 }, async () => {
    // The views with the longest lists: the ring's and the belt's target
    // choices, and the trade panel's modifier lists.
    let seen = 0;
    const problems: string[] = [];
    for (const name of ['craft-planning', 'craft-side-full', 'craft-guiding', 'trade-picking', 'trade-default-weight']) {
      const r = await renderView(fixtureView(name));
      mounted.push(r);
      seen += r.root.querySelectorAll('.visually-hidden').length;
      problems.push(...escapes(r.root).map((p) => `${name}: ${p}`));
      r.destroy();
      mounted.pop();
    }
    // The views draw the hidden spans this is about.
    expect(seen).toBeGreaterThan(20);
    expect(problems).toEqual([]);
  });

  it('an_unpinned_absolute_box_in_a_scroll_pane_is_caught', () => {
    // The negative control: the check finds the shape the bug had, and
    // passes it once a positioned box inside the pane holds it.
    const style = document.createElement('style');
    style.dataset.probe = '';
    style.textContent = `
      .probe-pane { overflow-y: auto; }
      .probe-held { position: relative; }
      .probe-out { position: absolute; }
    `;
    document.head.appendChild(style);
    const root = document.createElement('div');
    root.innerHTML = '<div class="probe-pane"><ul><li><span class="probe-out">why</span></li></ul></div>';
    document.body.appendChild(root);
    try {
      expect(escapes(root)).toHaveLength(1);
      root.querySelector('li')?.classList.add('probe-held');
      expect(escapes(root)).toEqual([]);
    } finally {
      root.remove();
    }
  });
});
