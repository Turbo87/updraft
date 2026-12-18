import { describe, expect, it } from 'vitest';

import {
  altitudeQuantity,
  formatQuantity,
  formatSigned,
  macCreadyQuantity,
  massQuantity,
  parseQuantity,
  sinkQuantity,
  speedQuantity,
  volumeQuantity,
  wingAreaQuantity,
  wingLoadingQuantity,
} from './quantity.js';

describe('formatQuantity', () => {
  it('rounds a value for its unit', () => {
    expect(formatQuantity(25, speedQuantity('km/h'))).toBe('90');
    expect(formatQuantity(25, speedQuantity('kt'))).toBe('48.6');
    expect(formatQuantity(0.6, sinkQuantity('m/s'))).toBe('0.60');
    expect(formatQuantity(0.6536, sinkQuantity('m/s'))).toBe('0.654');
    expect(formatQuantity(0.6, sinkQuantity('kt'))).toBe('1.17');
    expect(formatQuantity(0.6, sinkQuantity('ft/min'))).toBe('118');
    expect(formatQuantity(346.5, massQuantity('kg'))).toBe('346.5');
    expect(formatQuantity(346.5, massQuantity('lb'))).toBe('763.9');
    expect(formatQuantity(33, wingLoadingQuantity('kg/m²'))).toBe('33.0');
    expect(formatQuantity(33, wingLoadingQuantity('lb/ft²'))).toBe('6.76');
    expect(formatQuantity(1.5, macCreadyQuantity('kt'))).toBe('2.9');
    expect(formatQuantity(1.5, macCreadyQuantity('ft/min'))).toBe('295');
    expect(formatQuantity(10.5, wingAreaQuantity('kg/m²'))).toBe('10.5');
    expect(formatQuantity(10.5, wingAreaQuantity('lb/ft²'))).toBe('113.02');
    expect(formatQuantity(3048, altitudeQuantity('m'))).toBe('3048');
    expect(formatQuantity(2000, altitudeQuantity('ft'))).toBe('6562');
    expect(formatQuantity(5.5, volumeQuantity('L'))).toBe('5.5');
    expect(formatQuantity(5.5, volumeQuantity('US gal'))).toBe('1.45');
  });

  it('shows a value again as the pilot entered it', () => {
    for (let [text, quantity] of [
      ['97.2', speedQuantity('kt')],
      ['0.655', sinkQuantity('m/s')],
      ['1.25', sinkQuantity('kt')],
      ['763.9', massQuantity('lb')],
      ['113.5', wingAreaQuantity('lb/ft²')],
      ['1.45', volumeQuantity('US gal')],
    ] as const) {
      expect(formatQuantity(parseQuantity(text, quantity)!, quantity)).toBe(text);
    }
  });
});

describe('formatSigned', () => {
  it('adds a sign to the rounded value', () => {
    expect(formatSigned(12.4)).toBe('+12');
    expect(formatSigned(-12.6)).toBe('−13');
    expect(formatSigned(1.25, 1)).toBe('+1.3');
    expect(formatSigned(-0.8, 1)).toBe('−0.8');
  });

  it('omits the sign of a value that rounds to zero', () => {
    expect(formatSigned(0)).toBe('0');
    expect(formatSigned(-0.4)).toBe('0');
    expect(formatSigned(0.04, 1)).toBe('0.0');
  });
});

describe('parseQuantity', () => {
  it('accepts a decimal comma, a decimal point, and spaces', () => {
    let quantity = massQuantity('kg');
    expect(parseQuantity(' 346,5 ', quantity)).toBe(346.5);
    expect(parseQuantity('346.5', quantity)).toBe(346.5);
  });

  it('rejects an empty text and a text that is not a number', () => {
    for (let text of ['', ' ', 'abc', '1.2.3', '1e3', 'Infinity', '0x10']) {
      expect(parseQuantity(text, massQuantity('kg'))).toBeNull();
    }
  });
});
