import { afterEach, expect, it } from 'vitest';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { freePointPlace } from './free-point';
import { AACHEN, waypointFeature } from './task.fixture';

function waypoint(name: string, latitudeDegrees: number, longitudeDegrees: number) {
  return waypointFeature({ name, latitudeDegrees, longitudeDegrees });
}

const WAYPOINTS = [waypointFeature(AACHEN), waypoint('Eupen', 50.63, 6.03)];

afterEach(() => applyLocaleSetting('en'));

function freePoint(latitudeDegrees: number, longitudeDegrees: number) {
  return { target: { type: 'mapPosition', latitudeDegrees, longitudeDegrees } } as const;
}

it('tells the distance and the direction from the nearest waypoint', () => {
  let text = (unit: 'km' | 'nm') => freePointPlace(freePoint(50.7, 6.186), WAYPOINTS, unit);
  expect(text('km')).toBe('14\u00a0km · 055° from Eupen');
  applyLocaleSetting('de');
  expect(text('nm')).toBe('7,3\u00a0nm · 055° von Eupen');
});

it('compares the distances on the ground and not in degrees', () => {
  let waypoints = [waypoint('North', 60.6, 10), waypoint('East', 60, 11)];
  expect(freePointPlace(freePoint(60, 10), waypoints, 'km')).toBe('56\u00a0km · 270° from East');
});

it('finds a waypoint on the other side of the antimeridian', () => {
  let waypoints = [waypoint('West', 0, 179.9), waypoint('Far', 0, -170)];
  expect(freePointPlace(freePoint(0, -179.9), waypoints, 'km')).toBe('22\u00a0km · 090° from West');
});

it('shows the coordinates without waypoints', () => {
  let text = freePointPlace(freePoint(50.123456, -6.1), [], 'km');
  expect(text).toBe('50.12346°, -6.10000°');
});

it('has no text for a waypoint', () => {
  expect(freePointPlace({ target: AACHEN }, WAYPOINTS, 'km')).toBeNull();
});
