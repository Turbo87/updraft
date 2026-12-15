import type { MassUnit } from '#lib/protocol/generated/MassUnit.js';
import type { VolumeUnit } from '#lib/protocol/generated/VolumeUnit.js';
import type { WingLoadingUnit } from '#lib/protocol/generated/WingLoadingUnit.js';
import type { AltitudeUnit, SpeedUnit, VerticalSpeedUnit } from './units.js';

import { convertAltitude, convertSpeed, convertVerticalSpeed } from './units.js';

const KILOGRAMS_PER_POUND = 0.45359237;
const SQUARE_METERS_PER_SQUARE_FOOT = 0.3048 ** 2;
const LITERS_PER_US_GALLON = 3.785411784;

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

/** Returns the quantity for a volume in liters. */
export function volumeQuantity(unit: VolumeUnit): Quantity {
  return unit === 'L'
    ? { unit, factor: 1, decimals: { min: 0, max: 1 } }
    : { unit, factor: 1 / LITERS_PER_US_GALLON, decimals: { min: 0, max: 2 } };
}

/** Returns the rounded number without its unit. */
export function formatQuantity(value: number, { factor, decimals }: Quantity): string {
  let text = (value * factor).toFixed(decimals.max);
  let removable = decimals.max - decimals.min;
  while (removable-- > 0 && text.endsWith('0')) text = text.slice(0, -1);
  return text.endsWith('.') ? text.slice(0, -1) : text;
}

/** Returns the value in SI units or liters, or `null` if the text is not a number. */
export function parseQuantity(text: string, { factor }: Quantity): number | null {
  let normalized = text.trim().replace(',', '.');
  return /^-?(\d+\.?\d*|\.\d+)$/.test(normalized) ? Number(normalized) / factor : null;
}
