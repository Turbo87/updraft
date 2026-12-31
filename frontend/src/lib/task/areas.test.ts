import { expect, it } from 'vitest';

import { areaEdges, areaIndex, areasAt } from './areas.js';
import { AAT_RULES, AAT_ZONES, RACING_RULES, zoneFixture } from './zones.fixture.js';

/** Returns an AAT with a point at each of these latitudes. The areas have a radius of 20 km. */
function aat(...latitudes: number[]) {
  let points = latitudes.map((latitudeDegrees, index) => ({
    id: index + 10,
    target: { type: 'mapPosition' as const, latitudeDegrees, longitudeDegrees: 7 },
  }));
  return { points, rules: AAT_RULES, zones: AAT_ZONES };
}

function at(latitudeDegrees: number, longitudeDegrees = 7) {
  return { latitudeDegrees, longitudeDegrees };
}

it('finds an area by the ID of its point', () => {
  let task = aat(50, 51, 51.3, 50);
  expect(['10', '11', '12', '13', '14', 'x'].map((id) => areaIndex(task, id))).toEqual([
    null,
    1,
    2,
    null,
    null,
    null,
  ]);
  expect(areaIndex({ ...task, rules: RACING_RULES }, '11')).toBeNull();
});

it('finds each area that contains a position', () => {
  let task = aat(50, 51, 51.3, 50);
  // The areas overlap, because their centers are 33 km apart.
  expect(areasAt(task, at(51.15))).toEqual([1, 2]);
  expect(areasAt(task, at(51.4))).toEqual([2]);
  expect(areasAt(task, at(50))).toEqual([]);
  expect(areasAt({ ...task, rules: RACING_RULES }, at(51))).toEqual([]);
});

it('uses the shape and the direction of a sector', () => {
  let task = aat(50, 51, 50);
  let sector = zoneFixture({ r1Meters: 20_000, a1Degrees: 45, r2Meters: 5_000 });
  let points = task.points.map((point, index) =>
    index === 1 ? { ...point, zone: sector } : point,
  );
  // The sector opens to the north, and its hole has a radius of 5 km.
  expect(areasAt({ ...task, points }, at(51.1))).toEqual([1]);
  expect(areasAt({ ...task, points }, at(51.02))).toEqual([]);
  expect(areasAt({ ...task, points }, at(50.9))).toEqual([]);
});

it('has no edge and no place without a direction of a sector', () => {
  let task = aat(50, 50, 50);
  let sector = zoneFixture({ r1Meters: 20_000, a1Degrees: 45 });
  let points = task.points.map((point) => ({ ...point, zone: sector }));
  expect(areaEdges({ ...task, points }, 1)).toEqual([]);
  expect(areasAt({ ...task, points }, at(50.1))).toEqual([]);
});

it('shows the edge of an open sector where the map ends it', () => {
  let task = aat(50, 51, 50);
  let sector = zoneFixture({ r1Meters: null, a1Degrees: 45 });
  let points = task.points.map((point) => ({ ...point, zone: sector }));
  let latitudes = areaEdges({ ...task, points }, 1)
    .flat()
    .map(([, latitude]) => latitude);
  expect(Math.max(...latitudes)).toBeCloseTo(51.09, 2);
  expect(areasAt({ ...task, points }, at(52))).toEqual([1]);
});
