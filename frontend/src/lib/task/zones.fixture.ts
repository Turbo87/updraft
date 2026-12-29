import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { TaskRules } from '#lib/protocol/generated/TaskRules.js';
import type { Zone } from '#lib/protocol/generated/Zone.js';

/** Returns a zone with some other values than a cylinder of 500 m. */
export function zoneFixture(values: Partial<Zone> = {}): Zone {
  return {
    style: 'symmetrical',
    r1Meters: 500,
    a1Degrees: 180,
    r2Meters: 0,
    a2Degrees: 0,
    a12Degrees: 0,
    line: false,
    distanceToEdge: false,
    ...values,
  };
}

export const DAEC_KEYHOLE = zoneFixture({
  r1Meters: 10_000,
  a1Degrees: 45,
  r2Meters: 500,
  a2Degrees: 180,
});

/** The rules of a new task. */
export const RACING_RULES: TaskRules = { ruleSet: 'racing', minimumMinutes: 180 };

/** The zones of a racing task, as the core publishes them. */
export const RACING_ZONES: RuleSetZones = {
  start: zoneFixture({ r1Meters: 10_000, line: true }),
  turnpoint: DAEC_KEYHOLE,
  finish: zoneFixture({ r1Meters: 5_000, distanceToEdge: true }),
};

export const AAT_RULES: TaskRules = { ruleSet: 'aat', minimumMinutes: 180 };

/** The zones of an AAT, as the core publishes them. */
export const AAT_ZONES: RuleSetZones = {
  ...RACING_ZONES,
  turnpoint: zoneFixture({ r1Meters: 20_000 }),
};
