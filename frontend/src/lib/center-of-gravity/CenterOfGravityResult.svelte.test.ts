import type { CenterOfGravity } from '#lib/protocol/generated/CenterOfGravity.js';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { centerOfGravityFixture } from '#lib/center-of-gravity.fixture.js';
import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { metricUnits } from '#lib/settings.fixture.js';
import CenterOfGravityResult from './CenterOfGravityResult.svelte';

const props = { masses: [270, 600] as [number, number], units: metricUnits };
const chart = page.getByRole('img', { name: /^Limits of the center of gravity/ });

afterEach(() => applyLocaleSetting('en'));

describe('CenterOfGravityResult.svelte', () => {
  it('shows the current point and the point after the water dump', async () => {
    await render(CenterOfGravityResult, { ...props, centerOfGravity: centerOfGravityFixture() });

    await expect.element(page.getByText(/^340\smm,\s*within the limits$/)).toBeVisible();
    await expect.element(page.getByText('Limits 306 to 398 mm. Caution from 375 mm')).toBeVisible();
    await expect.element(page.getByText('Now 37 %')).toBeVisible();
    await expect.element(page.getByText('After the water dump 97 %')).toBeVisible();
    await expect.element(page.getByText(/flight manual has priority/)).toBeVisible();
    await expect.element(chart.getByText('560', { exact: true })).toBeVisible();
    await expect.element(chart.getByText('340', { exact: true })).toBeVisible();
  });

  it('says that the current point is in the caution zone', async () => {
    let centerOfGravity = centerOfGravityFixture({ inCautionZone: true });
    let view = await render(CenterOfGravityResult, { ...props, centerOfGravity });
    await expect.element(page.getByText(/^340\smm,\s*in the caution zone$/)).toBeVisible();

    // A violated limit is more important.
    centerOfGravity = { ...centerOfGravity, problem: 'massTooHigh' };
    await view.rerender({ ...props, centerOfGravity });
    await expect.element(page.getByText(/caution zone$/)).not.toBeInTheDocument();
  });

  it('shows no point after a dump without water', async () => {
    let centerOfGravity = centerOfGravityFixture({ dump: null });
    await render(CenterOfGravityResult, { ...props, centerOfGravity });

    await expect.element(chart).toBeVisible();
    await expect.element(page.getByText(/water dump/)).not.toBeInTheDocument();
  });

  it('names the problem of the current point and of the dump', async () => {
    let { dump } = centerOfGravityFixture();
    let centerOfGravity = centerOfGravityFixture({ dump: { ...dump!, problem: 'tooFarAft' } });
    let view = await render(CenterOfGravityResult, { ...props, centerOfGravity });
    await expect.element(page.getByText('Too far aft during the water dump')).toBeVisible();

    centerOfGravity = { ...centerOfGravity, problem: 'tooFarForward' };
    await view.rerender({ ...props, centerOfGravity });
    await expect.element(page.getByText(/^340\smm,\s*too far forward$/)).toBeVisible();
    await expect.element(page.getByText('Too far aft during the water dump')).toBeVisible();

    centerOfGravity = { ...centerOfGravity, problem: 'massTooHigh' };
    await view.rerender({ ...props, centerOfGravity });
    await expect.element(page.getByText(/but the mass is above the limits$/)).toBeVisible();
  });

  it('opens the page with a missing value', async () => {
    let onEnter = vi.fn();
    let water = { type: 'water' as const, tank: 'Tail' };
    let centerOfGravity: CenterOfGravity = {
      type: 'missing',
      arms: [{ type: 'emptyAircraft' }, water],
      limits: true,
    };
    await render(CenterOfGravityResult, { ...props, centerOfGravity, onEnter });

    await expect.element(page.getByText('Not available')).toBeVisible();
    await expect.element(chart).not.toBeInTheDocument();
    await page.getByRole('button', { name: 'Limits of the center of gravity Not set' }).click();
    await page.getByRole('button', { name: 'Water: Tail No arm' }).click();
    expect(onEnter.mock.calls).toEqual([['limits'], [water]]);
  });
});
