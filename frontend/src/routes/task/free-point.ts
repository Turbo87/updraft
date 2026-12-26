import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { closestLongitude } from '#lib/geographic-position.js';
import { navigationLabel } from '#lib/navigation.js';
import { m } from '#lib/paraglide/messages.js';
import { legBetween } from '#lib/task/legs.js';
import { formatBearing, formatDistance } from '#lib/units.js';

/** Returns the name of the waypoint of a task point, or the common name of all free points. */
export function pointName({ target }: Pick<TaskPoint, 'target'>): string {
  return target.type === 'mapPosition' ? m.task_free_point() : navigationLabel({ target });
}

/**
 * Tells where a free point is: its distance and its true direction from the nearest waypoint, such as
 * `6.3 km · 190° from Eupen`. Without waypoints, these are its coordinates.
 *
 * Returns `null` for a waypoint, because its name already tells the place.
 */
export function freePointPlace(
  { target }: Pick<TaskPoint, 'target'>,
  waypoints: WaypointFeature[],
  unit: DistanceUnit,
): string | null {
  if (target.type !== 'mapPosition') return null;
  let { latitudeDegrees, longitudeDegrees } = target;
  let waypoint = nearestWaypoint(latitudeDegrees, longitudeDegrees, waypoints);
  if (!waypoint) return `${latitudeDegrees.toFixed(5)}°, ${longitudeDegrees.toFixed(5)}°`;

  let leg = legBetween(waypoint.geometry.coordinates, [longitudeDegrees, latitudeDegrees]);
  return m.task_free_point_place({
    distance: `${formatDistance(leg.distanceMeters, unit)}\u00a0${unit}`,
    direction: formatBearing(leg.bearingDegrees),
    name: waypoint.properties.name,
  });
}

/**
 * Finds the nearest waypoint with a flat projection around the position. The exact distance to all
 * waypoints would take too long for a call in each frame of a drag.
 */
function nearestWaypoint(
  latitude: number,
  longitude: number,
  waypoints: WaypointFeature[],
): WaypointFeature | null {
  let scale = Math.cos((latitude * Math.PI) / 180);
  let best: WaypointFeature | null = null;
  let bestDistance = Infinity;
  for (let waypoint of waypoints) {
    let [waypointLongitude, waypointLatitude] = waypoint.geometry.coordinates;
    let east = (closestLongitude(waypointLongitude, longitude) - longitude) * scale;
    let distance = Math.hypot(east, waypointLatitude - latitude);
    if (distance < bestDistance) [best, bestDistance] = [waypoint, distance];
  }
  return best;
}
