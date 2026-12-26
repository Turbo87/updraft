import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { pixelsPerMeter } from '#lib/map/trail.js';
import { WAYPOINT_KIND } from '#lib/waypoints.js';

export const ZOOM = 9;
/** The length of one CSS pixel at `ZOOM` on the ground, in degrees of latitude. */
const PIXEL = 1 / (pixelsPerMeter(50, ZOOM) * 111_229);

/** Returns the latitude and the longitude at this distance north of a common place. */
export function north(pixels: number): [latitude: number, longitude: number] {
  return [50 + pixels * PIXEL, 6];
}

export function waypoint(name: string, pixels: number, kind: number = WAYPOINT_KIND.WAYPOINT) {
  let [latitude, longitude] = north(pixels);
  let rest = { sourceName: 'local.cup', kind, elevationMeters: 190, frequency: '', notes: '' };
  return {
    type: 'Feature',
    geometry: { type: 'Point', coordinates: [longitude, latitude] },
    properties: { id: name, name, ...rest },
  } satisfies WaypointFeature;
}

/** Returns task points at these distances north of the common place. */
export function task(...pixels: number[]): TaskPoint[] {
  return pixels.map((distance, id) => {
    let [latitudeDegrees, longitudeDegrees] = north(distance);
    let target = { name: `Point ${id}`, latitudeDegrees, longitudeDegrees, elevationMeters: 0 };
    return { id, target: { type: 'waypoint', ...target } };
  });
}
