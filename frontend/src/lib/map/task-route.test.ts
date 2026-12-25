import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { expect, it } from 'vitest';

import { routeCoordinates } from './task-route';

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
