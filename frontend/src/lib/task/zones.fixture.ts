import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';

/** The zones of a racing task, as the core publishes them. */
export const RACING_ZONES: RuleSetZones = {
  start: { type: 'line', lengthMeters: 20_000 },
  turnpoint: { type: 'sector', radiusMeters: 10_000, angleDegrees: 90, innerRadiusMeters: 500 },
  finish: { type: 'cylinder', radiusMeters: 5_000 },
};
