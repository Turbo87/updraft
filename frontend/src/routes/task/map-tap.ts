import type { Position } from 'geojson';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { HIT_RADIUS_PIXELS, hitRadiusMeters } from '#lib/map/hit-radius.js';
import { POINT_CIRCLE_EDGE, POINT_CIRCLE_RADIUS, pointGroups } from '#lib/map/task-labels.js';
import { routeCoordinates } from '#lib/map/task-route.js';
import { pixelsPerMeter } from '#lib/map/trail.js';
import { areAtSamePlace, waypointTarget } from '#lib/navigation-target.js';
import { legBetween } from '#lib/task/legs.js';
import { MIN_WAYPOINT_ZOOM } from '#lib/waypoints.js';

/** A lower limit for the length of one degree of latitude. It is the shortest at the equator. */
const MIN_METERS_PER_DEGREE = 110_000;

/** What the pilot tapped on the map. */
export type TapTarget =
  /** A circle of the task. `indexes` has all points that share it, in the order of the task. */
  | { indexes: number[] }
  /** A waypoint that is not at the place of a task point. */
  | { waypoint: WaypointFeature };

/**
 * Finds the target of a tap at a position on a map without tilt, or `null` when nothing is there.
 *
 * A tap inside a circle selects the circle, because it hides the waypoints below it. Otherwise, the
 * nearest waypoint within `HIT_RADIUS_PIXELS` counts. If this waypoint is at the place of a task point,
 * the tap selects the circle of this point.
 */
export function findTapTarget(
  position: Position,
  zoom: number,
  points: TaskPoint[],
  waypoints: WaypointFeature[],
): TapTarget | null {
  let circleRadius = POINT_CIRCLE_RADIUS + POINT_CIRCLE_EDGE;
  let circle = findCircle(position, zoom, points, circleRadius);
  if (circle) return { indexes: circle };

  let waypoint = findWaypoint(position, zoom, waypoints);
  if (!waypoint) return null;

  let target = waypointTarget(waypoint);
  let indexes = pointGroups(points, zoom).find((circle) =>
    circle.some((index) => areAtSamePlace(points[index].target, target)),
  );
  return indexes ? { indexes } : { waypoint };
}

/**
 * Finds the circle that a finger or the mouse holds at the start of a drag, or `null` when none is
 * there. A finger is larger than a circle, so this also counts beside it.
 */
export function findHandle(
  position: Position,
  zoom: number,
  points: TaskPoint[],
): { indexes: number[] } | null {
  let indexes = findCircle(position, zoom, points, HIT_RADIUS_PIXELS);
  return indexes && { indexes };
}

function findCircle(position: Position, zoom: number, points: TaskPoint[], radius: number) {
  let pixels = screenDistances(position, zoom);
  let route = routeCoordinates(points);
  return nearest(pointGroups(points, zoom), ([first]) => pixels(route[first]), radius);
}

/** Finds the nearest waypoint within `HIT_RADIUS_PIXELS` that the map shows at this zoom. */
export function findWaypoint(
  position: Position,
  zoom: number,
  waypoints: WaypointFeature[],
): WaypointFeature | null {
  if (zoom < MIN_WAYPOINT_ZOOM) return null;
  let pixels = screenDistances(position, zoom);
  // The exact distance to all waypoints would take too long for a call in each frame.
  let maxDegrees = hitRadiusMeters(position[1], zoom) / MIN_METERS_PER_DEGREE;
  let near = waypoints.filter(
    ({ geometry }) => Math.abs(geometry.coordinates[1] - position[1]) <= maxDegrees,
  );
  return nearest(near, ({ geometry }) => pixels(geometry.coordinates), HIT_RADIUS_PIXELS);
}

/** Returns a function that measures from a position to a place, in CSS pixels on a map without tilt. */
export function screenDistances(position: Position, zoom: number): (place: Position) => number {
  let scale = pixelsPerMeter(position[1], zoom);
  return (place) => legBetween(position, place).distanceMeters * scale;
}

/** Returns the item with the smallest distance up to `radius`, or `null` when all are farther away. */
function nearest<T>(items: T[], distanceTo: (item: T) => number, radius: number): T | null {
  let best: T | null = null;
  let bestDistance = radius;
  for (let item of items) {
    let distance = distanceTo(item);
    if (distance <= bestDistance) [best, bestDistance] = [item, distance];
  }
  return best;
}
