import type { Position } from 'geojson';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { HIT_RADIUS_PIXELS } from '#lib/map/hit-radius.js';
import { POINT_CIRCLE_EDGE, POINT_CIRCLE_RADIUS, pointGroups } from '#lib/map/task-labels.js';
import { routeCoordinates } from '#lib/map/task-route.js';
import { pixelsPerMeter } from '#lib/map/trail.js';
import { areAtSamePlace, waypointTarget } from '#lib/navigation-target.js';
import { legBetween } from '#lib/task/legs.js';
import { LANDABLE_WAYPOINT_KINDS, MIN_ZOOM_OF_OTHER_WAYPOINTS } from '#lib/waypoints.js';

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
  let scale = pixelsPerMeter(position[1], zoom);
  let pixels = (place: Position) => legBetween(position, place).distanceMeters * scale;

  let route = routeCoordinates(points);
  let circles = pointGroups(points, zoom);
  let circleRadius = POINT_CIRCLE_RADIUS + POINT_CIRCLE_EDGE;
  let circle = nearest(circles, ([first]) => pixels(route[first]), circleRadius);
  if (circle) return { indexes: circle };

  let shown = waypoints.filter(
    ({ properties }) =>
      zoom >= MIN_ZOOM_OF_OTHER_WAYPOINTS || LANDABLE_WAYPOINT_KINDS.includes(properties.kind),
  );
  let waypoint = nearest(shown, ({ geometry }) => pixels(geometry.coordinates), HIT_RADIUS_PIXELS);
  if (!waypoint) return null;

  let target = waypointTarget(waypoint);
  let indexes = circles.find((circle) =>
    circle.some((index) => areAtSamePlace(points[index].target, target)),
  );
  return indexes ? { indexes } : { waypoint };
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
