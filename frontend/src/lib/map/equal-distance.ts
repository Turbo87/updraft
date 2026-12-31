import type { Position } from 'geojson';
import type { Zone } from '#lib/protocol/generated/Zone.js';
import type { Leg } from '#lib/task/legs.js';

import { legBetween } from '#lib/task/legs.js';
import { isInZone } from '#lib/task/zones.js';
import { destination } from './task-zones';

/** A place on a flat map around the center of an area, in meters to the east and to the north. */
type Place = [east: number, north: number];

/** The distance between two positions of a line, as a part of the outer radius of the area. */
const STEP = 1 / 20;

/** The largest angle between two positions, so that the ends of a long ellipse look round. */
const MAX_ANGLE = Math.PI / 36;

/**
 * The smallest distance from the long axis to the line, as a part of the outer radius of the area. Below it, the line
 * would be along the route, where it tells the pilot nothing.
 */
const MIN_HALF_WIDTH = 1 / 20;

/**
 * Returns the places in an area of an AAT that give the same task distance as the `place` of the route in this area.
 * `before` and `after` are the places of the route before and after it.
 *
 * All these places are on an ellipse. Its foci are the places before and after the area. The result has one line for
 * each part of the ellipse in the area. It is empty when the place is almost on the direct way, and for an area without
 * an outer limit.
 *
 * `center` is the center of the area, and `axis` is the direction in which its zone opens, see `zoneAxis()`.
 */
export function equalDistanceLine(
  zone: Zone,
  axis: number | null,
  center: Position,
  route: [before: Position, place: Position, after: Position],
): Position[][] {
  let { r1Meters: radius } = zone;
  if (radius === null) return [];

  // On a flat map around the center, the limits of the area are exact, and the distances to far places differ by some
  // meters.
  let [before, place, after] = route.map((position) => toPlace(legBetween(center, position)));
  let halfLength = (distance(before, place) + distance(place, after)) / 2;
  let halfFocalDistance = distance(before, after) / 2;
  let halfWidth = Math.sqrt(Math.max(halfLength ** 2 - halfFocalDistance ** 2, 0));
  if (halfWidth < MIN_HALF_WIDTH * radius) return [];

  let middle = [(before[0] + after[0]) / 2, (before[1] + after[1]) / 2];
  let direction = Math.atan2(after[1] - before[1], after[0] - before[0]);
  let [cos, sin] = [Math.cos(direction), Math.sin(direction)];
  /** Returns the way from the center to a place on the ellipse. An angle of 0 is at the end behind `after`. */
  let legTo = (angle: number): Leg => {
    let [along, side] = [halfLength * Math.cos(angle), halfWidth * Math.sin(angle)];
    return toLeg([middle[0] + along * cos - side * sin, middle[1] + along * sin + side * cos]);
  };
  let contains = (angle: number) => isInZone(zone, axis ?? 0, legTo(angle));
  let position = (angle: number) => {
    let { distanceMeters, bearingDegrees } = legTo(angle);
    return destination(center, distanceMeters, bearingDegrees);
  };

  // The line begins at the place of the route, because it could miss a narrow part of the area otherwise.
  let [east, north] = [place[0] - middle[0], place[1] - middle[1]];
  let [along, side] = [east * cos + north * sin, north * cos - east * sin];
  let start = Math.atan2(side / halfWidth, along / halfLength);
  let end = start + 2 * Math.PI;

  let lines: Position[][] = [];
  let line: Position[] | null = contains(start) ? [position(start)] : null;
  if (line) lines.push(line);
  let startsInside = line !== null;
  for (let angle = start, next; angle < end; angle = next) {
    // Outside of the area, a step ends at the latest at its outer radius.
    let outside = legTo(angle).distanceMeters - radius;
    let sine = Math.min(Math.abs(Math.sin(angle)) + MAX_ANGLE, 1);
    let metersPerRadian = Math.hypot(halfLength * sine, halfWidth);
    let step = Math.max(outside, STEP * radius) / metersPerRadian;
    next = Math.min(angle + Math.min(step, MAX_ANGLE), end);
    if (contains(next)) {
      if (!line) lines.push((line = [position(edgeBetween(next, angle, contains))]));
      line.push(position(next));
    } else if (line) {
      line.push(position(edgeBetween(angle, next, contains)));
      line = null;
    }
  }
  // The ellipse is closed, so a line at its end continues with the first one.
  if (startsInside && line && lines.length > 1)
    lines.splice(0, 1, [...lines.pop()!, ...lines[0].slice(1)]);
  return lines;
}

/** Returns the angle at the edge of the area between two angles, from which only the first one is inside of it. */
function edgeBetween(
  inside: number,
  outside: number,
  contains: (angle: number) => boolean,
): number {
  for (let step = 0; step < 12; step++) {
    let middle = (inside + outside) / 2;
    if (contains(middle)) inside = middle;
    else outside = middle;
  }
  return inside;
}

function toPlace({ distanceMeters, bearingDegrees }: Leg): Place {
  let bearing = (bearingDegrees * Math.PI) / 180;
  return [distanceMeters * Math.sin(bearing), distanceMeters * Math.cos(bearing)];
}

function toLeg([east, north]: Place): Leg {
  let bearingDegrees = (Math.atan2(east, north) * 180) / Math.PI;
  return { distanceMeters: Math.hypot(east, north), bearingDegrees };
}

function distance(a: Place, b: Place): number {
  return Math.hypot(a[0] - b[0], a[1] - b[1]);
}
