import { MercatorCoordinate } from 'maplibre-gl';
import { expect, it } from 'vitest';

import { tileCorners } from './satellite-tiles';

it('returns the corners of a tile', () => {
  let corners = tileCorners(67, 43).map((corner) => {
    let { x, y } = MercatorCoordinate.fromLngLat(corner);
    return [x * 128, y * 128];
  });
  expect(corners).toEqual([
    [expect.closeTo(67, 6), expect.closeTo(43, 6)],
    [expect.closeTo(68, 6), expect.closeTo(43, 6)],
    [expect.closeTo(68, 6), expect.closeTo(44, 6)],
    [expect.closeTo(67, 6), expect.closeTo(44, 6)],
  ]);
});
