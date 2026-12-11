import type { AirspaceLimit } from '#lib/airspace.js';
import type { AltitudeInstrument } from '#lib/protocol/generated/AltitudeInstrument.js';
import type { Instruments } from '#lib/protocol/generated/Instruments.js';

import { flightLevelAltitude, STANDARD_PRESSURE_HPA } from '#lib/airspace.js';
import { preferredValue } from '#lib/preferred-value.js';

/**
 * The limits of an airspace as heights relative to the ownship.
 *
 * A positive height is above the ownship. A height is `null` if it depends on
 * an unknown value.
 */
export type RelativeLimits = {
  /** `-Infinity` for the ground, because the ownship is never below it. */
  lower: AltitudeInstrument | null;
  /** `Infinity` for an unlimited airspace. */
  upper: AltitudeInstrument | null;
};

/** The horizontal distance from the ownship to an airspace. */
export type HorizontalDistance = {
  /** The distance to the boundary in meters. It is 0 inside. */
  meters: number;
  stale: boolean;
};

/** The vertical position of the ownship relative to an airspace. */
export type VerticalRelation =
  | { position: 'inside'; stale: boolean }
  | { position: 'above' | 'below'; meters: number; stale: boolean };

/** The `referenceDatum` of a limit above ground level. */
const AGL = 0;
/** The `unit` of a flight level. */
const FLIGHT_LEVEL = 6;
const METERS_PER_FOOT = 0.3048;

/** Converts airspace limits to heights relative to the ownship. The QNH is in hPa. */
export function relativeLimits(
  lower: AirspaceLimit,
  upper: AirspaceLimit,
  instruments: Instruments,
  qnh: number,
): RelativeLimits {
  return {
    lower: isGround(lower)
      ? { meters: -Infinity, stale: false }
      : relativeHeight(lower, instruments, qnh),
    upper: relativeHeight(upper, instruments, qnh),
  };
}

function isGround(limit: AirspaceLimit): boolean {
  return !('unlimited' in limit) && limit.referenceDatum === AGL && limit.value === 0;
}

function relativeHeight(
  limit: AirspaceLimit,
  { altitudeAgl, derived, pressureAltitude }: Instruments,
  qnh: number,
): AltitudeInstrument | null {
  if ('unlimited' in limit) return { meters: Infinity, stale: false };

  let altitude = derived?.altitude
    ? { meters: derived.altitude.altitudeMslMeters, stale: derived.altitude.stale }
    : null;

  if (limit.unit === FLIGHT_LEVEL) {
    let flightLevel = preferredValue(
      heightAbove(pressureAltitude, flightLevelAltitude(limit.value, STANDARD_PRESSURE_HPA)),
      heightAbove(altitude, flightLevelAltitude(limit.value, qnh)),
    );
    return flightLevel?.value ?? null;
  }

  let meters = limit.unit === 0 ? limit.value : limit.value * METERS_PER_FOOT;
  return heightAbove(limit.referenceDatum === AGL ? altitudeAgl : altitude, meters);
}

/** Returns the height of a level above the ownship. Both heights have the same reference. */
function heightAbove(
  ownship: AltitudeInstrument | null,
  levelMeters: number,
): AltitudeInstrument | null {
  return ownship && { meters: levelMeters - ownship.meters, stale: ownship.stale };
}

/**
 * Finds the vertical relation of the ownship to an airspace, or `null` if it
 * depends on an unknown value.
 *
 * One known limit is sufficient if the ownship is outside of it.
 */
export function verticalRelation({ lower, upper }: RelativeLimits): VerticalRelation | null {
  if (lower && lower.meters > 0) return { position: 'below', ...lower };
  if (upper && upper.meters < 0) {
    return { position: 'above', meters: -upper.meters, stale: upper.stale };
  }
  return lower && upper && { position: 'inside', stale: lower.stale || upper.stale };
}
