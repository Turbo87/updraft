import type { Locator } from '@playwright/test';

import { expect } from '@playwright/test';

/** Returns the edges of a visible element in CSS pixels. */
export async function box(locator: Locator) {
  let { x, y, width, height } = (await locator.boundingBox())!;
  return { left: x, top: y, right: x + width, bottom: y + height };
}

/** Expects that two visible elements do not cover each other. */
export async function expectApart(first: Locator, second: Locator) {
  await expect(async () => {
    let [a, b] = [await box(first), await box(second)];
    let isApart = a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top;
    expect(isApart, JSON.stringify([a, b])).toBe(true);
  }).toPass();
}
