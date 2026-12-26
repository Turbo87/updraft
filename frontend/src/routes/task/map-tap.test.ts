import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { describe, expect, it } from 'vitest';

import { WAYPOINT_KIND } from '#lib/waypoints.js';
import { findEditTarget, findHandle, findTapTarget } from './map-tap';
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

it('finds a point also beside its circle, unless a waypoint is nearer', () => {
  let points = task(0, 200);
  expect(tap(-22, points, [waypoint('A', 0)])).toEqual([0]);
  // A free point has no waypoint at its place.
  expect(tap(-23.9, points, [])).toEqual([0]);
  expect(tap(-24.1, points, [])).toBeNull();
  expect(tap(-22, points, [waypoint('Beside', -43)])).toBe('Beside');
  expect(tap(-22, points, [waypoint('Beside', -45)])).toEqual([0]);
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
    let found = findHandle([longitude, latitude], ZOOM, points, { dots, markedId: null });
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

describe('findEditTarget()', () => {
  function tap(
    pixels: number,
    points: TaskPoint[],
    waypoints: WaypointFeature[],
    { dots = true, markedId = null as number | null } = {},
  ) {
    let [latitude, longitude] = north(pixels);
    let options = { dots, markedId };
    let target = findEditTarget([longitude, latitude], ZOOM, points, waypoints, options);
    if (!target) return null;
    if ('waypoint' in target) return target.waypoint.properties.name;
    return 'leg' in target ? `leg ${target.leg}` : target.indexes;
  }

  it('finds the nearest of the circles, the dots, and the waypoints', () => {
    // The dot is at 100 pixels.
    let points = task(0, 200);
    let waypoints = [waypoint('A', 30), waypoint('B', 80)];
    expect(tap(14, points, waypoints)).toEqual([0]);
    expect(tap(19, points, waypoints)).toBe('A');
    expect(tap(-20, points, waypoints)).toEqual([0]);
    expect(tap(89, points, waypoints)).toBe('B');
    expect(tap(110, points, waypoints)).toBe('leg 0');
    expect(tap(55, points, waypoints)).toBeNull();
    // The dot is 15 pixels away, and the circle with its waypoint 20 pixels.
    expect(tap(20, task(0, 70), [waypoint('A', 0)])).toBe('leg 0');
    expect(tap(89, points, waypoints, { dots: false })).toBe('B');
    expect(tap(105, points, waypoints, { dots: false })).toBeNull();
  });

  it('finds a circle and a dot before a waypoint below them', () => {
    let points = task(0, 200);
    expect(tap(17, points, [waypoint('A', 17)])).toEqual([0]);
    expect(tap(19, points, [waypoint('A', 19)])).toBe('A');
    expect(tap(110, points, [waypoint('A', 110)])).toBe('leg 0');
    expect(tap(112, points, [waypoint('A', 112)])).toBe('A');
  });

  it('finds the circle of a marked point beside a near one', () => {
    let points = task(0, 15, 200);
    expect(tap(15, points, [])).toEqual([0, 1]);
    expect(tap(15, points, [], { markedId: 1 })).toEqual([1]);
    // The circle of the marked point is above the other one, also where the other one is nearer.
    expect(tap(5, points, [], { markedId: 1 })).toEqual([1]);
    expect(tap(-4, points, [], { markedId: 1 })).toEqual([0]);
    // The waypoint of the marked point is next to its circle.
    expect(tap(36, points, [waypoint('A', 15)], { markedId: 1 })).toEqual([1]);
  });
});
