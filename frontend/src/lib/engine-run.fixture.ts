import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun.js';

/**
 * Returns an engine run between two times in Unix milliseconds. With `null` as the stop, the engine
 * still runs.
 */
export function engineRunFixture(
  start: number,
  stop: number | null,
  overrides: Partial<TrailEngineRun> = {},
): TrailEngineRun {
  return {
    start,
    startAltitudeMslMeters: null,
    stop,
    stopAltitudeMslMeters: null,
    isSelfLaunch: false,
    isInFreeFlight: true,
    ...overrides,
  };
}
