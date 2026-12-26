import type { Position } from 'geojson';

import { legBetween } from '#lib/task/legs.js';
import { MIN_WAYPOINT_ZOOM } from '#lib/waypoints.js';
import { pixelsPerMeter } from './trail';

/** A tap this close to a waypoint or a traffic target on the map selects it, in CSS pixels. */
export const HIT_RADIUS_PIXELS = 24;

/**
 * Converts `HIT_RADIUS_PIXELS` to a ground distance in meters at a latitude and a map zoom.
 *
 * The result is for a map without tilt. A tilted map shows the distance
 * shorter in the direction of view.
 */
export function hitRadiusMeters(latitudeDegrees: number, zoom: number): number {
  return HIT_RADIUS_PIXELS / pixelsPerMeter(latitudeDegrees, zoom);
}

/**
 * Returns the search radius for waypoints in meters at a latitude and a map zoom.
 *
 * Below `MIN_WAYPOINT_ZOOM`, the map shows no waypoints. The radius then stays the same, because a
 * tap would otherwise find all waypoints of a whole region.
 */
export function waypointRadiusMeters(latitudeDegrees: number, zoom: number): number {
  return hitRadiusMeters(latitudeDegrees, Math.max(zoom, MIN_WAYPOINT_ZOOM));
}

/** Returns a function that measures from a position to a place, in CSS pixels on a map without tilt. */
export function screenDistances(position: Position, zoom: number): (place: Position) => number {
  let scale = pixelsPerMeter(position[1], zoom);
  return (place) => legBetween(position, place).distanceMeters * scale;
}
