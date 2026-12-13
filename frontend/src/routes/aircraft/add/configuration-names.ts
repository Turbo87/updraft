import type { AircraftPreset } from '#lib/protocol/generated/AircraftPreset.js';

/** Returns the names of the configurations, or `undefined` without a choice. */
export function configurationNames({ configurations }: AircraftPreset): string | undefined {
  if (configurations.length < 2) return undefined;
  return configurations.map(({ id, name }) => name ?? id).join(', ');
}
