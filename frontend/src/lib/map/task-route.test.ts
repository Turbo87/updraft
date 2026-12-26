import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { expect, it } from 'vitest';

import { previewLines, routeCoordinates } from './task-route';

function point(id: number, longitudeDegrees: number): TaskPoint {
  let target = { name: `Point ${id}`, latitudeDegrees: 52, longitudeDegrees, elevationMeters: 0 };
  return { id, target: { type: 'waypoint', ...target } };
}

it('keeps the legs across the antimeridian short', () => {
  let points = [point(0, 179), point(1, -179), point(2, 178), point(3, -178)];
  expect(routeCoordinates(points)).toEqual([
    [179, 52],
    [181, 52],
    [178, 52],
    [182, 52],
  ]);
});

it('returns the legs that a preview adds and the leg that it removes', () => {
  let points = [point(0, 178), point(1, 179), point(2, -179), point(3, -178)];
  let lines = (id: number | null) =>
    previewLines(points, id).features.map(({ geometry, properties }) => [
      properties.change,
      ...geometry.coordinates,
    ]);
  expect(lines(2)).toEqual([
    ['removed', [179, 52], [182, 52]],
    ['added', [179, 52], [181, 52]],
    ['added', [181, 52], [182, 52]],
  ]);
  expect(lines(null)).toEqual([]);
  // The task can change before the preview ends.
  expect(lines(7)).toEqual([]);
  expect(lines(3)).toEqual([]);
});
