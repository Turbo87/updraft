import type { MassUnit } from '#lib/protocol/generated/MassUnit.js';
import type { WingLoadingUnit } from '#lib/protocol/generated/WingLoadingUnit.js';
import type { SpeedUnit, VerticalSpeedUnit } from './units.js';

import { convertSpeed, convertVerticalSpeed } from './units.js';

const KILOGRAMS_PER_POUND = 0.45359237;
const SQUARE_METERS_PER_SQUARE_FOOT = 0.3048 ** 2;

/** How a field shows an SI value and reads it back. */
export type Quantity = {
  unit: string;
  /** The number of displayed units in one SI unit. */
  factor: number;
  /** The limits for the number of decimals. */
  decimals: { min: number; max: number };
};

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

/** Returns the rounded number without its unit. */
export function formatQuantity(value: number, { factor, decimals }: Quantity): string {
  let text = (value * factor).toFixed(decimals.max);
  let removable = decimals.max - decimals.min;
  while (removable-- > 0 && text.endsWith('0')) text = text.slice(0, -1);
  return text.endsWith('.') ? text.slice(0, -1) : text;
}

/** Returns the SI value, or `null` if the text is not a number. */
export function parseQuantity(text: string, { factor }: Quantity): number | null {
  let normalized = text.trim().replace(',', '.');
  return /^-?(\d+\.?\d*|\.\d+)$/.test(normalized) ? Number(normalized) / factor : null;
}
