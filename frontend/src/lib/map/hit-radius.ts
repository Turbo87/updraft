import { pixelsPerMeter } from './trail';

/** A tap this close to a waypoint or a traffic target selects it, in CSS pixels. */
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
