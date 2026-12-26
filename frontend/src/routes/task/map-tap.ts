import type { Position } from 'geojson';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { HIT_RADIUS_PIXELS, hitRadiusMeters, screenDistances } from '#lib/map/hit-radius.js';
import {
  legDots,
  POINT_CIRCLE_EDGE,
  POINT_CIRCLE_RADIUS,
  pointGroups,
} from '#lib/map/task-labels.js';
import { routeCoordinates } from '#lib/map/task-route.js';
import { areAtSamePlace, waypointTarget } from '#lib/navigation-target.js';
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
  let pixels = screenDistances(position, zoom);
  let route = routeCoordinates(points);
  let circles = pointGroups(points, zoom);
  let circleRadius = POINT_CIRCLE_RADIUS + POINT_CIRCLE_EDGE;
  let circle = nearest(circles, ([first]) => pixels(route[first]), circleRadius);
  if (circle) return { indexes: circle };

  let waypoint = findWaypoint(position, zoom, waypoints);
  if (!waypoint) return null;

  let target = waypointTarget(waypoint);
  let indexes = circles.find((circle) =>
    circle.some((index) => areAtSamePlace(points[index].target, target)),
  );
  return indexes ? { indexes } : { waypoint };
}

/** A part of the task on the map that the pilot can tap and drag. */
export type Handle =
  /** A circle. `indexes` has all points that share it, in the order of the task. */
  | { indexes: number[]; position: Position }
  /** The dot in the middle of a leg. `leg` is the index of the first point of the leg. */
  | { leg: number; position: Position };

/**
 * Finds the nearest circle or dot within `HIT_RADIUS_PIXELS`, or `null` when none is there. A finger is
 * larger than both of them, so a touch beside them also counts. Without `dots`, only circles count.
 */
export function findHandle(
  position: Position,
  zoom: number,
  points: TaskPoint[],
  { dots }: { dots: boolean },
): Handle | null {
  let pixels = screenDistances(position, zoom);
  let route = routeCoordinates(points);
  let circles = pointGroups(points, zoom).map((indexes) => ({
    indexes,
    position: route[indexes[0]],
  }));
  let handles: Handle[] = dots ? [...circles, ...legDots(points, zoom)] : circles;
  return nearest(handles, (handle) => pixels(handle.position), HIT_RADIUS_PIXELS);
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
