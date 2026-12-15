import type { Vne } from '#lib/protocol/generated/Vne.js';
import type { VneLimit } from '#lib/protocol/generated/VneLimit.js';

/** Stands in for the calculation in the core. */
export function calculateVneTableFixture(
  { speedMetersPerSecond, constantUpToMeters }: Vne,
  altitudesMeters: number[],
): VneLimit[] {
  let constantUpTo = constantUpToMeters ?? 2000;
  let density = (altitude: number) => (1 - 2.25577e-5 * altitude) ** 4.25588;
  return altitudesMeters
    .filter((altitude) => altitude > constantUpTo)
    .map((altitudeMeters) => ({
      altitudeMeters,
      speedMetersPerSecond:
        speedMetersPerSecond * Math.sqrt(density(altitudeMeters) / density(constantUpTo)),
    }));
}
