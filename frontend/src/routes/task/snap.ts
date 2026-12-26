import type { Position } from 'geojson';
import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { HIT_RADIUS_PIXELS } from '#lib/map/hit-radius.js';
import { areAtSamePlace, waypointTarget } from '#lib/navigation-target.js';
import { findWaypoint, screenDistances } from './map-tap';

/** The start and the finish attract each other within this distance, in CSS pixels. */
const CLOSE_RADIUS = 16;
/** A point keeps its place until another one is nearer by this distance, in CSS pixels. */
const HOLD_DISTANCE = 8;

/** Why a dragged point has no new place. */
export type SnapProblem = 'noWaypoint' | 'previousPoint' | 'nextPoint';

type Options = {
  waypoints: WaypointFeature[];
  /** The place that the point has now, or `null` when it is beside all waypoints. */
  held: NavigationTarget | null;
  /** The points before and after the dragged one. */
  previous?: NavigationTarget;
  next?: NavigationTarget;
  /** The finish for a dragged start, and the start for a dragged finish. */
  otherEnd?: NavigationTarget;
};

/**
 * Finds the place for a dragged point at a position on a map without tilt.
 *
 * The other end of the task wins over all waypoints, so that a drag can close the task. Otherwise, the
 * nearest waypoint within `HIT_RADIUS_PIXELS` counts. The point does not change its place for a
 * small move of the finger. Two points that follow each other must not be at the same place.
 */
export function snapPoint(
  position: Position,
  zoom: number,
  { waypoints, held, previous, next, otherEnd }: Options,
): { target: NavigationTarget } | { problem: SnapProblem } {
  let pixels = screenDistances(position, zoom);
  let distance = (target: NavigationTarget) =>
    'latitudeDegrees' in target
      ? pixels([target.longitudeDegrees, target.latitudeDegrees])
      : Infinity;

  let target = otherEnd ?? null;
  if (!target || distance(target) > CLOSE_RADIUS) {
    let waypoint = findWaypoint(position, zoom, waypoints);
    target = waypoint && waypointTarget(waypoint);
    let nearest = target ? distance(target) : HIT_RADIUS_PIXELS;
    if (held && distance(held) < nearest + HOLD_DISTANCE) return { target: held };
  }
  if (!target) return { problem: 'noWaypoint' };
  if (previous && areAtSamePlace(previous, target)) return { problem: 'previousPoint' };
  if (next && areAtSamePlace(next, target)) return { problem: 'nextPoint' };
  return { target };
}
