import type { FeatureCollection, LineString, Position } from 'geojson';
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

/**
 * Returns the lines that the preview of a new point changes. The property `change` is `added` for the
 * legs to and from the point, and `removed` for the leg that they replace.
 *
 * It returns no lines when the task has no point with the ID `previewedId` between two others.
 */
export function previewLines(
  points: TaskPoint[],
  previewedId: number | null,
): FeatureCollection<LineString, { change: 'added' | 'removed' }> {
  let index = points.findIndex(({ id }) => id === previewedId);
  let [from, place, to] = index > 0 ? routeCoordinates(points).slice(index - 1) : [];
  let line = (change: 'added' | 'removed', ...coordinates: Position[]) => ({
    type: 'Feature' as const,
    geometry: { type: 'LineString' as const, coordinates },
    properties: { change },
  });
  let features = to
    ? [line('removed', from, to), line('added', from, place), line('added', place, to)]
    : [];
  return { type: 'FeatureCollection', features };
}
