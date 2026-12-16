import type { VolumeUnit } from '#lib/protocol/generated/VolumeUnit.js';
import type { Quantity } from './quantity.js';

import { formatDisplayQuantity, formatQuantity, volumeQuantity } from './quantity.js';

/** Returns the quantity for the capacity of a tank beside its water. */
function capacityQuantity(unit: VolumeUnit): Quantity {
  return { ...volumeQuantity(unit), decimals: { min: 0, max: 1 } };
}

/** The largest capacity in liters of a small tank, such as a tail tank. */
const MAX_SMALL_CAPACITY = 10;

/**
 * Returns the quantity for the water in a tank. Only a small tank has tenths of a
 * liter, because the pilot knows the water in a large tank only roughly.
 */
function waterQuantity(capacityLiters: number, unit: VolumeUnit): Quantity {
  let decimals = unit === 'L' && capacityLiters > MAX_SMALL_CAPACITY ? 0 : 1;
  return { ...volumeQuantity(unit), decimals: { min: decimals, max: decimals } };
}

/** Returns the capacity without its unit, in the format of the current locale. */
export function formatCapacity(capacityLiters: number, unit: VolumeUnit): string {
  return formatDisplayQuantity(capacityLiters, capacityQuantity(unit));
}

/**
 * Returns the water without its unit, in the format of the current locale.
 *
 * The number is never higher than the formatted capacity, also when the capacity
 * is not a round number.
 */
export function formatWater(liters: number, capacityLiters: number, unit: VolumeUnit): string {
  let quantity = waterQuantity(capacityLiters, unit);
  let water = Number(formatQuantity(liters, quantity));
  let capacity = Number(formatQuantity(capacityLiters, capacityQuantity(unit)));
  return water > capacity
    ? formatCapacity(capacityLiters, unit)
    : formatDisplayQuantity(liters, quantity);
}

/** Returns the amount that has the same displayed number, from zero to the capacity. */
export function roundWater(liters: number, capacityLiters: number, unit: VolumeUnit): number {
  let { factor, decimals } = waterQuantity(capacityLiters, unit);
  let rounded = Number((liters * factor).toFixed(decimals.max)) / factor;
  return Math.min(capacityLiters, Math.max(0, rounded));
}

/**
 * Returns the smallest change of the water in the display unit. It is the last
 * displayed digit.
 */
export function waterResolution(capacityLiters: number, unit: VolumeUnit): number {
  return 10 ** -waterQuantity(capacityLiters, unit).decimals.max;
}

/**
 * Returns the step in the display unit for a button that corrects one tank. A larger
 * tank has a larger step.
 */
export function waterStep(capacityLiters: number, unit: VolumeUnit): number {
  if (capacityLiters <= MAX_SMALL_CAPACITY) return unit === 'L' ? 0.5 : 0.1;
  if (capacityLiters < 50) return unit === 'L' ? 1 : 0.2;
  return unit === 'L' ? 5 : 1;
}

/** Returns the water after a step in the display unit, from zero to the capacity. */
export function stepWater(
  liters: number,
  step: number,
  capacityLiters: number,
  unit: VolumeUnit,
): number {
  let { factor } = volumeQuantity(unit);
  // Counts from the displayed number, so that the steps stay on round numbers.
  let start = Number(formatQuantity(liters, waterQuantity(capacityLiters, unit)));
  return roundWater((start + step) / factor, capacityLiters, unit);
}
