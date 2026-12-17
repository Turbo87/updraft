import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../../../../../app.css';
import 'virtual:uno.css';

import { fleetFixture } from '#lib/aircraft.fixture.js';
import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { metricUnits } from '#lib/settings.fixture.js';
import MassesScreen from './MassesScreen.svelte';

const preset = fleetFixture().aircraft[0]!.configurations[0]!;
const { id: configurationId } = preset;

const empty = page.getByRole('textbox', { name: 'Empty mass' });
const emptyArm = page.getByRole('textbox', { name: 'Arm of the empty aircraft' });
const max = page.getByRole('textbox', { name: 'Maximum takeoff mass' });

async function renderScreen(
  values: Partial<PublishedAircraftConfiguration> = {},
  units = metricUnits,
) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  await render(MassesScreen, {
    configuration: { ...preset, ...values },
    subtitle: 'D-0008, 15 m',
    units,
    backHref: '/aircraft',
    backLabel: 'Back to the configuration',
    onChange,
  });
  return onChange;
}

afterEach(() => applyLocaleSetting('en'));

describe('MassesScreen.svelte', () => {
  it('shows the masses of the preset and asks for the mass from the weighing report', async () => {
    await renderScreen();

    await expect.element(empty).toHaveValue('');
    await expect.element(empty).toHaveAttribute('placeholder', '270');
    await expect.element(max).toHaveValue('525');
    await expect.element(empty).toHaveAccessibleDescription(/^Default, please check/);
    await expect
      .element(page.getByRole('button', { name: /from the preset/ }))
      .not.toBeInTheDocument();
  });

  it('shows that the empty mass is not known', async () => {
    await renderScreen({
      emptyMass: null,
      emptyMassFromPreset: false,
      presetEmptyMass: null,
    });

    await expect.element(empty).toHaveValue('');
    await expect.element(empty).toHaveAttribute('placeholder', 'Not set');
    await expect.element(empty).toHaveAccessibleDescription(/^From the weighing report/);
  });

  it('saves each mass alone', async () => {
    let onChange = await renderScreen();

    await empty.fill('262,5');
    await userEvent.keyboard('{Enter}');
    await max.fill('500');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([
      [{ type: 'emptyMass', configurationId, emptyMass: 262.5 }],
      [{ type: 'maxTakeoffMass', configurationId, maxTakeoffMass: 500 }],
    ]);
  });

  it('saves an empty mass that is the same as the typical mass', async () => {
    let onChange = await renderScreen();

    await empty.fill('270');
    await expect.element(empty).toHaveAccessibleDescription(/^From the weighing report/);
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([[{ type: 'emptyMass', configurationId, emptyMass: 270 }]]);
  });

  it('shows an own empty mass that is the same as the typical mass', async () => {
    await renderScreen({ emptyMassFromPreset: false });

    await expect.element(empty).toHaveValue('270');
    await expect.element(empty).toHaveAccessibleDescription(/^From the weighing report/);
  });

  it('restores the typical empty mass with an empty field', async () => {
    let onChange = await renderScreen({ emptyMass: 262.5, emptyMassFromPreset: false });

    await expect.element(empty).toHaveAccessibleDescription(/^From the weighing report/);
    await empty.fill('');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([
      [{ type: 'emptyMass', configurationId, emptyMass: null }],
    ]);
  });

  it('restores the maximum takeoff mass of the preset', async () => {
    let onChange = await renderScreen({ maxTakeoffMass: 500 });

    await page.getByRole('button', { name: 'Use “525” from the preset' }).click();
    expect(onChange.mock.calls).toEqual([
      [{ type: 'maxTakeoffMass', configurationId, maxTakeoffMass: null }],
    ]);
  });

  it('uses the mass unit', async () => {
    let onChange = await renderScreen({}, { ...metricUnits, mass: 'lb' });

    await expect.element(max).toHaveValue('1157.4');
    await empty.fill('600');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls[0]![0].emptyMass).toBeCloseTo(272.155, 3);
  });

  it('rejects a mass that is not above 0', async () => {
    let onChange = await renderScreen();

    for (let text of ['0', '-5', 'abc']) {
      await empty.fill(text);
      await userEvent.keyboard('{Enter}');
      await expect.element(page.getByRole('alert')).toHaveTextContent('Enter a number above 0.');
    }
    expect(onChange).not.toHaveBeenCalled();
  });

  it('saves the arm of the empty aircraft', async () => {
    let onChange = await renderScreen();

    await expect.element(emptyArm).toHaveValue('');
    await emptyArm.fill('612,5');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([
      [{ type: 'emptyArm', configurationId, armMeters: 0.6125 }],
    ]);
  });

  it('warns when the empty mass is not below the maximum takeoff mass', async () => {
    await renderScreen({ emptyMass: 525, emptyMassFromPreset: false });

    await expect
      .element(page.getByText('The empty mass is not below the maximum takeoff mass.'))
      .toBeVisible();
  });
});
