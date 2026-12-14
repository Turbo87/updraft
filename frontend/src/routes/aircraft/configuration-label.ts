import type { PolarEvaluation } from '#lib/protocol/generated/PolarEvaluation.js';
import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

import { m } from '#lib/paraglide/messages.js';
import { formatQuantity, wingAreaQuantity } from '#lib/quantity.js';
import { convertSpeed } from '#lib/units.js';

/**
 * Returns the name, or the ID from the preset if this version does not know the name. The name is empty
 * for an aircraft without a preset, which has only one configuration.
 */
export function configurationName(configuration: PublishedAircraftConfiguration): string {
  return configuration.name ?? configuration.presetConfigurationId ?? '';
}

/**
 * Returns the best glide ratio with its speed and the wing area, for example "44 @ 102 km/h, 10.5 m²".
 */
export function configurationSummary(
  { polar, wingArea }: PublishedAircraftConfiguration,
  units: UnitSettings,
): string {
  let parts = [polar ? bestGlide(polar.evaluation, units) : m.polar_missing()];
  if (wingArea !== null) {
    let area = wingAreaQuantity(units.wingLoading);
    parts.push(`${formatQuantity(wingArea, area)}\u00a0${area.unit}`);
  }
  return parts.join(', ');
}

/** The spaces that do not break keep each number with its unit. */
function bestGlide(evaluation: PolarEvaluation, units: UnitSettings): string {
  let ratio = Math.round(evaluation.bestGlideRatio);
  let speed = Math.round(convertSpeed(evaluation.bestGlideSpeedMetersPerSecond, units.speed));
  return `${ratio}\u00a0@ ${speed}\u00a0${units.speed}`;
}
