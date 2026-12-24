import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';

import { convertAltitude } from '#lib/units.js';

/** Formats an arrival margin in meters as a whole number with a sign, like the map label. */
export function formatArrivalHeight(marginMeters: number, unit: AltitudeUnit): string {
  let height = Math.round(convertAltitude(marginMeters, unit));
  return height >= 0 ? `+${height}` : `−${Math.abs(height)}`;
}
