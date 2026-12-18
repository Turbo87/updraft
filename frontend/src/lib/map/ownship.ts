import type { LatLon } from '#lib/protocol/generated/LatLon.js';

export function positionCoordinates(position: LatLon): [number, number] {
  return [position.longitudeDegrees, position.latitudeDegrees];
}
