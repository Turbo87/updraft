import type { Locator } from 'vitest/browser';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../app.css';

import AirspaceLimits from './AirspaceLimits.svelte';

function expectAbove(upper: Locator, lower: Locator) {
  expect(upper.element().getBoundingClientRect().bottom).toBeLessThanOrEqual(
    lower.element().getBoundingClientRect().top,
  );
}

describe('AirspaceLimits.svelte', () => {
  it('shows the upper limit above the lower limit', async () => {
    render(AirspaceLimits, {
      upper: { referenceDatum: 1, unit: 1, value: 5000 },
      lower: { referenceDatum: 0, unit: 0, value: 0 },
      altitudeUnit: 'ft',
    });

    await expect.element(page.getByText('5000 ft', { exact: true })).toBeVisible();
    expectAbove(page.getByText('5000 ft', { exact: true }), page.getByText('GND'));
  });

  it('uses the selected altitude unit', async () => {
    render(AirspaceLimits, {
      upper: { unlimited: true },
      lower: { referenceDatum: 0, unit: 1, value: 1000 },
      altitudeUnit: 'm',
    });

    await expect.element(page.getByText('UNL')).toBeVisible();
    await expect.element(page.getByText('305 m AGL')).toBeVisible();
  });

  it('names each limit for assistive technology', async () => {
    render(AirspaceLimits, {
      upper: { referenceDatum: 2, unit: 6, value: 95 },
      lower: { referenceDatum: 1, unit: 1, value: 4500 },
      altitudeUnit: 'ft',
    });

    await expect.element(page.getByText('Upper limit')).toBeInTheDocument();
    await expect.element(page.getByText('Lower limit')).toBeInTheDocument();
  });
});
