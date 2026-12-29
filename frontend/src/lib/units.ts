import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { SpeedUnit } from '#lib/protocol/generated/SpeedUnit.js';
import type { VerticalSpeedUnit } from '#lib/protocol/generated/VerticalSpeedUnit.js';

import { getLocale } from './paraglide/runtime.js';

export type { AltitudeUnit, DistanceUnit, SpeedUnit, VerticalSpeedUnit };

const metersPerFoot = 0.3048;
const metersPerMile = 1_609.344;
const metersPerNauticalMile = 1_852;
const secondsPerHour = 3_600;
const secondsPerMinute = 60;

export function convertAltitude(meters: number, unit: AltitudeUnit): number {
  switch (unit) {
    case 'm':
      return meters;
    case 'ft':
      return meters / metersPerFoot;
  }
}

/** Formats an altitude as a whole number in the selected unit, without the unit itself. */
export function formatAltitude(meters: number, unit: AltitudeUnit): string {
  return `${Math.round(convertAltitude(meters, unit))}`.replace('-', '−');
}

/** Formats an arrival margin in meters as a whole number with a sign, like the map label. */
export function formatArrivalHeight(marginMeters: number, unit: AltitudeUnit): string {
  let height = Math.round(convertAltitude(marginMeters, unit));
  return height >= 0 ? `+${height}` : `−${Math.abs(height)}`;
}

export function convertDistance(meters: number, unit: DistanceUnit): number {
  switch (unit) {
    case 'km':
      return meters / 1_000;
    case 'mi':
      return meters / metersPerMile;
    case 'nm':
      return meters / metersPerNauticalMile;
  }
}

/**
 * Formats a distance in the selected unit and the format of the current locale, without the unit
 * itself. Distances that round to 10 or more have no decimal, so that they fit on narrow screens.
 */
export function formatDistance(meters: number, unit: DistanceUnit): string {
  let distance = convertDistance(meters, unit);
  let decimals = distance < 9.95 ? 1 : 0;
  return new Intl.NumberFormat(getLocale(), {
    minimumFractionDigits: decimals,
    maximumFractionDigits: decimals,
    useGrouping: false,
  }).format(distance);
}

export function convertSpeed(metersPerSecond: number, unit: SpeedUnit): number {
  switch (unit) {
    case 'km/h':
      return (metersPerSecond * secondsPerHour) / 1_000;
    case 'mph':
      return (metersPerSecond * secondsPerHour) / metersPerMile;
    case 'kt':
      return (metersPerSecond * secondsPerHour) / metersPerNauticalMile;
  }
}

export function convertVerticalSpeed(metersPerSecond: number, unit: VerticalSpeedUnit): number {
  switch (unit) {
    case 'm/s':
      return metersPerSecond;
    case 'ft/min':
      return (metersPerSecond * secondsPerMinute) / metersPerFoot;
    case 'kt':
      return (metersPerSecond * secondsPerHour) / metersPerNauticalMile;
  }
}

/** Formats a direction in degrees from 0 to 360 with three digits, such as `045°`. */
export function formatBearing(degrees: number): string {
  return `${String(Math.round(degrees) % 360).padStart(3, '0')}°`;
}
