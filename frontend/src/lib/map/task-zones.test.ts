import type { LineString, Polygon, Position } from 'geojson';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { describe, expect, it } from 'vitest';

import { legBetween } from '#lib/task/legs.js';
import { RACING_ZONES } from '#lib/task/zones.fixture.js';
import { zoneAxis, zoneFeatures } from './task-zones';

function task(...places: Position[]): TaskPoint[] {
  return places.map(([longitudeDegrees, latitudeDegrees], id) => {
    let target = { name: `Point ${id}`, latitudeDegrees, longitudeDegrees, elevationMeters: 0 };
    return { id, target: { type: 'waypoint', ...target } };
  });
}

/** Rounds a direction to 0.001°, so that rounding errors do not matter. */
function roundDegrees(degrees: number): number {
  return (Math.round(degrees * 1000) % 360_000) / 1000;
}

describe('zoneAxis()', () => {
  function axes(...places: Position[]) {
    let points = task(...places);
    return points.map((_, index) => {
      let axis = zoneAxis(points, index);
      return axis === null ? null : roundDegrees(axis);
    });
  }

  it('points away from both legs', () => {
    expect(axes([7, 50], [8, 50], [8, 51])).toEqual([269.617, 135.192, 0]);
    expect(axes([7, 50], [8, 50], [8, 49])).toEqual([269.617, 45.192, 180]);
    expect(axes([7, 50], [7, 51], [7, 50])).toEqual([180, 0, 180]);
    expect(axes([179, 0], [-180, 0], [-180, 1])).toEqual([270, 135, 0]);
  });

  it('points to the left of the course when the legs are in a straight line', () => {
    expect(axes([7, 49], [7, 50], [7, 51])).toEqual([180, 270, 0]);
    expect(axes([7, 51], [7, 50], [7, 49])).toEqual([0, 90, 180]);
    expect(axes([6, 0], [7, 0], [8, 0])).toEqual([270, 0, 90]);
  });

  it('skips neighbors at the same place', () => {
    let [a, b] = [
      [7, 50],
      [8, 50],
    ];
    expect(axes(a, a, b)).toEqual([269.617, 269.617, 90.383]);
    expect(axes(a, b, b, a)).toEqual([269.617, 90.383, 90.383, 269.617]);
  });

  it('has no direction without another place', () => {
    expect(axes([7, 50])).toEqual([null]);
    expect(axes([7, 50], [7, 50], [7, 50])).toEqual([null, null, null]);
  });
});

describe('zoneFeatures()', () => {
  function geometries(...places: Position[]) {
    let { features } = zoneFeatures(task(...places), RACING_ZONES, null);
    return features.map(({ geometry }) => geometry);
  }

  /** Returns the distance and the direction of a position from a center. */
  function polar(center: Position, position: Position): [meters: number, degrees: number] {
    let { distanceMeters, bearingDegrees } = legBetween(center, position);
    return [distanceMeters, bearingDegrees];
  }
  let near = (meters: number, degrees: number) => [
    expect.closeTo(meters, 3),
    expect.closeTo(degrees, 3),
  ];

  it('draws the start line at a right angle to the first leg', () => {
    let start = [7, 50];
    let [line] = geometries(start, [8, 50]);
    if (line.type !== 'LineString') throw new Error('The start is not a line');
    let [left, middle, right] = line.coordinates;
    expect(polar(start, left)).toEqual(near(10_000, 179.617));
    expect(middle).toEqual(start);
    expect(polar(start, right)).toEqual(near(10_000, 359.617));
  });

  /** Returns the directions of the corners that an outline has at a distance from its center. */
  function cornersAt(meters: number, center: Position, geometry: LineString | Polygon) {
    if (geometry.type !== 'Polygon') throw new Error('The zone is not a polygon');
    let [ring, ...holes] = geometry.coordinates;
    expect(holes).toEqual([]);
    expect(ring.at(-1)).toEqual(ring[0]);
    let corners = ring.slice(0, -1).map((position) => polar(center, position));
    return corners
      .filter(([distance]) => Math.abs(distance - meters) < 0.001)
      .map(([, degrees]) => roundDegrees(degrees));
  }
  /** Returns the directions of an arc with a corner for each 3°, clockwise from the first one. */
  function arc(from: number, degrees: number) {
    return Array.from({ length: degrees / 3 + 1 }, (_, step) => (from + step * 3) % 360);
  }

  it('draws a keyhole as one ring', () => {
    let turnpoint = [180, 0];
    let [, keyhole] = geometries([179, 0], turnpoint, [-180, 1]);
    expect(cornersAt(10_000, turnpoint, keyhole)).toEqual(arc(90, 90));
    expect(cornersAt(500, turnpoint, keyhole)).toEqual(arc(180, 270));
    // The ring does not go around the world.
    let longitudes = (keyhole as Polygon).coordinates[0].map(([longitude]) => longitude);
    for (let longitude of longitudes) expect(Math.abs(longitude - 180)).toBeLessThan(0.1);
  });

  it('draws the finish as a cylinder', () => {
    let finish = [8, 50];
    let [, cylinder] = geometries([7, 50], finish);
    expect(cornersAt(5_000, finish, cylinder)).toEqual(arc(0, 360));
  });

  it('draws no line and no sector without a direction', () => {
    expect(geometries([7, 50])).toEqual([]);

    let place = [7, 50];
    let [turnpoint, finish] = geometries(place, place, place);
    expect(cornersAt(500, place, turnpoint)).toEqual(arc(0, 360));
    expect(cornersAt(5_000, place, finish)).toEqual(arc(0, 360));
  });
});
