import type { Position } from 'geojson';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { bearing as turfBearing } from '@turf/bearing';
import { distance as turfDistance } from '@turf/distance';

const EARTH_RADIUS_METERS = 6_371_008.8;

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

/**
 * Returns a closed ring of `count` points at the same distance from a center, clockwise from
 * `startBearingDegrees`.
 *
 * The center and the points have a longitude and a latitude in degrees. A longitude can be outside
 * ±180°, so that a circle across the antimeridian does not go around the world. The Earth is a sphere
 * here, which is accurate enough for the map.
 */
export function circleRing(
  [longitude, latitude]: Position,
  radiusMeters: number,
  count: number,
  startBearingDegrees = 0,
): Position[] {
  let radians = Math.PI / 180;
  let lat = latitude * radians;
  let radius = radiusMeters / EARTH_RADIUS_METERS;
  let ring = Array.from({ length: count }, (_, index) => {
    let bearing = startBearingDegrees * radians + (index * 2 * Math.PI) / count;
    let targetLatitude = Math.asin(
      Math.sin(lat) * Math.cos(radius) + Math.cos(lat) * Math.sin(radius) * Math.cos(bearing),
    );
    let longitudeOffset = Math.atan2(
      Math.sin(bearing) * Math.sin(radius) * Math.cos(lat),
      Math.cos(radius) - Math.sin(lat) * Math.sin(targetLatitude),
    );
    return [longitude + longitudeOffset / radians, targetLatitude / radians];
  });
  ring.push(ring[0]);
  return ring;
}
