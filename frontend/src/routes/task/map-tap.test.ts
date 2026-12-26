import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { expect, it } from 'vitest';

import { WAYPOINT_KIND } from '#lib/waypoints.js';
import { findHandle, findTapTarget } from './map-tap';
import { north, task, waypoint, ZOOM } from './map-tap.fixture';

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
  let waypoints = [waypoint('Airfield', 0, WAYPOINT_KIND.GLIDING_AIRFIELD)];
  expect(tap(0, [], waypoints, 6)).toBe('Airfield');
  expect(tap(0, [], waypoints, 5.9)).toBeNull();
  expect(tap(0, task(0), waypoints, 5.9)).toEqual([0]);
});

it('finds the nearest circle or dot within 24 pixels', () => {
  let handle = (pixels: number, points: TaskPoint[], dots = true) => {
    let [latitude, longitude] = north(pixels);
    let found = findHandle([longitude, latitude], ZOOM, points, { dots });
    return found && ('indexes' in found ? found.indexes : `leg ${found.leg}`);
  };
  expect(handle(23.9, task(0, 200))).toEqual([0]);
  expect(handle(24.1, task(0, 200))).toBeNull();
  expect(handle(16, task(0, 30, 200))).toEqual([1]);
  expect(handle(-20, task(0, 200, 0))).toEqual([0, 2]);
  expect(handle(0, [])).toBeNull();

  expect(handle(77, task(0, 200))).toBe('leg 0');
  expect(handle(75, task(0, 200))).toBeNull();
  expect(handle(100, task(0, 200), false)).toBeNull();
  expect(handle(100, task(0, 200, 0))).toBe('leg 1');
  // The dot is 35 pixels away from both circles.
  expect(handle(17, task(0, 70))).toEqual([0]);
  expect(handle(18, task(0, 70))).toBe('leg 0');
});
