import { describe, expect, it } from 'vitest';
import { listFiles, readBytes } from './test-support';
import { previewTheme } from './theme';

const same = (a: Uint8Array, b: Uint8Array) => a.length === b.length && a.every((byte, i) => byte === b[i]);

describe('the theme', () => {
  it('the_theme_is_the_quest_trackers_byte_for_byte', async () => {
    const fonts = await listFiles('../theme/fonts');
    expect(fonts).toEqual(await listFiles('../../quest-tracker/theme/fonts'));
    expect(fonts).toContain('AlegreyaSans-Medium.woff2');
    const raster = await listFiles('../theme/materials/raster');
    expect(raster).toEqual(['frame-neutral-steel.png', 'masonry-charcoal.png']);
    const files = ['tokens.css', 'exile.css', ...fonts.map((f) => `fonts/${f}`), ...raster.map((f) => `materials/raster/${f}`)];
    for (const file of files) {
      const [ours, theirs] = [await readBytes(`../theme/${file}`), await readBytes(`../../quest-tracker/theme/${file}`)];
      expect(ours.length, file).toBeGreaterThan(100);
      expect(same(ours, theirs), `theme/${file} differs from the quest tracker's`).toBe(true);
    }

    // The control: the comparison sees a one-byte change.
    const tokens = await readBytes('../theme/tokens.css');
    const changed = tokens.slice();
    changed[changed.length - 2] ^= 1;
    expect(same(changed, tokens)).toBe(false);
  });

  it('a_preview_takes_a_theme_it_knows', () => {
    expect(previewTheme('?theme=claude')).toBe('claude');
    expect(previewTheme('?theme=steel')).toBeNull();
    expect(previewTheme('')).toBeNull();
  });
});
