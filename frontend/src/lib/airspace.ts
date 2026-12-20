import type { Feature, Geometry } from 'geojson';
import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';

import { convertAltitude } from '#lib/units.js';

export const STANDARD_PRESSURE_HPA = 1013.25;

export type AirspaceLimit =
  { unlimited: true } | { referenceDatum: 0 | 1 | 2; unit: 0 | 1 | 6; value: number };

export type AirspaceFrequency = {
  name?: string;
  primary?: boolean;
  remarks?: string;
  unit: 2;
  value: string;
};

export type AirspaceTransponderSetting = {
  code: string;
  primary: boolean;
  remarks?: string;
};

export type AirspaceOperatingPeriod = {
  byNotam: boolean;
  dayOfWeek: number;
  publicHolidaysExcluded: boolean;
  remarks?: string;
  startTime?: string;
  endTime?: string;
  sunrise: boolean;
  sunset: boolean;
};

export type AirspaceProperties = {
  id: string;
  sourceName: string;
  type: number;
  icaoClass: number;
  lowerLimit: AirspaceLimit;
  upperLimit: AirspaceLimit;
  name?: string;
  activity?: number;
  onDemand?: boolean;
  onRequest?: boolean;
  byNotam?: boolean;
  specialAgreement?: boolean;
  requestCompliance?: boolean;
  country?: string | string[];
  frequencies?: AirspaceFrequency[];
  transponderSettings?: AirspaceTransponderSetting[];
  hoursOfOperation?: {
    operatingHours: AirspaceOperatingPeriod[];
    remarks?: string;
  };
  activeFrom?: string;
  activeUntil?: string;
  remarks?: string;
  lowerLimitMin?: AirspaceLimit;
  upperLimitMax?: AirspaceLimit;
};

/**
 * A full airspace feature, as in the `airspace` map source.
 *
 * The features of a MapLibre hit query are not full features. They are clipped
 * to map tiles, and they keep nested properties, such as the limits, only as
 * JSON strings.
 */
export type AirspaceFeature = Feature<Geometry, AirspaceProperties>;

/** Finds the primary item, or the first item if none is primary. */
export function findPrimary<T extends { primary?: boolean }>(items: T[] = []): T | undefined {
  return items.find((item) => item.primary) ?? items[0];
}

/**
 * Formats an airspace limit in the selected altitude unit.
 *
 * Ground, flight levels, and unlimited limits use the short forms `GND`,
 * `FL 95`, and `UNL`. Other limits show a rounded height. Heights above ground
 * end with `AGL`. Heights above mean sea level have no suffix, as on
 * aeronautical charts.
 */
export function formatAirspaceLimit(limit: AirspaceLimit, altitudeUnit: AltitudeUnit): string {
  if ('unlimited' in limit) return 'UNL';
  if (limit.unit === 0 && limit.referenceDatum === 0 && limit.value === 0) return 'GND';
  if (limit.unit === 6 && limit.referenceDatum === 2) return `FL ${limit.value}`;

  let meters = limit.unit === 0 ? limit.value : limit.value * 0.3048;
  let value = Math.round(convertAltitude(meters, altitudeUnit));
  return limit.referenceDatum === 0 ? `${value} ${altitudeUnit} AGL` : `${value} ${altitudeUnit}`;
}

/**
 * Converts a flight level to the altitude in meters above mean sea level that
 * an altimeter set to the QNH shows there.
 *
 * Both altitudes differ by the altitude of the QNH pressure level in the ICAO
 * standard atmosphere.
 */
export function flightLevelAltitude(flightLevel: number, qnhHpa: number): number {
  let pressureAltitude = flightLevel * 100 * 0.3048;
  let qnhAltitude = 44_330.769 * (1 - (qnhHpa / STANDARD_PRESSURE_HPA) ** 0.190263);
  return pressureAltitude - qnhAltitude;
}
