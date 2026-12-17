import type { VolumeUnit } from '#lib/protocol/generated/VolumeUnit.js';
import type { Quantity } from './quantity.js';

import { formatDisplayQuantity, formatQuantity, volumeQuantity } from './quantity.js';

/** Returns the quantity for the capacity of a tank beside the amount in it. */
function capacityQuantity(unit: VolumeUnit): Quantity {
  return { ...volumeQuantity(unit), decimals: { min: 0, max: 1 } };
}

/** The largest capacity in liters of a small tank, such as a tail tank. */
const MAX_SMALL_CAPACITY = 10;

/**
 * Returns the quantity for the amount in a tank. Only a small tank has tenths of a
 * liter, because the pilot knows the amount in a large tank only roughly.
 */
function tankVolumeQuantity(capacityLiters: number, unit: VolumeUnit): Quantity {
  let decimals = unit === 'L' && capacityLiters > MAX_SMALL_CAPACITY ? 0 : 1;
  return { ...volumeQuantity(unit), decimals: { min: decimals, max: decimals } };
}

/** Returns the capacity without its unit, in the format of the current locale. */
export function formatCapacity(capacityLiters: number, unit: VolumeUnit): string {
  return formatDisplayQuantity(capacityLiters, capacityQuantity(unit));
}

/**
 * Returns the amount in a tank without its unit, in the format of the current locale.
 *
 * The number is never higher than the formatted capacity, also when the capacity
 * is not a round number.
 */
export function formatTankVolume(liters: number, capacityLiters: number, unit: VolumeUnit): string {
  let quantity = tankVolumeQuantity(capacityLiters, unit);
  let amount = Number(formatQuantity(liters, quantity));
  let capacity = Number(formatQuantity(capacityLiters, capacityQuantity(unit)));
  return amount > capacity
    ? formatCapacity(capacityLiters, unit)
    : formatDisplayQuantity(liters, quantity);
}

/** Returns the amount that has the same displayed number, from zero to the capacity. */
export function roundTankVolume(liters: number, capacityLiters: number, unit: VolumeUnit): number {
  let { factor, decimals } = tankVolumeQuantity(capacityLiters, unit);
  let rounded = Number((liters * factor).toFixed(decimals.max)) / factor;
  return Math.min(capacityLiters, Math.max(0, rounded));
}

/**
 * Returns the smallest change of the amount in the display unit. It is the last
 * displayed digit.
 */
export function tankVolumeResolution(capacityLiters: number, unit: VolumeUnit): number {
  return 10 ** -tankVolumeQuantity(capacityLiters, unit).decimals.max;
}

/**
 * Returns the step in the display unit for a button that corrects one tank. A larger
 * tank has a larger step.
 */
export function tankVolumeStep(capacityLiters: number, unit: VolumeUnit): number {
  if (capacityLiters <= MAX_SMALL_CAPACITY) return unit === 'L' ? 0.5 : 0.1;
  if (capacityLiters < 50) return unit === 'L' ? 1 : 0.2;
  return unit === 'L' ? 5 : 1;
}

/** Returns the amount after a step in the display unit, from zero to the capacity. */
export function stepTankVolume(
  liters: number,
  step: number,
  capacityLiters: number,
  unit: VolumeUnit,
): number {
  let { factor } = volumeQuantity(unit);
  // Counts from the displayed number, so that the steps stay on round numbers.
  let start = Number(formatQuantity(liters, tankVolumeQuantity(capacityLiters, unit)));
  return roundTankVolume((start + step) / factor, capacityLiters, unit);
}
