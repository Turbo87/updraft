import type { CenterOfGravityLimits } from '#lib/protocol/generated/CenterOfGravityLimits.js';
import type { CenterOfGravityRange } from '#lib/protocol/generated/CenterOfGravityRange.js';

/** One pair of limits. The mass is `null` if the limits are valid for all masses. */
export type Limits = { mass: number | null; range: CenterOfGravityRange };

/** Returns each pair of limits, in ascending order of the mass. */
export function limitsList(limits: CenterOfGravityLimits | null): Limits[] {
  if (limits === null) return [];
  return limits.type === 'byMass' ? limits.limits : [{ mass: null, range: limits.range }];
}

/**
 * Returns the limits to store. A single pair of limits is valid for all masses, so its mass is lost.
 * Two or more pairs must have different masses.
 */
export function limitsFrom(list: Limits[]): CenterOfGravityLimits | null {
  let [first, ...others] = list;
  if (!first) return null;
  if (others.length === 0) return { type: 'allMasses', range: first.range };
  let limits = list.map(({ mass, range }) => ({ mass: mass ?? 0, range }));
  return { type: 'byMass', limits: limits.sort((first, second) => first.mass - second.mass) };
}
