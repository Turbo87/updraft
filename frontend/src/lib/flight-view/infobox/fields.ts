import type { Instruments } from '#lib/protocol/generated/Instruments.js';
import type { PublishedGlidePerformance } from '#lib/protocol/generated/PublishedGlidePerformance.js';
import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
import type { InfoboxValue } from './value';

import { m } from '#lib/paraglide/messages.js';
import { preferredValue } from '#lib/preferred-value.js';

export type InfoboxField = {
  id: string;
  label: string;
  value: InfoboxValue;
  stale: boolean;
};

const MAC_CREADY_LABELS = {
  manual: m.infobox_mc_manual,
  climbs: m.infobox_mc_climbs,
  finalGlide: m.infobox_mc_final_glide,
};

export function flightInfoboxes(
  instruments: Instruments,
  { macCready, macCreadySource }: PublishedGlidePerformance,
  units: UnitSettings,
): InfoboxField[] {
  let { gps, altitudeAgl, derived } = instruments;
  let { altitude, averageVario, wind } = derived ?? {};
  let vario = preferredValue(derived?.vario ?? null, derived?.verticalSpeed ?? null);
  let netto = preferredValue(derived?.netto ?? null, derived?.estimatedNetto ?? null);
  let direct = instruments.trueAirspeed;
  let estimated = derived?.airspeed;
  let tas =
    direct && !direct.stale
      ? direct
      : estimated && !estimated.stale
        ? estimated
        : (direct ?? estimated);
  return [
    {
      id: 'altitude',
      label: m.altitude_label(),
      stale: altitude?.stale ?? false,
      value: {
        kind: 'altitude',
        meters: altitude?.altitudeMslMeters ?? null,
        unit: units.altitude,
      },
    },
    {
      id: 'agl',
      label: m.infobox_agl(),
      stale: altitudeAgl?.stale ?? false,
      value: { kind: 'altitude', meters: altitudeAgl?.meters ?? null, unit: units.altitude },
    },
    {
      id: 'ground-speed',
      label: m.infobox_ground_speed(),
      stale: gps?.stale ?? false,
      value: {
        kind: 'speed',
        metersPerSecond: gps?.groundSpeedMetersPerSecond ?? null,
        unit: units.speed,
      },
    },
    {
      id: 'tas',
      label: m.infobox_tas(),
      stale: tas?.stale ?? false,
      value: { kind: 'speed', metersPerSecond: tas?.metersPerSecond ?? null, unit: units.speed },
    },
    {
      id: 'mac-cready',
      label: MAC_CREADY_LABELS[macCreadySource](),
      stale: false,
      value: {
        kind: 'vertical-speed',
        metersPerSecond: macCready,
        unit: units.verticalSpeed,
        unsigned: true,
      },
    },
    {
      id: 'vario',
      label: vario?.fallback ? m.infobox_vario_uncompensated() : m.infobox_vario(),
      stale: vario?.value.stale ?? false,
      value: {
        kind: 'vertical-speed',
        metersPerSecond: vario?.value.metersPerSecond ?? null,
        unit: units.verticalSpeed,
      },
    },
    {
      id: 'netto',
      label: netto?.fallback ? m.infobox_netto_estimated() : m.infobox_netto(),
      stale: netto?.value.stale ?? false,
      value: {
        kind: 'vertical-speed',
        metersPerSecond: netto?.value.metersPerSecond ?? null,
        unit: units.verticalSpeed,
      },
    },
    {
      id: 'wind-speed',
      label: m.infobox_wind_speed(),
      stale: wind?.stale ?? false,
      value: {
        kind: 'speed',
        metersPerSecond: wind?.speedMetersPerSecond ?? null,
        unit: units.speed,
      },
    },
    {
      id: 'wind-direction',
      label: m.infobox_wind_direction(),
      stale: wind?.stale ?? false,
      value: { kind: 'direction', degrees: wind?.directionDegrees ?? null },
    },
    {
      id: 'average-vario',
      label: m.infobox_average_vario(),
      stale: averageVario?.stale ?? false,
      value: {
        kind: 'vertical-speed',
        metersPerSecond: averageVario?.metersPerSecond ?? null,
        unit: units.verticalSpeed,
      },
    },
  ];
}
