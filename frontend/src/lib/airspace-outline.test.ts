import type { Polygon, Position } from 'geojson';

import { describe, expect, it } from 'vitest';

import { airspaceOutline } from './airspace-outline';

const EQUATOR = { latitudeDegrees: 0.5, longitudeDegrees: 0.5 };

function polygon(...rings: Position[][]): Polygon {
  return { type: 'Polygon', coordinates: rings };
}

const SQUARE = [
  [0, 0],
  [1, 0],
  [1, 1],
  [0, 1],
  [0, 0],
];

describe('airspaceOutline()', () => {
  it('fits the outline into the view box with north up', () => {
    expect(airspaceOutline(polygon(SQUARE), EQUATOR)).toEqual({
      path: 'M8.0 92.0L92.0 92.0L92.0 8.0L8.0 8.0L8.0 92.0Z',
      point: [50, 50],
    });
  });

  it('keeps the aspect ratio and centers the shorter side', () => {
    let wide = [
      [0, 0],
      [2, 0],
      [2, 1],
      [0, 0],
    ];

    expect(airspaceOutline(polygon(wide), { latitudeDegrees: 0, longitudeDegrees: 1 })).toEqual({
      path: 'M8.0 71.0L92.0 71.0L92.0 29.0L8.0 71.0Z',
      point: [50, 71],
    });
  });

  it('scales the longitudes with the latitude', () => {
    let outline = airspaceOutline(polygon(SQUARE.map(([x, y]) => [x, y + 60])), {
      latitudeDegrees: 60,
      longitudeDegrees: 0.5,
    });

    expect(outline?.path).toBe('M29.0 92.0L71.0 92.0L71.0 8.0L29.0 8.0L29.0 92.0Z');
  });

  it('places the position next to an outline across the antimeridian', () => {
    let outline = airspaceOutline(polygon(SQUARE.map(([x, y]) => [x + 179.5, y])), {
      latitudeDegrees: 0.5,
      longitudeDegrees: -180,
    });

    expect(outline?.point).toEqual([50, 50]);
  });

  it('ignores the holes of a polygon', () => {
    let hole = [
      [0.4, 0.4],
      [0.6, 0.4],
      [0.6, 0.6],
      [0.4, 0.4],
    ];

    expect(airspaceOutline(polygon(SQUARE, hole), EQUATOR)).toEqual(
      airspaceOutline(polygon(SQUARE), EQUATOR),
    );
  });

  it('draws each part of a multipolygon', () => {
    let left = [
      [0, 0],
      [1, 0],
      [0, 1],
      [0, 0],
    ];
    let right = [
      [2, 0],
      [3, 0],
      [3, 1],
      [2, 0],
    ];

    expect(
      airspaceOutline({ type: 'MultiPolygon', coordinates: [[left], [right]] }, EQUATOR)?.path,
    ).toBe('M8.0 64.0L36.0 64.0L8.0 36.0L8.0 64.0ZM64.0 64.0L92.0 64.0L92.0 36.0L64.0 64.0Z');
  });

  it('gives no outline for other geometry types', () => {
    expect(airspaceOutline({ type: 'Point', coordinates: [0, 0] }, EQUATOR)).toBeNull();
  });
});
