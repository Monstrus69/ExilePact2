// Exile's look on the main window (`steel.css`) against the family's
// steel/masonry kit: no colour of its own, and nothing outside its theme.
import { describe, expect, it } from 'vitest';
import PALETTE from '../../../docs/quest-tracker/design/steel-masonry-kit/palette.json';
import { readBytes } from './test-support';

const COMPONENTS = import.meta.glob('../../../docs/quest-tracker/design/steel-masonry-kit/components/*.svg', {
  query: '?raw',
  import: 'default',
  eager: true,
}) as Record<string, string>;

const steel = async () => new TextDecoder().decode(await readBytes('./steel.css')).replace(/\/\*[\s\S]*?\*\//g, '');
const colours = (text: string) => (text.match(/#[0-9a-f]{3,8}\b|rgba?\([^)]*\)/gi) ?? []).map((c) => c.toUpperCase());

describe('the steel look', () => {
  it('every_colour_is_the_kits', async () => {
    const kit = new Set([...Object.values(PALETTE), ...Object.values(COMPONENTS)].flatMap(colours));
    expect(kit.size).toBeGreaterThan(20);
    // The panels' ground: black at 45 %, which the design names.
    const own = colours(await steel()).filter((c) => c !== 'RGBA(0, 0, 0, 0.45)');
    expect(own.length).toBeGreaterThan(5);
    expect(own.filter((c) => !kit.has(c))).toEqual([]);
    // The control: Claude's accent is not the kit's.
    expect(kit.has('#3CCFCF')).toBe(false);
  });

  it('every_rule_is_exiles', async () => {
    const heads = [...(await steel()).matchAll(/([^{}]+)\{/g)].map((m) => m[1].trim());
    const rules = heads.filter((head) => !head.startsWith('@'));
    expect(rules.length).toBeGreaterThan(20);
    expect(rules.filter((head) => !head.startsWith(":root[data-theme='exile'] "))).toEqual([]);
  });
});
