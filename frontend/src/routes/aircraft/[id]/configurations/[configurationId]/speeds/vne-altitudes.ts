import type { AltitudeUnit } from '#lib/units.js';

import { altitudeQuantity } from '#lib/quantity.js';

/** The altitude that the core uses when the altitude of the constant VNE is not known. */
export const DEFAULT_CONSTANT_VNE_ALTITUDE_METERS = 2000;

/** Returns the altitudes in meters that a calculated table shows. They are round numbers. */
export function vneTableAltitudes(unit: AltitudeUnit): number[] {
  let [step, count] = unit === 'm' ? [1000, 10] : [5000, 7];
  let { factor } = altitudeQuantity(unit);
  return Array.from({ length: count }, (_, index) => ((index + 1) * step) / factor);
}
