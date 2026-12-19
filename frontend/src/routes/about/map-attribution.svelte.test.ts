import type { Map, Source } from 'maplibre-gl';

import { expect, it } from 'vitest';

import { collectMapSourceAttributions, parseMapAttributions } from './map-attribution';

it('collects unique source attributions in style order', () => {
  let attributions = {
    first: ' First credit ',
    duplicate: 'First credit',
    empty: '  ',
    second: 'Second credit',
  };
  let map = {
    getStyle: () => ({
      sources: Object.fromEntries(Object.keys(attributions).map((id) => [id, {}])),
    }),
    getSource: (id: keyof typeof attributions) => ({ attribution: attributions[id] }) as Source,
  } as unknown as Map;

  expect(collectMapSourceAttributions(map)).toEqual(['First credit', 'Second credit']);
});

it('parses attribution text and links without active content', () => {
  let safeAttribution =
    '<a href="https://example.com/data">Open Data</a> and <a href="http://example.com/terrain"><strong>Terrain</strong></a>';

  expect(
    parseMapAttributions([
      safeAttribution,
      'Unsafe <a href="javascript:alert(1)">link</a><script>hidden script</script><img alt="hidden image">',
      '   ',
      ` ${safeAttribution} `,
    ]),
  ).toEqual([
    {
      source: safeAttribution,
      parts: [
        { text: 'Open Data', href: 'https://example.com/data' },
        { text: ' and ' },
        { text: 'Terrain', href: 'http://example.com/terrain' },
      ],
    },
    {
      source:
        'Unsafe <a href="javascript:alert(1)">link</a><script>hidden script</script><img alt="hidden image">',
      parts: [{ text: 'Unsafe link' }],
    },
  ]);
});

it('omits attributions without visible text', () => {
  expect(parseMapAttributions(['', ' ', '<script>hidden</script>', '<img alt="hidden">'])).toEqual(
    [],
  );
});
