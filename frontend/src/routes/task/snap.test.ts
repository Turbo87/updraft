import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';

import { expect, it } from 'vitest';

import { waypointTarget } from '#lib/navigation-target.js';
import { north, task, waypoint, ZOOM } from './map-tap.fixture';
import { snapPoint } from './snap';

const A = waypoint('A', 0);
const B = waypoint('B', 60);

/** Returns the name of the place, or the problem, for a point at this distance north of `A`. */
function snap(pixels: number, options: Partial<Parameters<typeof snapPoint>[2]> = {}) {
  let [latitude, longitude] = north(pixels);
  let result = snapPoint([longitude, latitude], ZOOM, {
    waypoints: [A, B],
    others: [],
    held: null,
    ...options,
  });
  if ('problem' in result) return result.problem;
  return result.target.type === 'waypoint' ? result.target.name : result.target.type;
}

function targetAt(pixels: number): NavigationTarget {
  return task(pixels)[0].target;
}

it('snaps to the nearest waypoint within 24 pixels', () => {
  expect(snap(23.9)).toBe('A');
  expect(snap(24.1)).toBe('noWaypoint');
  expect(snap(37)).toBe('B');
});

it('keeps its place until the point is 32 pixels away', () => {
  let held = waypointTarget(A);
  expect(snap(31.9, { held })).toBe('A');
  expect(snap(32.1, { held })).toBe('noWaypoint');
});

it('changes to another waypoint that is nearer by 8 pixels', () => {
  let waypoints = [A, waypoint('Near', 20)];
  let held = waypointTarget(A);
  expect(snap(13.9, { waypoints, held })).toBe('A');
  expect(snap(14.1, { waypoints, held })).toBe('Near');
  expect(snap(5.9, { waypoints, held: waypointTarget(waypoints[1]) })).toBe('A');
});

it('snaps to the place of another task point as to a waypoint', () => {
  let [latitudeDegrees, longitudeDegrees] = north(30);
  let free = { type: 'mapPosition', latitudeDegrees, longitudeDegrees } as const;
  let options = { others: [free, targetAt(-40)] };
  expect(snap(14, options)).toBe('A');
  expect(snap(16, options)).toBe('mapPosition');
  expect(snap(-21, options)).toBe('Point 0');
  expect(snap(-65, options)).toBe('noWaypoint');
  expect(snap(14.1, { ...options, held: waypointTarget(A) })).toBe('A');
  expect(snap(10.9, { ...options, held: free })).toBe('A');
  expect(snap(11.1, { ...options, held: free })).toBe('mapPosition');
  expect(snap(16, { ...options, previous: free })).toBe('previousPoint');
});

it('does not put a free point at the place of a neighbor', () => {
  // At this zoom, both places have the same coordinates within the tolerance of 11 m.
  let [latitude, longitude] = north(0.02);
  let options = { waypoints: [], others: [], held: null };
  let snapped = snapPoint([longitude, latitude], 18, { ...options, previous: targetAt(0) });
  expect(snapped).toEqual({ problem: 'previousPoint' });
});

it('prefers the other end of the task within 16 pixels', () => {
  let options = { otherEnd: targetAt(20), held: waypointTarget(A) };
  expect(snap(4.1, options)).toBe('Point 0');
  expect(snap(3.9, options)).toBe('A');
  // The other end does not have to be in the waypoint data.
  expect(snap(4.1, { ...options, waypoints: [] })).toBe('Point 0');
});

it('does not snap to the place of a neighbor', () => {
  expect(snap(1, { previous: targetAt(0) })).toBe('previousPoint');
  expect(snap(1, { next: targetAt(0) })).toBe('nextPoint');
  expect(snap(59, { previous: targetAt(0), next: targetAt(100) })).toBe('B');
  // The point before the finish can be at the place of the start.
  expect(snap(1, { previous: targetAt(0), otherEnd: targetAt(0) })).toBe('previousPoint');
});
