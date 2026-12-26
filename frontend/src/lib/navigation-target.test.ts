import { expect, it } from 'vitest';

import { areAtSamePlace, targetsMatch, waypointTarget } from './navigation-target';

it('matches fixed target snapshots by name and coordinate tolerance', () => {
  let target = {
    type: 'waypoint' as const,
    name: 'Home',
    latitudeDegrees: 50,
    longitudeDegrees: 6,
    elevationMeters: 100,
  };
  expect(targetsMatch(target, { ...target, latitudeDegrees: 50.00009, elevationMeters: 200 })).toBe(
    true,
  );
  expect(targetsMatch(target, { ...target, latitudeDegrees: 50.00011 })).toBe(false);
  expect(targetsMatch(target, { ...target, longitudeDegrees: 6.00011 })).toBe(false);
  expect(targetsMatch(target, { ...target, name: 'Alternate' })).toBe(false);
  expect(
    targetsMatch(target, { type: 'mapPosition', latitudeDegrees: 50, longitudeDegrees: 6 }),
  ).toBe(false);
  expect(
    targetsMatch(
      { type: 'mapPosition', latitudeDegrees: 0, longitudeDegrees: -180 },
      { type: 'mapPosition', latitudeDegrees: 0, longitudeDegrees: 180 },
    ),
  ).toBe(true);
});

it('matches traffic by full ID', () => {
  let target = { type: 'traffic' as const, id: 'ABC123' };
  expect(targetsMatch(target, { ...target })).toBe(true);
  expect(targetsMatch(target, { ...target, id: 'random:ABC123' })).toBe(false);
});

it('compares only the places of waypoints and positions', () => {
  let place = { latitudeDegrees: 50, longitudeDegrees: 6 };
  let home = { type: 'waypoint' as const, name: 'Home', elevationMeters: 100, ...place };
  expect(areAtSamePlace(home, { ...home, name: 'Alternate' })).toBe(true);
  expect(areAtSamePlace(home, { ...home, latitudeDegrees: 50.00011 })).toBe(false);
  expect(areAtSamePlace(home, { type: 'traffic', id: 'ABC123' })).toBe(false);
});

it('stores the elevation from the file, so that the target follows the terrain', () => {
  let target = waypointTarget({
    type: 'Feature',
    geometry: { type: 'Point', coordinates: [28.39, -26.08] },
    properties: {
      id: '1:0:0',
      sourceName: 'local.cup',
      name: 'Field',
      kind: 2,
      elevationMeters: 0,
      terrainElevationMeters: 1649.2,
      frequency: '',
      notes: '',
    },
  });
  expect(target).toHaveProperty('elevationMeters', 0);
});
