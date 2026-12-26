import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { describe, expect, it } from 'vitest';

import { legLabels, pointGroups, pointLabels } from './task-labels';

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

  it('keeps the dragged point in a circle of its own until it is at the place of another point', () => {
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

describe('pointLabels() during a drag', () => {
  it('marks the dragged point and shows no name for a place without a waypoint', () => {
    let points = task(AACHEN, MARBURG);
    let target = { type: 'mapPosition', latitudeDegrees: 51, longitudeDegrees: 7 } as const;
    let { features } = pointLabels([points[0], { id: 1, target }], 8, 1);
    expect(features.map(({ properties }) => properties)).toEqual([
      { symbol: 'S', name: 'Aachen' },
      { symbol: 'F', name: '', dragged: true },
    ]);
    expect(features[1].geometry.coordinates).toEqual([7, 51]);
  });
});

describe('legLabels()', () => {
  it('shows the length and the share in the middle of the drawn line', () => {
    let points = task(AACHEN, MARBURG, ['North', 60, 8.817]);
    let { features } = legLabels(points, 'km');
    expect(features.map(({ properties }) => properties)).toEqual([
      { text: '185\u00a0km · 15\u00a0%' },
      { text: '1016\u00a0km · 85\u00a0%' },
    ]);
    let [longitude, latitude] = features[1].geometry.coordinates;
    expect(longitude).toBeCloseTo(8.817, 9);
    // The map draws the north larger than the south, so this is not 55.439.
    expect(latitude).toBeCloseTo(55.704127, 6);
  });

  it('leaves out a leg without a length', () => {
    expect(legLabels(task(AACHEN, AACHEN, MARBURG), 'km').features).toHaveLength(1);
    expect(legLabels(task(AACHEN), 'km').features).toEqual([]);
  });

  it('stays on a leg across the antimeridian', () => {
    let { features } = legLabels(task(['West', 50, 179], ['East', 50, -179]), 'km');
    expect(features[0].geometry.coordinates[0]).toBeCloseTo(180, 9);
  });
});
