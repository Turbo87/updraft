import type { CenterOfGravityLimits } from '#lib/protocol/generated/CenterOfGravityLimits.js';
import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { fleetFixture, JS3_LIMITS } from '#lib/aircraft.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import CenterOfGravityScreen from './CenterOfGravityScreen.svelte';

const preset = fleetFixture().aircraft[0]!.configurations[0]!;
const ownValues = { ...preset, presetCenterOfGravityLimits: null };
const byMass = { ...ownValues, centerOfGravityLimits: JS3_LIMITS };

const button = (name: string | RegExp) => page.getByRole('button', { name });
const field = (name: string | RegExp) => page.getByRole('textbox', { name });
const sheet = page.getByRole('dialog');

async function renderScreen(configuration: PublishedAircraftConfiguration, units = metricUnits) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  await render(CenterOfGravityScreen, {
    configuration,
    centerOfGravity: null,
    subtitle: 'D-0008, 15 m',
    units,
    backHref: '/aircraft',
    backLabel: 'Back to the configuration',
    onChange,
  });
  return onChange;
}

function changeTo(limits: CenterOfGravityLimits | null) {
  return { type: 'centerOfGravityLimits', configurationId: preset.id, limits };
}

function range(forwardMeters: number, aftMeters: number, cautionMeters: number | null = null) {
  return { forwardMeters, cautionMeters, aftMeters };
}

describe('CenterOfGravityScreen.svelte', () => {
  it('changes the limits for all masses', async () => {
    let onChange = await renderScreen(preset);

    await expect.element(button(/from the preset/)).not.toBeInTheDocument();
    await button('For all masses 280 to 400 mm').click();
    // Without limits, the configuration uses the preset again. The button on the page does this.
    await expect.element(button('Remove limits')).not.toBeInTheDocument();
    await field(/^Aft limit/).fill('390,5');
    await button('Save').click();

    let limits = { type: 'allMasses' as const, range: range(0.28, 0.3905) };
    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo(limits));
    await expect.element(sheet).not.toBeInTheDocument();
  });

  it('changes the start of the caution zone', async () => {
    let onChange = await renderScreen(preset);

    await button(/^For all masses/).click();
    let caution = field(/^Caution zone from/);
    await expect.element(caution).toHaveValue('');
    for (let outside of ['270', '410', 'abc']) {
      await caution.fill(outside);
      await button('Save').click();
      await expect.element(caution).toHaveAttribute('aria-invalid', 'true');
    }
    expect(onChange).not.toHaveBeenCalled();

    await caution.fill('370');
    await button('Save').click();
    let limits = { type: 'allMasses' as const, range: range(0.28, 0.4, 0.37) };
    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo(limits));
  });

  it('asks for the mass of the existing limits before it adds another mass', async () => {
    let onChange = await renderScreen(preset);

    await button('Add limits for another mass').click();
    await field('Mass for the limits 280 to 400 mm').fill('525');
    await field(/^Mass(?! for)/).fill('525');
    await field(/^Forward limit/).fill('270');
    await field(/^Aft limit/).fill('400');
    await button('Save').click();
    await expect.element(page.getByText('Other limits have this mass.')).toBeVisible();
    expect(onChange).not.toHaveBeenCalled();

    await field(/^Mass(?! for)/).fill('350');
    await button('Save').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith(
      changeTo({
        type: 'byMass',
        limits: [
          { mass: 350, range: range(0.27, 0.4) },
          { mass: 525, range: range(0.28, 0.4) },
        ],
      }),
    );
  });

  it('removes one of several masses', async () => {
    let onChange = await renderScreen(byMass);

    await button('At 400 kg Caution from 366 mm 270 to 398 mm').click();
    await button('Remove limits').click();
    let [lowest, , highest] = JS3_LIMITS.type === 'byMass' ? JS3_LIMITS.limits : [];
    expect(onChange).toHaveBeenCalledExactlyOnceWith(
      changeTo({ type: 'byMass', limits: [lowest!, highest!] }),
    );
  });

  it('makes the last limits valid for all masses', async () => {
    let limits = JS3_LIMITS.type === 'byMass' ? JS3_LIMITS.limits.slice(1) : [];
    let onChange = await renderScreen({
      ...ownValues,
      centerOfGravityLimits: { type: 'byMass', limits },
    });

    await button(/^At 400 kg/).click();
    await button('Remove limits').click();
    let range = limits[1]!.range;
    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo({ type: 'allMasses', range }));
  });

  it('adds and removes the only limits without a preset', async () => {
    let onChange = await renderScreen({ ...ownValues, centerOfGravityLimits: null });
    await expect.element(page.getByText(/does not know the limits/)).toBeVisible();

    await button('Add limits').click();
    await expect.element(field(/^Mass(?! for)/)).not.toBeInTheDocument();
    await field(/^Forward limit/).fill('400');
    await field(/^Aft limit/).fill('300');
    await button('Save').click();
    await expect.element(page.getByText(/must be behind the forward limit/)).toBeVisible();
    await field(/^Forward limit/).fill('-50');
    await button('Save').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith(
      changeTo({ type: 'allMasses', range: range(-0.05, 0.3) }),
    );
  });

  it('removes the only limits without a preset', async () => {
    let onChange = await renderScreen(ownValues);

    await button(/^For all masses/).click();
    await button('Remove limits').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo(null));
  });

  it('restores the limits of the preset', async () => {
    let onChange = await renderScreen({ ...preset, centerOfGravityLimits: JS3_LIMITS });

    await button('Use “280 to 400 mm” from the preset').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo(null));
  });

  it('uses the units', async () => {
    let onChange = await renderScreen(byMass, {
      ...metricUnits,
      mass: 'lb',
      centerOfGravity: 'in',
    });

    await button('At 716.5 lb Caution from 14.4 in 10.6 to 15.7 in').click();
    // A rounded value that the pilot does not change stays exact.
    await button('Save').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo(JS3_LIMITS));
  });
});
