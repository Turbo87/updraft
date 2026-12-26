import type { Position } from 'geojson';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { HIT_RADIUS_PIXELS, hitRadiusMeters, screenDistances } from '#lib/map/hit-radius.js';
import {
  LEG_DOT_EDGE,
  LEG_DOT_RADIUS,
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
 * nearest circle or waypoint within `HIT_RADIUS_PIXELS` counts. If this waypoint is at the place of a
 * task point, the tap selects the circle of this point. `markedId` is the ID of the point that has a ring.
 */
export function findTapTarget(
  position: Position,
  zoom: number,
  points: TaskPoint[],
  waypoints: WaypointFeature[],
  markedId: number | null = null,
): TapTarget | null {
  let pixels = screenDistances(position, zoom);
  let route = routeCoordinates(points);
  let circles = pointGroups(points, zoom, markedId);
  let distanceTo = ([first]: number[]) => pixels(route[first]);
  let circle = nearest(circles, distanceTo, HIT_RADIUS_PIXELS);
  let waypoint = findWaypoint(position, zoom, waypoints);
  let waypointDistance = waypoint ? pixels(waypoint.geometry.coordinates) : Infinity;
  let circleRadius = POINT_CIRCLE_RADIUS + POINT_CIRCLE_EDGE;
  if (circle && distanceTo(circle) <= Math.max(circleRadius, waypointDistance)) {
    return { indexes: circle };
  }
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

type HandleOptions = {
  /** Whether the map shows the dots of the legs. */
  dots: boolean;
  /** The ID of the point that has a ring. */
  markedId: number | null;
};

/**
 * Finds the nearest circle or dot within `HIT_RADIUS_PIXELS`, or `null` when none is there. A finger is
 * larger than both of them, so a touch beside them also counts. The map draws the circle of the marked
 * point above the others, so a touch inside this circle never finds another one.
 */
export function findHandle(
  position: Position,
  zoom: number,
  points: TaskPoint[],
  { dots, markedId }: HandleOptions,
): Handle | null {
  let pixels = screenDistances(position, zoom);
  let route = routeCoordinates(points);
  let circles = pointGroups(points, zoom, markedId).map((indexes) => ({
    indexes,
    position: route[indexes[0]],
  }));
  let marked = circles.find(({ indexes }) =>
    indexes.some((index) => points[index].id === markedId),
  );
  if (marked && pixels(marked.position) <= POINT_CIRCLE_RADIUS + POINT_CIRCLE_EDGE) return marked;
  let handles: Handle[] = dots ? [...circles, ...legDots(points, zoom)] : circles;
  return nearest(handles, (handle) => pixels(handle.position), HIT_RADIUS_PIXELS);
}

/**
 * Finds the target of a tap outside of the add mode, or `null` when nothing is there.
 *
 * A tap inside a circle or a dot selects it, because it hides the waypoints below it. Otherwise, the
 * nearest circle, dot, or waypoint within `HIT_RADIUS_PIXELS` counts. For the waypoint of a task point,
 * the target is the circle of this point.
 */
export function findEditTarget(
  position: Position,
  zoom: number,
  points: TaskPoint[],
  waypoints: WaypointFeature[],
  { dots, markedId }: HandleOptions,
): TapTarget | Handle | null {
  let pixels = screenDistances(position, zoom);
  let handle = findHandle(position, zoom, points, { dots, markedId });
  let waypoint = findWaypoint(position, zoom, waypoints);
  if (!waypoint) return handle;
  if (handle) {
    let isDot = 'leg' in handle;
    let radius = isDot ? LEG_DOT_RADIUS + LEG_DOT_EDGE : POINT_CIRCLE_RADIUS + POINT_CIRCLE_EDGE;
    let distance = pixels(handle.position);
    if (distance <= Math.max(radius, pixels(waypoint.geometry.coordinates))) return handle;
  }
  return findTapTarget(position, zoom, points, waypoints, markedId);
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
