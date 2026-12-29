import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { describe, expect, it } from 'vitest';

import { RACING_ZONES, zoneFixture } from '#lib/task/zones.fixture.js';
import { legDots, legLabels, pointGroups, pointLabels } from './task-labels';

/** The distances of these zones end at the center of the finish. */
const ZONES = { ...RACING_ZONES, finish: zoneFixture() };

/** Returns points with these names, latitudes, and longitudes. */
function task(...places: [name: string, latitude: number, longitude: number][]): TaskPoint[] {
  return places.map(([name, latitudeDegrees, longitudeDegrees], id) => ({
    id,
    target: { type: 'waypoint', name, latitudeDegrees, longitudeDegrees, elevationMeters: 0 },
  }));
}

const AACHEN: [string, number, number] = ['Aachen', 50.823, 6.186];
/** 2.9 km north of `AACHEN`. */
const NEAR_AACHEN: [string, number, number] = ['Alsdorf', 50.849, 6.186];
const MARBURG: [string, number, number] = ['Marburg', 50.878, 8.817];
const PADERBORN: [string, number, number] = ['Paderborn', 51.688, 8.774];

describe('pointGroups()', () => {
  it('puts the points at the same place into one group', () => {
    let points = task(AACHEN, MARBURG, PADERBORN, MARBURG, AACHEN);
    expect(pointGroups(points, 12)).toEqual([[0, 4], [1, 3], [2]]);
  });

  it('joins near points only while their circles hide each other', () => {
    let points = task(AACHEN, MARBURG, NEAR_AACHEN);
    // The distance is 15 pixels at zoom 8, and 30 pixels at zoom 9.
    expect(pointGroups(points, 8)).toEqual([[0, 2], [1]]);
    expect(pointGroups(points, 9)).toEqual([[0], [1], [2]]);
  });

  it('keeps the groups for small changes of the zoom', () => {
    let points = task(AACHEN, NEAR_AACHEN);
    // The distance is 19.6 pixels at zoom 8.38, but the groups are those of zoom 8.5.
    expect(pointGroups(points, 8.37)).toEqual([[0, 1]]);
    expect(pointGroups(points, 8.38)).toEqual([[0], [1]]);
  });

  it('keeps the marked point in a circle of its own until it is at the place of another point', () => {
    let points = task(AACHEN, MARBURG, NEAR_AACHEN);
    expect(pointGroups(points, 8, 0)).toEqual([[0], [1], [2]]);
    expect(pointGroups(points, 8, 2)).toEqual([[0], [1], [2]]);
    expect(pointGroups(points, 8, 1)).toEqual([[0, 2], [1]]);
    let closed = task(AACHEN, NEAR_AACHEN, MARBURG, AACHEN);
    expect(pointGroups(closed, 8, 3)).toEqual([[0, 1, 3], [2]]);
    expect(pointGroups(closed, 8, 0)).toEqual([[0, 3], [1], [2]]);
  });

  it('has no group without points', () => {
    expect(pointGroups([], 8)).toEqual([]);
  });
});

describe('pointLabels()', () => {
  it('shows the roles of a group and each name only once', () => {
    let points = task(AACHEN, MARBURG, NEAR_AACHEN, AACHEN);
    expect(pointLabels(points, 8).features).toEqual([
      {
        type: 'Feature',
        geometry: { type: 'Point', coordinates: [6.186, 50.823] },
        properties: { symbol: 'S/2/F', name: 'Aachen / Alsdorf' },
      },
      {
        type: 'Feature',
        geometry: { type: 'Point', coordinates: [8.817, 50.878] },
        properties: { symbol: '1', name: 'Marburg' },
      },
    ]);
  });
});

describe('pointLabels() with a marked point', () => {
  it('marks the point and shows no name for a place without a waypoint', () => {
    let points = task(AACHEN, MARBURG);
    let target = { type: 'mapPosition', latitudeDegrees: 51, longitudeDegrees: 7 } as const;
    let { features } = pointLabels([points[0], { id: 1, target }], 8, 1);
    expect(features.map(({ properties }) => properties)).toEqual([
      { symbol: 'S', name: 'Aachen' },
      { symbol: 'F', name: '', marked: true },
    ]);
    expect(features[1].geometry.coordinates).toEqual([7, 51]);
  });
});

describe('legLabels()', () => {
  it('shows the length and the share in the middle of the drawn line', () => {
    let points = task(AACHEN, MARBURG, ['North', 60, 8.817]);
    let { features } = legLabels(points, ZONES, 'km');
    expect(features.map(({ properties }) => properties)).toEqual([
      { text: '185\u00a0km · 15\u00a0%' },
      { text: '1016\u00a0km · 85\u00a0%' },
    ]);
    let [longitude, latitude] = features[1].geometry.coordinates;
    expect(longitude).toBeCloseTo(8.817, 9);
    // The map draws the north larger than the south, so this is not 55.439.
    expect(latitude).toBeCloseTo(55.704127, 6);
  });

  it('ends the last leg at the edge of the finish cylinder', () => {
    let finish = zoneFixture({ r1Meters: 5_000, distanceToEdge: true });
    let labels = (points: TaskPoint[]) =>
      legLabels(points, { ...ZONES, finish }, 'km').features.map(
        ({ properties }) => properties!.text,
      );
    expect(labels(task(AACHEN, MARBURG))).toEqual(['180\u00a0km · 100\u00a0%']);
    expect(labels(task(MARBURG, AACHEN, NEAR_AACHEN)).at(-1)).toBe('0.0\u00a0km · 0\u00a0%');
  });

  it('leaves out a leg without a length', () => {
    expect(legLabels(task(AACHEN, AACHEN, MARBURG), ZONES, 'km').features).toHaveLength(1);
    expect(legLabels(task(AACHEN), ZONES, 'km').features).toEqual([]);
  });

  it('stays on a leg across the antimeridian', () => {
    let points = task(['West', 50, 179], ['East', 50, -179]);
    let { features } = legLabels(points, ZONES, 'km');
    expect(features[0].geometry.coordinates[0]).toBeCloseTo(180, 9);
  });
});

describe('legDots()', () => {
  let legs = (points: TaskPoint[], zoom: number) => legDots(points, zoom).map(({ leg }) => leg);

  it('puts a dot into the middle of each drawn leg', () => {
    let points = task(AACHEN, MARBURG, ['North', 60, 8.817]);
    let dots = legDots(points, 8);
    let labels = legLabels(points, ZONES, 'km').features;
    expect(dots).toEqual([
      { leg: 0, position: labels[0].geometry.coordinates },
      { leg: 1, position: labels[1].geometry.coordinates },
    ]);
    expect(legDots(points.slice(0, 1), 8)).toEqual([]);
  });

  it('leaves out a dot that would touch a circle', () => {
    // The leg has a length of 60 pixels at zoom 10, and of 71 pixels at zoom 10.25.
    let points = task(AACHEN, NEAR_AACHEN);
    expect(legs(points, 10)).toEqual([]);
    expect(legs(points, 10.25)).toEqual([0]);
    // The circle of a point that is not on this leg also counts.
    let [east, west]: [string, number, number][] = [
      ['East', 50.823, 7],
      ['West', 50.823, 5.372],
    ];
    expect(legs(task(east, west, AACHEN), 8)).toEqual([1]);
  });

  it('shows the dot of the last leg when several dots are at the same place', () => {
    expect(legs(task(AACHEN, MARBURG, AACHEN), 8)).toEqual([1]);
    expect(legs(task(AACHEN, MARBURG, AACHEN, PADERBORN), 8)).toEqual([1, 2]);
    // The dots are 7 pixels away from each other at zoom 8, and 30 pixels at zoom 10.
    expect(legs(task(AACHEN, MARBURG, NEAR_AACHEN), 8)).toEqual([1]);
    expect(legs(task(AACHEN, MARBURG, NEAR_AACHEN), 10)).toEqual([0, 1]);
  });

  it('ignores a later dot that does not show', () => {
    // At zoom 9, the dots are 36 and 31 pixels away from the circle of the start.
    let points = task(AACHEN, ['North', 50.8854, 6.186], ['South', 50.8143, 6.186]);
    expect(legs(points, 9)).toEqual([0]);
  });
});
