import { describe, expect, it } from 'vitest';

import {
  formatCapacity,
  formatTankVolume,
  roundTankVolume,
  stepTankVolume,
  tankVolumeStep,
} from './tank-volume.js';

const LITERS_PER_US_GALLON = 3.785411784;

describe('formatTankVolume', () => {
  it('shows tenths of a liter for a tank of at most 10 L', () => {
    expect(formatTankVolume(2.83, 5.8, 'L')).toBe('2.8');
    expect(formatTankVolume(3, 10, 'L')).toBe('3.0');
    expect(formatTankVolume(3, 10.1, 'L')).toBe('3');
  });

  it('rounds to full liters and to tenths of a gallon', () => {
    expect(formatTankVolume(97.67, 190, 'L')).toBe('98');
    expect(formatTankVolume(97.67, 190, 'US gal')).toBe('25.8');
  });

  it('is never higher than the capacity', () => {
    expect(formatCapacity(5.8, 'L')).toBe('5.8');
    expect(formatTankVolume(5.8, 5.8, 'L')).toBe('5.8');
    expect(formatTankVolume(180.7, 180.7, 'L')).toBe('180.7');
  });
});

describe('roundTankVolume', () => {
  it('rounds to the displayed number from zero to the capacity', () => {
    expect(roundTankVolume(97.67, 190, 'L')).toBe(98);
    expect(roundTankVolume(-3, 190, 'L')).toBe(0);
    expect(roundTankVolume(5.74, 5.8, 'L')).toBe(5.7);
    expect(roundTankVolume(200, 190, 'L')).toBe(190);
    expect(roundTankVolume(10.04 * LITERS_PER_US_GALLON, 190, 'US gal')).toBeCloseTo(
      10 * LITERS_PER_US_GALLON,
      9,
    );
  });
});

describe('stepTankVolume', () => {
  it('counts from the displayed number', () => {
    expect(stepTankVolume(97.67, 5, 190, 'L')).toBe(103);
    expect(stepTankVolume(5.8, -0.5, 5.8, 'L')).toBe(5.3);
    expect(stepTankVolume(5.5, 0.5, 5.8, 'L')).toBe(5.8);
    expect(stepTankVolume(180.7, -5, 180.7, 'L')).toBe(176);
    expect(stepTankVolume(3, -5, 190, 'L')).toBe(0);
    expect(stepTankVolume(0, 0.2, 5.8, 'US gal')).toBeCloseTo(0.2 * LITERS_PER_US_GALLON, 9);
  });
});

describe('tankVolumeStep', () => {
  it('is smaller for a tank of at most 10 L', () => {
    expect(tankVolumeStep(10, 'L')).toBe(0.5);
    expect(tankVolumeStep(10.1, 'L')).toBe(1);
    expect(tankVolumeStep(10, 'US gal')).toBe(0.1);
    expect(tankVolumeStep(10.1, 'US gal')).toBe(0.2);
  });

  it('is larger for a tank of 50 L or more', () => {
    expect(tankVolumeStep(50, 'L')).toBe(5);
    expect(tankVolumeStep(49.9, 'L')).toBe(1);
    expect(tankVolumeStep(50, 'US gal')).toBe(1);
    expect(tankVolumeStep(49.9, 'US gal')).toBe(0.2);
  });
});
