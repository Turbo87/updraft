import type { Position } from 'geojson';
import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { HIT_RADIUS_PIXELS, screenDistances } from '#lib/map/hit-radius.js';
import { areAtSamePlace, waypointTarget } from '#lib/navigation-target.js';
import { findWaypoint } from './map-tap';

/** The start and the finish attract each other within this distance, in CSS pixels. */
const CLOSE_RADIUS = 16;
/** A point stays at its waypoint until another one is nearer by this distance, in CSS pixels. */
const HOLD_DISTANCE = 8;

/** Why a point has no place at a position. With `noWaypoint`, a drag can still make a free point. */
export type SnapProblem = 'noWaypoint' | 'previousPoint' | 'nextPoint';

type Options = {
  waypoints: WaypointFeature[];
  /** Places of the task that attract the point as waypoints do. */
  others: NavigationTarget[];
  /** The place that attracted the point last, or `null` when it is beside all of them. */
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
 * nearest waypoint or task point within `HIT_RADIUS_PIXELS` counts. The point does not leave its place
 * for a small move of the finger. Two points that follow each other must not be at the same place.
 */
export function snapPoint(
  position: Position,
  zoom: number,
  { waypoints, others, held, previous, next, otherEnd }: Options,
): { target: NavigationTarget } | { problem: SnapProblem } {
  let pixels = screenDistances(position, zoom);
  let distance = (target: NavigationTarget) =>
    'latitudeDegrees' in target
      ? pixels([target.longitudeDegrees, target.latitudeDegrees])
      : Infinity;

  let target = otherEnd ?? null;
  if (!target || distance(target) > CLOSE_RADIUS) {
    let waypoint = findWaypoint(position, zoom, waypoints);
    let places = waypoint ? [waypointTarget(waypoint), ...others] : others;
    let nearest = HIT_RADIUS_PIXELS;
    target = null;
    for (let place of places) {
      if (distance(place) < nearest) [target, nearest] = [place, distance(place)];
    }
    if (held && distance(held) < nearest + HOLD_DISTANCE) return { target: held };
  }
  let [longitudeDegrees, latitudeDegrees] = position;
  let place = target ?? { type: 'mapPosition', latitudeDegrees, longitudeDegrees };
  if (previous && areAtSamePlace(previous, place)) return { problem: 'previousPoint' };
  if (next && areAtSamePlace(next, place)) return { problem: 'nextPoint' };
  return target ? { target } : { problem: 'noWaypoint' };
}
