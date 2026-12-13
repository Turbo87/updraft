import { expect, it } from 'vitest';

import { presetFamiliesFixture } from '#lib/aircraft-presets.fixture.js';
import { comparisonKey, searchPresets } from './preset-search';

function search(text: string): string[] {
  let families = searchPresets(presetFamiliesFixture(), text);
  return families.map(({ name, presets }) => `${name}: ${presets.map(({ id }) => id).join(' ')}`);
}

it('ignores case, hyphens, spaces, and accents', () => {
  expect(comparisonKey(' d-KxXl ')).toBe('dkxxl');
  expect(search('ls-8T')).toEqual(['LS 8: ls-8-t']);
  expect(search('glasflugel')).toEqual(['Glasflügel 304: h-304']);
});

it('keeps all variants of a matching family', () => {
  expect(search('ask')).toEqual(['ASK 21: ask-21 ask-21-mi', 'ASK 23: ask-23']);
});

it('finds alternative names', () => {
  expect(search('K 21')).toEqual(['ASK 21: ask-21 ask-21-mi']);
  expect(search('h304')).toEqual(['Glasflügel 304: h-304']);
});

it('returns all families without letters or digits', () => {
  expect(search(' - ')).toHaveLength(4);
  expect(search('Ka 8')).toEqual([]);
});
