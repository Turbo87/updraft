import type { PublishedGlidePerformance } from '#lib/protocol/generated/PublishedGlidePerformance.js';

/** Returns the glide performance of the LS 8 with 15 m, clean and without ballast. */
export function glidePerformanceFixture(
  values: Partial<PublishedGlidePerformance> = {},
): PublishedGlidePerformance {
  return {
    macCready: 0,
    bugs: 0,
    ballast: 0,
    speedToFlyMetersPerSecond: 28.3,
    glideRatio: 43.8,
    wingLoadingKilogramsPerSquareMeter: 33,
    ...values,
  };
}
