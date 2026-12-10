import { describe, expect, it } from 'vitest';

import { nextSheetSize, settledSheetSize, sheetHeights } from './sheet-sizes.js';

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

describe('settledSheetSize', () => {
  let heights = { peek: 120, half: 440, full: 752 };

  it('returns to the start size after a short drag', () => {
    expect(settledSheetSize(heights, 'half', 480)).toBe('half');
    expect(settledSheetSize(heights, 'half', 400)).toBe('half');
  });

  it('moves one size in the drag direction after a deliberate drag', () => {
    expect(settledSheetSize(heights, 'half', 481)).toBe('full');
    expect(settledSheetSize(heights, 'half', 399)).toBe('peek');
  });

  it('settles at the nearest size after a long drag', () => {
    expect(settledSheetSize(heights, 'full', 200)).toBe('peek');
    expect(settledSheetSize(heights, 'peek', 700)).toBe('full');
  });

  it('stays at the smallest and the largest size', () => {
    expect(settledSheetSize(heights, 'peek', 60)).toBe('peek');
    expect(settledSheetSize(heights, 'full', 800)).toBe('full');
  });
});
