import { describe, expect, it } from 'vitest';

import { nextSheetSize, sheetHeights } from './sheet-sizes.js';

describe('sheetHeights', () => {
  it('fits the header and actions at peek and half of the screen at half', () => {
    expect(sheetHeights({ screen: 800, limit: 752, chrome: 120 })).toEqual({
      peek: 120,
      half: 440,
      full: 752,
    });
  });

  it('keeps room for list rows at half on a short screen', () => {
    expect(sheetHeights({ screen: 400, limit: 352, chrome: 120 })).toEqual({
      peek: 120,
      half: 260,
      full: 352,
    });
  });

  it('limits every height to the full height', () => {
    expect(sheetHeights({ screen: 150, limit: 102, chrome: 120 })).toEqual({
      peek: 102,
      half: 102,
      full: 102,
    });
  });
});

describe('nextSheetSize', () => {
  it('cycles from peek to half to full and back to peek', () => {
    expect(nextSheetSize('peek')).toBe('half');
    expect(nextSheetSize('half')).toBe('full');
    expect(nextSheetSize('full')).toBe('peek');
  });
});
