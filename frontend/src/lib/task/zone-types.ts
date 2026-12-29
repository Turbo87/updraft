import type { Zone } from '#lib/protocol/generated/Zone.js';

import { isCylinder, isKeyhole } from './zones.js';

/**
 * The type of a zone on the page that edits it. A line is only for the start and the finish, and a sector
 * only for an area of an AAT. A custom zone can have all valid values.
 */
export type ZoneType = 'cylinder' | 'line' | 'keyhole' | 'sector' | 'custom';

type AreaOption = {
  /** Whether the point is a turnpoint of an AAT, which must have an outer limit. */
  isArea: boolean;
};

const CYLINDER: Zone = {
  style: 'symmetrical',
  r1Meters: 500,
  a1Degrees: 180,
  r2Meters: 0,
  a2Degrees: 0,
  a12Degrees: 0,
  line: false,
  distanceToEdge: false,
};
const KEYHOLE: Zone = {
  ...CYLINDER,
  r1Meters: 10_000,
  a1Degrees: 45,
  r2Meters: 500,
  a2Degrees: 180,
};
const AREA_RADIUS = 20_000;

/** Returns the type of a zone, or `custom` when its values fit no other type. */
export function zoneType(zone: Zone, { isArea }: AreaOption): ZoneType {
  let { style, r1Meters, a1Degrees, r2Meters, line } = zone;
  if (line) return 'line';
  if (isCylinder(zone)) return 'cylinder';
  let isSector = r1Meters !== null && a1Degrees < 180 && r2Meters === 0;
  if (isArea) return isSector ? 'sector' : 'custom';
  return isKeyhole(zone) && style === 'symmetrical' ? 'keyhole' : 'custom';
}

/**
 * Returns the zone that a point gets when the pilot selects a type. `ruleZone` is the zone of the rule
 * set for this point.
 *
 * A zone that has the type already stays. A custom zone starts with the values of `zone`, but a line has
 * no radius and becomes a keyhole. In an area, a cylinder and a sector keep the radius.
 */
export function zoneOfType(
  type: ZoneType,
  zone: Zone,
  { ruleZone, isArea }: AreaOption & { ruleZone: Zone },
): Zone {
  if (type === 'custom') return zone.line ? KEYHOLE : zone;
  if (zoneType(zone, { isArea }) === type) return zone;
  if (isArea) {
    let radius = zone.r1Meters ?? AREA_RADIUS;
    return { ...CYLINDER, r1Meters: radius, a1Degrees: type === 'sector' ? 45 : 180 };
  }
  if (zoneType(ruleZone, { isArea }) === type) return ruleZone;
  if (type === 'line') return { ...CYLINDER, line: true };
  return type === 'keyhole' ? KEYHOLE : CYLINDER;
}

/** Removes the outer limit. A full circle becomes a sector of 90°, because it cannot be without a limit. */
export function withoutOuterLimit(zone: Zone): Zone {
  return { ...zone, r1Meters: null, a1Degrees: zone.a1Degrees === 180 ? 45 : zone.a1Degrees };
}

/** Adds an outer limit of 10 km, or a larger one when the inner radius needs it. */
export function withOuterLimit(zone: Zone): Zone {
  return { ...zone, r1Meters: Math.max(10_000, 2 * zone.r2Meters) };
}

/** Gives a zone a fixed direction. The true bearing goes from the point to the middle of the zone. */
export function withBearing(zone: Zone, bearing: number): Zone {
  return { ...zone, style: 'fixed', a12Degrees: (((bearing + 180) % 360) + 360) % 360 };
}

/** Returns the step below and the step above a value. The steps are in ascending order. */
export function nearestSteps(value: number, steps: number[]): { less?: number; more?: number } {
  return {
    less: steps.findLast((step) => step < value),
    more: steps.find((step) => step > value),
  };
}
