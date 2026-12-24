import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { bearing as turfBearing } from '@turf/bearing';
import { distance as turfDistance } from '@turf/distance';

/** Calculates geographic distance in meters and initial true bearing in degrees. */
export function calculateDistanceAndBearing(
  from: LatLon,
  to: LatLon,
): { distanceMeters: number; bearingDegrees: number } {
  let fromCoordinate: [number, number] = [from.longitudeDegrees, from.latitudeDegrees];
  let toCoordinate: [number, number] = [to.longitudeDegrees, to.latitudeDegrees];
  let bearingDegrees = turfBearing(fromCoordinate, toCoordinate);

  return {
    distanceMeters: turfDistance(fromCoordinate, toCoordinate, { units: 'meters' }),
    bearingDegrees: (bearingDegrees + 360) % 360,
  };
}

/**
 * Moves a longitude by full turns next to a reference longitude, both in degrees.
 *
 * The result can be outside ±180°. A map line between both longitudes then crosses the antimeridian
 * and does not go around the world.
 */
export function closestLongitude(longitude: number, reference: number): number {
  return longitude + 360 * Math.round((reference - longitude) / 360);
}
