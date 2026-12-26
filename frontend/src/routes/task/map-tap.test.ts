import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { expect, it } from 'vitest';

import { pixelsPerMeter } from '#lib/map/trail.js';
import { WAYPOINT_KIND } from '#lib/waypoints.js';
import { findTapTarget } from './map-tap';

const ZOOM = 9;
/** The length of one CSS pixel at `ZOOM` on the ground, in degrees of latitude. */
const PIXEL = 1 / (pixelsPerMeter(50, ZOOM) * 111_229);

/** Returns the latitude and the longitude at this distance north of a common place. */
function north(pixels: number): [latitude: number, longitude: number] {
  return [50 + pixels * PIXEL, 6];
}

function waypoint(name: string, pixels: number, kind: number = WAYPOINT_KIND.WAYPOINT) {
  let [latitude, longitude] = north(pixels);
  let rest = { sourceName: 'local.cup', kind, elevationMeters: 190, frequency: '', notes: '' };
  return {
    type: 'Feature',
    geometry: { type: 'Point', coordinates: [longitude, latitude] },
    properties: { id: name, name, ...rest },
  } satisfies WaypointFeature;
}

/** Returns task points at these distances north of the common place. */
function task(...pixels: number[]): TaskPoint[] {
  return pixels.map((distance, id) => {
    let [latitudeDegrees, longitudeDegrees] = north(distance);
    let target = { name: `Point ${id}`, latitudeDegrees, longitudeDegrees, elevationMeters: 0 };
    return { id, target: { type: 'waypoint', ...target } };
  });
}

/** Returns the target of a tap at this distance north of the common place. */
function tap(pixels: number, points: TaskPoint[], waypoints: WaypointFeature[], zoom = ZOOM) {
  let [latitude, longitude] = north(pixels);
  let target = findTapTarget([longitude, latitude], zoom, points, waypoints);
  return target && ('indexes' in target ? target.indexes : target.waypoint.properties.name);
}

it('finds the nearest waypoint within 24 pixels', () => {
  let waypoints = [waypoint('A', 0), waypoint('B', 30)];
  expect(tap(14, [], waypoints)).toBe('A');
  expect(tap(16, [], waypoints)).toBe('B');
  expect(tap(-23.9, [], waypoints)).toBe('A');
  expect(tap(-24.1, [], waypoints)).toBeNull();
});

it('finds the point below its circle before a waypoint', () => {
  let points = task(0, 200);
  let waypoints = [waypoint('Hidden', 15), waypoint('Beside', 22)];
  expect(tap(17, points, waypoints)).toEqual([0]);
  expect(tap(19, points, waypoints)).toBe('Beside');
});

it('finds a point also at its waypoint next to the circle', () => {
  let points = task(0, 200);
  expect(tap(-22, points, [waypoint('A', 0)])).toEqual([0]);
  expect(tap(-22, points, [])).toBeNull();
});

it('returns all points of a shared circle in the order of the task', () => {
  let points = task(0, 200, 5, 0);
  expect(tap(1, points, [])).toEqual([0, 2, 3]);
  // The waypoint of a point that is not the first one of the circle.
  expect(tap(26, points, [waypoint('B', 5)])).toEqual([0, 2, 3]);
});

it('finds the nearest of two circles that overlap', () => {
  expect(tap(16, task(0, 30), [])).toEqual([1]);
  expect(tap(14, task(0, 30), [])).toEqual([0]);
});

it('finds only the waypoints that the map shows', () => {
  let [hill, airfield] = [WAYPOINT_KIND.MOUNTAIN_TOP, WAYPOINT_KIND.GLIDING_AIRFIELD];
  let waypoints = [waypoint('Hill', 0, hill), waypoint('Airfield', 1, airfield)];
  expect(tap(0, [], waypoints, 6)).toBe('Hill');
  expect(tap(0, [], waypoints, 5.9)).toBe('Airfield');
});
