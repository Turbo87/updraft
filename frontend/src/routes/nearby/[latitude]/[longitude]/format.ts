import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';

import { convertAltitude, convertDistance } from '#lib/units.js';

/** Formats an arrival margin in meters as a whole number with a sign, like the map label. */
export function formatArrivalHeight(marginMeters: number, unit: AltitudeUnit): string {
  let height = Math.round(convertAltitude(marginMeters, unit));
  return height >= 0 ? `+${height}` : `−${Math.abs(height)}`;
}

/**
 * Formats a distance in the selected unit. Distances of 10 or more have no
 * decimal, so that the inspector header fits on narrow screens.
 */
export function formatInspectorDistance(meters: number, unit: DistanceUnit): string {
  let distance = convertDistance(meters, unit);
  return Number(distance.toFixed(1)) >= 10 ? distance.toFixed(0) : distance.toFixed(1);
}
