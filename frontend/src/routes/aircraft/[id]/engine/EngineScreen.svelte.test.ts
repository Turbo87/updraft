import type { Engine } from '#lib/protocol/generated/Engine.js';
import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { fleetFixture, NO_FUEL } from '#lib/aircraft.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import EngineScreen from './EngineScreen.svelte';

const [ls8] = fleetFixture().aircraft;
const SELF_LAUNCH_PETROL: Engine = { type: 'selfLaunch', drive: 'petrol' };
const FUEL = { capacityLiters: 22, consumptionLitersPerHour: 20, armMeters: 0.335 };

const none = page.getByRole('radio', { name: 'None' });
const sustainer = page.getByRole('radio', { name: 'Sustainer' });
const selfLaunch = page.getByRole('radio', { name: 'Self-launch' });
const petrol = page.getByRole('radio', { name: 'Petrol' });
const electric = page.getByRole('radio', { name: 'Electric' });
const jet = page.getByRole('radio', { name: 'Jet' });
const usePreset = page.getByRole('button', { name: 'Use “Self-launch, petrol” from the preset' });
const capacity = page.getByRole('textbox', { name: 'Fuel capacity' });
const consumption = page.getByRole('textbox', { name: 'Consumption' });
const arm = page.getByRole('textbox', { name: 'Arm of the fuel' });
const sign = page.getByRole('button', { name: 'Change the sign of the arm' });

async function renderScreen(values: Partial<PublishedAircraft> = {}, units = metricUnits) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  await render(EngineScreen, {
    aircraft: {
      ...ls8!,
      engine: SELF_LAUNCH_PETROL,
      presetEngine: SELF_LAUNCH_PETROL,
      fuel: FUEL,
      presetFuel: FUEL,
      ...values,
    },
    units,
    backHref: '/aircraft',
    backLabel: 'Back to the aircraft',
    onChange,
  });
  return onChange;
}

describe('EngineScreen.svelte', () => {
  it('changes the use and the drive alone', async () => {
    let onChange = await renderScreen();
    await expect.element(selfLaunch).toBeChecked();
    await expect.element(petrol).toBeChecked();
    await expect.element(usePreset).not.toBeInTheDocument();

    await page.getByText('Sustainer').click();
    await page.getByText('Jet').click();
    await page.getByText('None').click();
    expect(onChange.mock.calls).toEqual([
      [{ type: 'engine', engine: { type: 'sustainer', drive: 'petrol' } }],
      [{ type: 'engine', engine: { type: 'selfLaunch', drive: 'jet' } }],
      [{ type: 'engine', engine: { type: 'none' } }],
    ]);
  });

  it('restores the engine of the preset', async () => {
    let onChange = await renderScreen({ engine: { type: 'sustainer', drive: 'jet' } });
    await expect.element(page.getByText('Preset: Self-launch, petrol')).toBeVisible();

    await usePreset.click();
    expect(onChange.mock.calls).toEqual([[{ type: 'engine', engine: null }]]);
  });

  it('starts with the drive of the preset', async () => {
    let onChange = await renderScreen({ engine: { type: 'none' } });
    await expect.element(petrol).not.toBeInTheDocument();

    await page.getByText('Sustainer').click();
    expect(onChange.mock.calls).toEqual([
      [{ type: 'engine', engine: { type: 'sustainer', drive: 'petrol' } }],
    ]);
  });

  it('saves a new engine only with its drive', async () => {
    let onChange = await renderScreen({ engine: { type: 'none' }, presetEngine: null });

    await page.getByText('Sustainer').click();
    await expect.element(sustainer).toBeChecked();
    for (let drive of [petrol, electric, jet]) await expect.element(drive).not.toBeChecked();
    await expect.element(page.getByText('Select the drive to save the engine.')).toBeVisible();
    await expect.element(capacity).not.toBeInTheDocument();
    expect(onChange).not.toHaveBeenCalled();

    await page.getByText('Electric').click();
    expect(onChange.mock.calls).toEqual([
      [{ type: 'engine', engine: { type: 'sustainer', drive: 'electric' } }],
    ]);
  });

  it('keeps the old engine when the change fails', async () => {
    let onChange = await renderScreen();
    onChange.mockRejectedValue('failed');

    await page.getByText('None').click();
    await expect.element(page.getByRole('alert')).toBeVisible();
    await expect.element(selfLaunch).toBeChecked();
  });

  it('shows the fuel only for an engine that needs fuel', async () => {
    await renderScreen({ engine: { type: 'none' } });
    await expect.element(none).toBeChecked();
    await expect.element(capacity).not.toBeInTheDocument();
  });

  it('names the batteries of an electric engine', async () => {
    await renderScreen({ engine: { type: 'sustainer', drive: 'electric' } });
    await expect.element(page.getByText(/^An electric engine has no fuel/)).toBeVisible();
    await expect.element(capacity).not.toBeInTheDocument();
  });

  it('selects nothing when the engine is not known', async () => {
    await renderScreen({ engine: null, presetEngine: null, fuel: NO_FUEL, presetFuel: NO_FUEL });
    for (let option of page.getByRole('radio').all()) {
      await expect.element(option).not.toBeChecked();
    }
    await expect.element(page.getByText(/does not know the engine/)).toBeVisible();
    await expect.element(capacity).not.toBeInTheDocument();
  });

  it('saves each fuel value alone', async () => {
    let onChange = await renderScreen({ fuel: NO_FUEL, presetFuel: NO_FUEL });
    await expect.element(capacity).toHaveAttribute('placeholder', 'Not set');

    await capacity.fill('40,5');
    await userEvent.keyboard('{Enter}');
    await consumption.fill('24.5');
    await userEvent.keyboard('{Enter}');
    await arm.fill('-250');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([
      [{ type: 'fuelCapacity', capacityLiters: 40.5 }],
      [{ type: 'fuelConsumption', consumptionLitersPerHour: 24.5 }],
      [{ type: 'fuelArm', armMeters: -0.25 }],
    ]);
  });

  it('selects the old value, so that the pilot can type a new one', async () => {
    await renderScreen();

    for (let field of [capacity, consumption, arm]) {
      await field.click();
      await userEvent.keyboard('12');
      await expect.element(field).toHaveValue('12');
    }
  });

  it('restores a value of the preset', async () => {
    let onChange = await renderScreen({ fuel: { ...FUEL, capacityLiters: 30 } });

    await page.getByRole('button', { name: 'Use “22” from the preset' }).click();
    await arm.fill('');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([
      [{ type: 'fuelCapacity', capacityLiters: null }],
      [{ type: 'fuelArm', armMeters: null }],
    ]);
  });

  it('rejects a volume that is not above 0 and an arm that is not a number', async () => {
    let onChange = await renderScreen();

    await capacity.fill('0');
    await userEvent.keyboard('{Enter}');
    await expect.element(page.getByRole('alert')).toHaveTextContent('Enter a number above 0.');
    await capacity.fill('22');
    await arm.fill('abc');
    await userEvent.keyboard('{Enter}');
    await expect.element(page.getByRole('alert')).toHaveTextContent('Enter a number.');
    expect(onChange).not.toHaveBeenCalled();
  });

  it('saves the arm with the other sign', async () => {
    let onChange = await renderScreen();

    await sign.click();
    expect(onChange.mock.calls).toEqual([[{ type: 'fuelArm', armMeters: -0.335 }]]);
  });

  it('changes the sign while the pilot types', async () => {
    let onChange = await renderScreen();

    await arm.click();
    await userEvent.clear(arm);
    await sign.click();
    await expect.element(arm).toHaveFocus();
    await expect.element(arm).toHaveValue('-');
    await userEvent.type(arm, '250');
    expect(onChange).not.toHaveBeenCalled();
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([[{ type: 'fuelArm', armMeters: -0.25 }]]);
  });

  it('puts the minus sign into an empty field', async () => {
    let onChange = await renderScreen({ fuel: NO_FUEL, presetFuel: NO_FUEL });

    await sign.click();
    await expect.element(arm).toHaveFocus();
    await expect.element(arm).toHaveValue('-');
    expect(onChange).not.toHaveBeenCalled();
    await userEvent.keyboard('250{Enter}');
    expect(onChange.mock.calls).toEqual([[{ type: 'fuelArm', armMeters: -0.25 }]]);
  });

  it('uses the units', async () => {
    let units = { ...metricUnits, volume: 'US gal' as const, centerOfGravity: 'in' as const };
    let onChange = await renderScreen({}, units);

    await expect.element(capacity).toHaveValue('5.81');
    await expect.element(arm).toHaveValue('13.19');
    await expect.element(page.getByText('US gal/h')).toBeVisible();
    await capacity.fill('10');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls[0]![0].capacityLiters).toBeCloseTo(37.854, 3);
  });
});
