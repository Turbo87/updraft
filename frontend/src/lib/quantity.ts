import type { CenterOfGravityUnit } from '#lib/protocol/generated/CenterOfGravityUnit.js';
import type { MassUnit } from '#lib/protocol/generated/MassUnit.js';
import type { VolumeUnit } from '#lib/protocol/generated/VolumeUnit.js';
import type { WingLoadingUnit } from '#lib/protocol/generated/WingLoadingUnit.js';
import type { AltitudeUnit, SpeedUnit, VerticalSpeedUnit } from './units.js';

import { getLocale } from './paraglide/runtime.js';
import { convertAltitude, convertSpeed, convertVerticalSpeed } from './units.js';

const KILOGRAMS_PER_POUND = 0.45359237;
const SQUARE_METERS_PER_SQUARE_FOOT = 0.3048 ** 2;
const LITERS_PER_US_GALLON = 3.785411784;
const METERS_PER_INCH = 0.0254;

/** How a field shows a value in SI units or liters and reads it back. */
export type Quantity = {
  unit: string;
  /** The number of displayed units in one SI unit or one liter. */
  factor: number;
  /** The limits for the number of decimals. */
  decimals: { min: number; max: number };
};

export function altitudeQuantity(unit: AltitudeUnit): Quantity {
  return { unit, factor: convertAltitude(1, unit), decimals: { min: 0, max: 0 } };
}

export function speedQuantity(unit: SpeedUnit): Quantity {
  return { unit, factor: convertSpeed(1, unit), decimals: { min: 0, max: 1 } };
}

export function sinkQuantity(unit: VerticalSpeedUnit): Quantity {
  let decimals = {
    'm/s': { min: 2, max: 3 },
    kt: { min: 2, max: 2 },
    'ft/min': { min: 0, max: 0 },
  };
  return { unit, factor: convertVerticalSpeed(1, unit), decimals: decimals[unit] };
}

export function macCreadyQuantity(unit: VerticalSpeedUnit): Quantity {
  let decimals = unit === 'ft/min' ? 0 : 1;
  return {
    unit,
    factor: convertVerticalSpeed(1, unit),
    decimals: { min: decimals, max: decimals },
  };
}

export function massQuantity(unit: MassUnit): Quantity {
  return {
    unit,
    factor: unit === 'kg' ? 1 : 1 / KILOGRAMS_PER_POUND,
    decimals: { min: 0, max: 1 },
  };
}

/** Returns the quantity for a wing area. Its unit follows the unit of the wing loading. */
export function wingAreaQuantity(unit: WingLoadingUnit): Quantity {
  let decimals = { min: 0, max: 2 };
  return unit === 'kg/m²'
    ? { unit: 'm²', factor: 1, decimals }
    : { unit: 'ft²', factor: 1 / SQUARE_METERS_PER_SQUARE_FOOT, decimals };
}

export function wingLoadingQuantity(unit: WingLoadingUnit): Quantity {
  return unit === 'kg/m²'
    ? { unit, factor: 1, decimals: { min: 1, max: 1 } }
    : {
        unit,
        factor: SQUARE_METERS_PER_SQUARE_FOOT / KILOGRAMS_PER_POUND,
        decimals: { min: 2, max: 2 },
      };
}

/** Returns the quantity for a volume in liters. */
export function volumeQuantity(unit: VolumeUnit): Quantity {
  return unit === 'L'
    ? { unit, factor: 1, decimals: { min: 0, max: 1 } }
    : { unit, factor: 1 / LITERS_PER_US_GALLON, decimals: { min: 0, max: 2 } };
}

/** Returns the quantity for an arm or a limit of the center of gravity in meters. */
export function centerOfGravityQuantity(unit: CenterOfGravityUnit): Quantity {
  return unit === 'mm'
    ? { unit, factor: 1000, decimals: { min: 0, max: 1 } }
    : { unit, factor: 1 / METERS_PER_INCH, decimals: { min: 0, max: 2 } };
}

/** A handicap such as the DMSt index. It has no unit. */
export const HANDICAP_QUANTITY: Quantity = {
  unit: '',
  factor: 1,
  decimals: { min: 0, max: 2 },
};

/** Returns the rounded number without its unit, in the format of the current locale. */
export function formatDisplayQuantity(value: number, { factor, decimals }: Quantity): string {
  return formatDisplayNumber(value * factor, decimals);
}

/** Returns the rounded number in the format of the current locale. */
export function formatDisplayNumber(value: number, decimals: Quantity['decimals']): string {
  return new Intl.NumberFormat(getLocale(), {
    minimumFractionDigits: decimals.min,
    maximumFractionDigits: decimals.max,
    useGrouping: false,
  }).format(value);
}

/** Returns the rounded number with a decimal point, so that `Number()` can read it. */
export function formatQuantity(value: number, { factor, decimals }: Quantity): string {
  let text = (value * factor).toFixed(decimals.max);
  let removable = decimals.max - decimals.min;
  while (removable-- > 0 && text.endsWith('0')) text = text.slice(0, -1);
  return text.endsWith('.') ? text.slice(0, -1) : text;
}

/**
 * Returns the rounded number with a sign and a decimal point.
 * A value that rounds to zero has no sign.
 */
export function formatSigned(value: number, decimals = 0): string {
  let text = Math.abs(value).toFixed(decimals);
  if (Number(text) === 0) return text;
  return `${value > 0 ? '+' : '−'}${text}`;
}

/** Formats a climb or sink with its sign in the selected unit, without the unit itself. */
export function formatClimb(metersPerSecond: number, unit: VerticalSpeedUnit): string {
  return formatSigned(convertVerticalSpeed(metersPerSecond, unit), unit === 'ft/min' ? 0 : 1);
}

/** Returns the value in SI units or liters, or `null` if the text is not a number. */
export function parseQuantity(text: string, { factor }: Quantity): number | null {
  let normalized = text.trim().replace(',', '.');
  return /^-?(\d+\.?\d*|\.\d+)$/.test(normalized) ? Number(normalized) / factor : null;
}
