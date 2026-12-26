import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { closestLongitude } from '#lib/geographic-position.js';

/**
 * Returns the longitude and the latitude of each task point in degrees.
 *
 * A longitude can be outside of ±180°, so that a leg across the antimeridian does not go around the
 * world.
 */
export function routeCoordinates(points: TaskPoint[]): [number, number][] {
  let coordinates: [number, number][] = [];
  for (let { target } of points) {
    if (!('latitudeDegrees' in target)) continue;
    let { latitudeDegrees, longitudeDegrees } = target;
    let previous = coordinates.at(-1)?.[0] ?? longitudeDegrees;
    coordinates.push([closestLongitude(longitudeDegrees, previous), latitudeDegrees]);
  }
  return coordinates;
}
