import type { AircraftConfigurationId } from '#lib/protocol/generated/AircraftConfigurationId.js';
import type { AircraftSpeeds } from '#lib/protocol/generated/AircraftSpeeds.js';
import type { CenterOfGravityLimits } from '#lib/protocol/generated/CenterOfGravityLimits.js';
import type { Flaps } from '#lib/protocol/generated/Flaps.js';
import type { PolarEvaluation } from '#lib/protocol/generated/PolarEvaluation.js';
import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
import type { WaterTanks } from '#lib/protocol/generated/WaterTanks.js';

import { aircraftType } from '#lib/aircraft-label.js';
import { rangeText } from '#lib/center-of-gravity/center-of-gravity.js';
import { m } from '#lib/paraglide/messages.js';
import {
  formatDisplayQuantity,
  HANDICAP_QUANTITY,
  massQuantity,
  speedQuantity,
  volumeQuantity,
  wingAreaQuantity,
} from '#lib/quantity.js';
import { convertSpeed } from '#lib/units.js';

/** Returns the name that the pilot sees. Each configuration has one, also without a stored name. */
export function configurationName(configuration: PublishedAircraftConfiguration): string {
  return configuration.name ?? defaultConfigurationName(configuration);
}

/**
 * Returns the name of a configuration without an own name. It is the name from the preset, or the ID
 * from the preset if this version does not know the configuration.
 */
export function defaultConfigurationName({
  presetName,
  presetPolar,
  presetConfigurationId,
}: PublishedAircraftConfiguration): string {
  // Each known configuration of a preset has a polar.
  let unknownId = presetPolar ? null : presetConfigurationId;
  return presetName ?? unknownId ?? m.default_configuration_name();
}

/**
 * Returns the type of an aircraft and the name of a configuration, for example "LS 8, 18 m". An
 * aircraft with one configuration has only the type.
 */
export function aircraftSummary(
  aircraft: PublishedAircraft,
  configurationId: AircraftConfigurationId,
): string {
  let type = aircraftType(aircraft);
  if (aircraft.configurations.length <= 1) return type;
  let configuration = aircraft.configurations.find(({ id }) => id === configurationId);
  return configuration ? `${type}, ${configurationName(configuration)}` : type;
}

/** Returns why a configuration cannot have a name beside the other configurations of its aircraft. */
export function configurationNameProblem(
  name: string,
  others: PublishedAircraftConfiguration[],
): string | undefined {
  if (!name) return m.configuration_name_missing();
  let key = name.toLowerCase();
  let used = others.some((other) => configurationName(other).toLowerCase() === key);
  return used ? m.configuration_name_used() : undefined;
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
    parts.push(`${formatDisplayQuantity(wingArea, area)}\u00a0${area.unit}`);
  }
  return parts.join(', ');
}

/**
 * Returns the number of tanks with their total capacity, for example "2 tanks, 195.5 L". `null` means
 * that the tanks are not known.
 */
export function waterTanksSummary(tanks: WaterTanks | null, units: UnitSettings): string {
  if (tanks === null) return m.water_tanks_unknown();
  if (tanks.length === 0) return m.water_tanks_none();
  let total = tanks.reduce((sum, { capacityLiters }) => sum + capacityLiters, 0);
  let quantity = volumeQuantity(units.volume);
  let volume = `${formatDisplayQuantity(total, quantity)}\u00a0${quantity.unit}`;
  return tanks.length === 1
    ? m.water_tanks_one({ volume })
    : m.water_tanks_count({ count: tanks.length, volume });
}

/** Returns VNE and the stall speed, for example "VNE 280 km/h, VS 69 km/h". */
export function speedsSummary({ vne, stallSpeed }: AircraftSpeeds, units: UnitSettings): string {
  let quantity = speedQuantity(units.speed);
  let text = ({ speedMetersPerSecond }: { speedMetersPerSecond: number }) =>
    `${formatDisplayQuantity(speedMetersPerSecond, quantity)}\u00a0${quantity.unit}`;
  let parts = [vne ? m.speeds_summary_vne({ speed: text(vne) }) : m.speeds_summary_no_vne()];
  if (stallSpeed) parts.push(m.speeds_summary_stall({ speed: text(stallSpeed) }));
  return parts.join(', ');
}

/** Returns the number of flap settings, for example "6 settings". `null` means that it is not known. */
export function flapsSummary(flaps: Flaps | null): string {
  if (flaps === null) return m.flaps_unknown();
  let count = flaps.settings.length;
  if (count === 0) return m.flaps_none();
  return count === 1 ? m.flaps_one() : m.flaps_count({ count });
}

/** Returns the known handicaps, for example "DMSt 108, OLC 108". */
export function handicapsSummary({
  dmstIndex,
  olcHandicap,
}: Pick<PublishedAircraftConfiguration, 'dmstIndex' | 'olcHandicap'>): string {
  let text = (value: number) => formatDisplayQuantity(value, HANDICAP_QUANTITY);
  let parts = [];
  if (dmstIndex !== null) parts.push(m.handicaps_summary_dmst({ value: text(dmstIndex) }));
  if (olcHandicap !== null) parts.push(m.handicaps_summary_olc({ value: text(olcHandicap) }));
  return parts.join(', ') || m.handicap_unknown();
}

/** Returns the masses, for example "Empty 262.5 kg, max. 525 kg". */
export function massesSummary(
  {
    emptyMass,
    maxTakeoffMass,
  }: Pick<PublishedAircraftConfiguration, 'emptyMass' | 'maxTakeoffMass'>,
  units: UnitSettings,
): string {
  let quantity = massQuantity(units.mass);
  let text = (mass: number) => `${formatDisplayQuantity(mass, quantity)}\u00a0${quantity.unit}`;
  let parts = [
    emptyMass === null
      ? m.masses_summary_no_empty()
      : m.masses_summary_empty({ mass: text(emptyMass) }),
  ];
  if (maxTakeoffMass !== null) parts.push(m.masses_summary_max({ mass: text(maxTakeoffMass) }));
  return parts.join(', ');
}

/**
 * Returns the limits of the center of gravity, for example "280 to 400 mm". With limits for several
 * masses, it returns the limits at the lowest mass and the number of masses. `null` means that the
 * limits are not known.
 */
export function limitsSummary(limits: CenterOfGravityLimits | null, units: UnitSettings): string {
  if (limits === null) return m.center_of_gravity_limits_unknown();
  if (limits.type === 'allMasses') return rangeText(limits.range, units.centerOfGravity);
  let range = rangeText(limits.limits[0]!.range, units.centerOfGravity);
  return m.center_of_gravity_limits_count({ range, count: limits.limits.length });
}

/** The spaces that do not break keep each number with its unit. */
function bestGlide(evaluation: PolarEvaluation, units: UnitSettings): string {
  let ratio = Math.round(evaluation.bestGlideRatio);
  let speed = Math.round(convertSpeed(evaluation.bestGlideSpeedMetersPerSecond, units.speed));
  return `${ratio}\u00a0@ ${speed}\u00a0${units.speed}`;
}
