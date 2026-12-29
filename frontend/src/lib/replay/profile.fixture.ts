import type { ReplayProfile } from '#lib/client/index.js';

const START = Date.UTC(2026, 6, 4, 10, 4);
const MINUTE = 60_000;
/** The altitudes of an invented flight in meters, with one value every 15 minutes. */
const ALTITUDES = [
  190, 620, 1150, 900, 1480, 1100, 1650, 1250, 1900, 1350, 2050, 1500, 1800, 1200, 1700, 950, 1400,
  700, 800, 350, 190,
];

/** Returns the profile of a flight from 10:04 to 15:04 UTC with two engine runs. */
export function replayProfileFixture(overrides: Partial<ReplayProfile> = {}): ReplayProfile {
  return {
    start: START,
    end: START + 300 * MINUTE,
    firstFix: START,
    points: ALTITUDES.map((altitudeMeters, index) => {
      return { unixMilliseconds: START + index * 15 * MINUTE, altitudeMeters };
    }),
    engineRuns: [
      { id: START, start: START, stop: START + 15 * MINUTE },
      { id: START + 195 * MINUTE, start: START + 195 * MINUTE, stop: START + 210 * MINUTE },
    ],
    ...overrides,
  };
}
