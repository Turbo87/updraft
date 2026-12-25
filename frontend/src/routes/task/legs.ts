import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { Geodesic } from 'geographiclib-geodesic';

import { routeCoordinates } from '#lib/map/task-route.js';

/** The line between two task points that follow each other. */
export type Leg = {
  distanceMeters: number;
  /** The true direction at the start of the leg, in degrees from 0 to 360. */
  bearingDegrees: number;
};

/**
 * Calculates the legs between the centers of the task points on the WGS84 ellipsoid, as the core
 * does. A leg has the index of its first point.
 *
 * `calculateDistanceAndBearing()` uses a sphere. For a task of 1000 km, its error can be some
 * kilometers.
 */
export function taskLegs(points: TaskPoint[]): Leg[] {
  let { WGS84 } = Geodesic;
  let route = routeCoordinates(points);
  return route.slice(1).map(([longitude, latitude], index) => {
    let [fromLongitude, fromLatitude] = route[index];
    let { s12 = 0, azi1 = 0 } = WGS84.Inverse(fromLatitude, fromLongitude, latitude, longitude);
    return { distanceMeters: s12, bearingDegrees: (azi1 + 360) % 360 };
  });
}
