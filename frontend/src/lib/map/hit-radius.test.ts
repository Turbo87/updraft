import { expect, it } from 'vitest';

import { hitRadiusMeters, waypointRadiusMeters } from './hit-radius';

it('converts the hit radius to meters for the latitude and the zoom', () => {
  // The equator is 40,030 km long and has 512 pixels at zoom 0.
  expect(hitRadiusMeters(0, 0)).toBeCloseTo(1_876_417, 0);
  expect(hitRadiusMeters(0, 10)).toBeCloseTo(1832.4, 0);
  expect(hitRadiusMeters(60, 10)).toBeCloseTo(916.2, 0);
});

it('does not search waypoints farther away than at the smallest zoom that shows them', () => {
  expect(waypointRadiusMeters(50, 7)).toBe(hitRadiusMeters(50, 7));
  expect(waypointRadiusMeters(50, 6)).toBeCloseTo(18_846, 0);
  expect(waypointRadiusMeters(50, 4)).toBe(waypointRadiusMeters(50, 6));
});
