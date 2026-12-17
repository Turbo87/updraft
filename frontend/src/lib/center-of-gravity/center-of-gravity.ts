import type { CenterOfGravity } from '#lib/protocol/generated/CenterOfGravity.js';
import type { CenterOfGravityPoint } from '#lib/protocol/generated/CenterOfGravityPoint.js';
import type { CenterOfGravityProblem } from '#lib/protocol/generated/CenterOfGravityProblem.js';
import type { CenterOfGravityRange } from '#lib/protocol/generated/CenterOfGravityRange.js';
import type { CenterOfGravityUnit } from '#lib/protocol/generated/CenterOfGravityUnit.js';

import { m } from '#lib/paraglide/messages.js';
import { centerOfGravityQuantity, formatDisplayNumber } from '#lib/quantity.js';

/** Returns a calculated arm without its unit, in full millimeters or with one decimal in inches. */
export function roundedArm(armMeters: number, unit: CenterOfGravityUnit): string {
  let max = unit === 'mm' ? 0 : 1;
  return formatDisplayNumber(armMeters * centerOfGravityQuantity(unit).factor, { min: 0, max });
}

/** Returns the limits, for example "280 to 400 mm". */
export function rangeText(
  { forwardMeters, aftMeters }: CenterOfGravityRange,
  unit: CenterOfGravityUnit,
): string {
  let aft = `${roundedArm(aftMeters, unit)}\u00a0${unit}`;
  return m.center_of_gravity_range({ forward: roundedArm(forwardMeters, unit), aft });
}

/** Returns the start of the caution zone, for example "Caution from 377 mm". */
export function cautionText(
  { cautionMeters }: CenterOfGravityRange,
  unit: CenterOfGravityUnit,
): string | undefined {
  if (cautionMeters === null) return undefined;
  return m.center_of_gravity_caution_from({
    arm: `${roundedArm(cautionMeters, unit)}\u00a0${unit}`,
  });
}

/**
 * Returns the position between the limits, for example "37 %". The forward limit is 0 %, and the aft
 * limit is 100 %.
 */
export function positionText({ armMeters, range }: CenterOfGravityPoint): string {
  let { forwardMeters, aftMeters } = range;
  let share = (armMeters - forwardMeters) / (aftMeters - forwardMeters);
  return `${formatDisplayNumber(share * 100, { min: 0, max: 0 })}\u00a0%`;
}

export function problemText(problem: CenterOfGravityProblem): string {
  switch (problem) {
    case 'tooFarForward':
      return m.center_of_gravity_too_far_forward();
    case 'tooFarAft':
      return m.center_of_gravity_too_far_aft();
    case 'massTooHigh':
      return m.center_of_gravity_mass_too_high();
  }
}

/** Returns the text for a violated limit on the path during a water dump. */
export function dumpProblemText(problem: CenterOfGravityProblem): string {
  return problem === 'tooFarForward'
    ? m.center_of_gravity_dump_too_far_forward()
    : m.center_of_gravity_dump_too_far_aft();
}

/**
 * Returns the warning for an aircraft outside the limits. The current point has priority over the
 * path during a water dump.
 *
 * Returns `undefined` within the limits, and while Updraft cannot calculate the center of gravity.
 */
export function centerOfGravityWarning(centerOfGravity: CenterOfGravity): string | undefined {
  if (centerOfGravity.type === 'missing') return undefined;
  switch (centerOfGravity.problem) {
    case 'tooFarForward':
      return m.center_of_gravity_warning_forward();
    case 'tooFarAft':
      return m.center_of_gravity_warning_aft();
    case 'massTooHigh':
      return m.center_of_gravity_warning_mass();
  }
  switch (centerOfGravity.dump?.problem) {
    case 'tooFarForward':
      return m.center_of_gravity_warning_dump_forward();
    case 'tooFarAft':
      return m.center_of_gravity_warning_dump_aft();
  }
  return undefined;
}
