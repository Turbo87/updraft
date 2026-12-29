import type { TrailSample } from '#lib/protocol/generated/TrailSample.js';

/** Returns a flight recording sample without altitudes and climb values. */
export function trailSampleFixture(overrides: Partial<TrailSample> = {}): TrailSample {
  return {
    unixMilliseconds: 0,
    position: { latitudeDegrees: 50.823, longitudeDegrees: 6.186 },
    altitudeMslMeters: null,
    altitudeAglMeters: null,
    varioMetersPerSecond: null,
    verticalSpeedMetersPerSecond: null,
    nettoMetersPerSecond: null,
    relativeVarioMetersPerSecond: null,
    estimatedNettoMetersPerSecond: null,
    estimatedRelativeVarioMetersPerSecond: null,
    ...overrides,
  };
}
