import { describe, expect, it } from 'vitest';

import { formatCapacity, formatWater, roundWater, stepWater, waterStep } from './water.js';

const LITERS_PER_US_GALLON = 3.785411784;

describe('formatWater', () => {
  it('shows tenths of a liter for a tank of at most 10 L', () => {
    expect(formatWater(2.83, 5.8, 'L')).toBe('2.8');
    expect(formatWater(3, 10, 'L')).toBe('3.0');
    expect(formatWater(3, 10.1, 'L')).toBe('3');
  });

  it('rounds to full liters and to tenths of a gallon', () => {
    expect(formatWater(97.67, 190, 'L')).toBe('98');
    expect(formatWater(97.67, 190, 'US gal')).toBe('25.8');
  });

  it('is never higher than the capacity', () => {
    expect(formatCapacity(5.8, 'L')).toBe('5.8');
    expect(formatWater(5.8, 5.8, 'L')).toBe('5.8');
    expect(formatWater(180.7, 180.7, 'L')).toBe('180.7');
  });
});

describe('roundWater', () => {
  it('rounds to the displayed number from zero to the capacity', () => {
    expect(roundWater(97.67, 190, 'L')).toBe(98);
    expect(roundWater(-3, 190, 'L')).toBe(0);
    expect(roundWater(5.74, 5.8, 'L')).toBe(5.7);
    expect(roundWater(200, 190, 'L')).toBe(190);
    expect(roundWater(10.04 * LITERS_PER_US_GALLON, 190, 'US gal')).toBeCloseTo(
      10 * LITERS_PER_US_GALLON,
      9,
    );
  });
});

describe('stepWater', () => {
  it('counts from the displayed number', () => {
    expect(stepWater(97.67, 5, 190, 'L')).toBe(103);
    expect(stepWater(5.8, -0.5, 5.8, 'L')).toBe(5.3);
    expect(stepWater(5.5, 0.5, 5.8, 'L')).toBe(5.8);
    expect(stepWater(180.7, -5, 180.7, 'L')).toBe(176);
    expect(stepWater(3, -5, 190, 'L')).toBe(0);
    expect(stepWater(0, 0.2, 5.8, 'US gal')).toBeCloseTo(0.2 * LITERS_PER_US_GALLON, 9);
  });
});

describe('waterStep', () => {
  it('is smaller for a tank of at most 10 L', () => {
    expect(waterStep(10, 'L')).toBe(0.5);
    expect(waterStep(10.1, 'L')).toBe(1);
    expect(waterStep(10, 'US gal')).toBe(0.1);
    expect(waterStep(10.1, 'US gal')).toBe(0.2);
  });

  it('is larger for a tank of 50 L or more', () => {
    expect(waterStep(50, 'L')).toBe(5);
    expect(waterStep(49.9, 'L')).toBe(1);
    expect(waterStep(50, 'US gal')).toBe(1);
    expect(waterStep(49.9, 'US gal')).toBe(0.2);
  });
});
