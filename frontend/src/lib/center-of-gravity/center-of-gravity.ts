import type { CenterOfGravity } from '#lib/protocol/generated/CenterOfGravity.js';
import type { CenterOfGravityPoint } from '#lib/protocol/generated/CenterOfGravityPoint.js';
import type { CenterOfGravityRange } from '#lib/protocol/generated/CenterOfGravityRange.js';
import type { CenterOfGravityStatus } from '#lib/protocol/generated/CenterOfGravityStatus.js';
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
function positionText({ armMeters, range }: CenterOfGravityPoint): string {
  let { forwardMeters, aftMeters } = range;
  let share = (armMeters - forwardMeters) / (aftMeters - forwardMeters);
  return `${formatDisplayNumber(share * 100, { min: 0, max: 0 })}\u00a0%`;
}

/** Returns an arm with its unit and its position between the limits, for example "340 mm, 37 %". */
export function pointTexts(
  point: CenterOfGravityPoint,
  unit: CenterOfGravityUnit,
): { arm: string; position: string } {
  let arm = `${roundedArm(point.armMeters, unit)}\u00a0${unit}`;
  return { arm, position: positionText(point) };
}

/** Returns whether a limit is violated. The caution zone is within the limits. */
export function isOutside(status: CenterOfGravityStatus): boolean {
  return status !== 'within' && status !== 'caution';
}

export function statusText(status: CenterOfGravityStatus): string {
  switch (status) {
    case 'within':
      return m.center_of_gravity_within();
    case 'caution':
      return m.center_of_gravity_in_caution_zone();
    case 'tooFarForward':
      return m.center_of_gravity_too_far_forward();
    case 'tooFarAft':
      return m.center_of_gravity_too_far_aft();
    case 'massTooHigh':
      return m.center_of_gravity_mass_too_high();
  }
}

/** Returns the text for a status on the path during a water dump. */
export function pathStatusText(status: CenterOfGravityStatus): string {
  switch (status) {
    case 'caution':
      return m.center_of_gravity_dump_caution();
    case 'tooFarForward':
      return m.center_of_gravity_dump_too_far_forward();
    case 'tooFarAft':
      return m.center_of_gravity_dump_too_far_aft();
    default:
      return statusText(status);
  }
}

/**
 * Returns the warning for an aircraft outside the limits. The current point has priority over the
 * path during a water dump.
 *
 * Returns `undefined` within the limits, and while Updraft cannot calculate the center of gravity.
 */
export function centerOfGravityWarning(centerOfGravity: CenterOfGravity): string | undefined {
  if (centerOfGravity.type === 'missing') return undefined;
  let { current, dump } = centerOfGravity;
  switch (current.status) {
    case 'tooFarForward':
      return m.center_of_gravity_warning_forward();
    case 'tooFarAft':
      return m.center_of_gravity_warning_aft();
    case 'massTooHigh':
      return m.center_of_gravity_warning_mass();
  }
  // The status on the path is there only if it is worse than the status at the end.
  switch (dump?.pathStatus ?? dump?.end.status) {
    case 'tooFarForward':
      return m.center_of_gravity_warning_dump_forward();
    case 'tooFarAft':
      return m.center_of_gravity_warning_dump_aft();
  }
  return undefined;
}
