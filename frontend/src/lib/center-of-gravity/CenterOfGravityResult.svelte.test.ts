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
const points = page.getByRole('listitem');

afterEach(() => applyLocaleSetting('en'));

describe('CenterOfGravityResult.svelte', () => {
  it('shows the status of the current point and of the point after the water dump', async () => {
    await render(CenterOfGravityResult, { ...props, centerOfGravity: centerOfGravityFixture() });

    await expect
      .element(points.nth(0))
      .toHaveTextContent(/^Now: 340\smm, 37\s%\s*Within the limits$/);
    await expect
      .element(points.nth(1))
      .toHaveTextContent(/^After the dump: 394\smm, 97\s%\s*In the caution zone$/);
    await expect.element(page.getByText(/flight manual has priority/)).toBeVisible();
    await expect.element(chart.getByText('560', { exact: true })).toBeVisible();
    await expect.element(chart.getByText('340', { exact: true })).toBeVisible();
  });

  it('shows only the current point without water', async () => {
    let centerOfGravity = centerOfGravityFixture({ dump: null });
    await render(CenterOfGravityResult, { ...props, centerOfGravity });

    await expect.element(points).toHaveLength(1);
    await expect.element(page.getByText(/the dump/)).not.toBeInTheDocument();
  });

  it('names each status', async () => {
    let view = await render(CenterOfGravityResult, {
      ...props,
      centerOfGravity: centerOfGravityFixture({ status: 'caution', endStatus: 'tooFarAft' }),
    });
    await expect.element(points.nth(0)).toHaveTextContent(/In the caution zone$/);
    await expect.element(points.nth(1)).toHaveTextContent(/Too far aft$/);

    let centerOfGravity = centerOfGravityFixture({
      status: 'massTooHigh',
      endStatus: 'tooFarForward',
    });
    await view.rerender({ ...props, centerOfGravity });
    await expect.element(points.nth(0)).toHaveTextContent(/Mass above the limits$/);
    await expect.element(points.nth(1)).toHaveTextContent(/Too far forward$/);
  });

  it('names a worse status on the path of the water dump', async () => {
    for (let [pathStatus, text] of [
      ['caution', 'In the caution zone during the dump'],
      ['tooFarForward', 'Too far forward during the dump'],
      ['tooFarAft', 'Too far aft during the dump'],
    ] as const) {
      let centerOfGravity = centerOfGravityFixture({ endStatus: 'within', pathStatus });
      let view = await render(CenterOfGravityResult, { ...props, centerOfGravity });
      await expect.element(points.nth(1)).toHaveTextContent(/Within the limits/);
      await expect.element(points.nth(1)).toHaveTextContent(text);
      await view.unmount();
    }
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
