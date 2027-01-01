import type { PublishedGlidePerformance } from '#lib/protocol/generated/PublishedGlidePerformance.js';

/** Returns the glide performance of the LS 8 with 15 m, clean and with empty tanks. */
export function glidePerformanceFixture(
  values: Partial<PublishedGlidePerformance> = {},
): PublishedGlidePerformance {
  return {
    macCready: 0,
    macCreadySource: 'manual',
    bugs: 0,
    water: [
      { name: 'Wing', capacityLiters: 190, liters: 0 },
      { name: 'Tail', capacityLiters: 5.5, liters: 0 },
    ],
    dump: { running: false, remainingSeconds: 0 },
    speedToFlyMetersPerSecond: 28.3,
    glideRatio: 43.8,
    wingLoadingKilogramsPerSquareMeter: 33,
    ...values,
  };
}
