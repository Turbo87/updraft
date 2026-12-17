import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { fleetFixture, NO_FUEL } from '#lib/aircraft.fixture.js';
import { loadFixture } from '#lib/load.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import FuelScreen from './FuelScreen.svelte';

const [ls8] = fleetFixture().aircraft;
const fuel = { capacityLiters: 22, consumptionLitersPerHour: 20, armMeters: 0.335 };

const bar = page.getByRole('slider', { name: 'Fuel' });
const enterCapacity = page.getByRole('button', { name: 'Enter fuel capacity' });

async function renderScreen(values: Partial<PublishedAircraft> = {}) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  let onEnterCapacity = vi.fn();
  await render(FuelScreen, {
    aircraft: {
      ...ls8!,
      engine: { type: 'selfLaunch', drive: 'petrol' },
      fuel,
      fuelOnBoardLiters: 10,
      ...values,
    },
    load: loadFixture(),
    wingLoading: null,
    units: metricUnits,
    onChange,
    onEnterCapacity,
    onEnterValue: () => {},
  });
  return { onChange, onEnterCapacity };
}

describe('FuelScreen.svelte', () => {
  it('changes the fuel up to the capacity', async () => {
    let { onChange } = await renderScreen();
    await expect.element(bar).toHaveAttribute('aria-valuetext', '10 / 22 L');
    await expect.element(enterCapacity).not.toBeInTheDocument();

    await page.getByRole('button', { name: 'Increase Fuel by 1 L' }).click();
    (bar.element() as HTMLElement).focus();
    await userEvent.keyboard('{End}');
    expect(onChange.mock.calls).toEqual([
      [{ type: 'fuelOnBoard', liters: 11 }],
      [{ type: 'fuelOnBoard', liters: 22 }],
    ]);
  });

  it('shows an error when the change fails', async () => {
    let { onChange } = await renderScreen();
    onChange.mockRejectedValue('failed');

    await page.getByRole('button', { name: 'Increase Fuel by 1 L' }).click();
    await expect.element(page.getByRole('alert')).toHaveTextContent('Could not change the fuel.');
  });

  it('asks for the capacity when it is not known', async () => {
    let { onEnterCapacity } = await renderScreen({ fuel: NO_FUEL });
    await expect.element(bar).not.toBeInTheDocument();

    await enterCapacity.click();
    expect(onEnterCapacity).toHaveBeenCalledOnce();
  });

  it('says that the aircraft needs no fuel', async () => {
    await renderScreen({ engine: { type: 'none' } });
    await expect.element(page.getByText('This aircraft needs no fuel.')).toBeVisible();
    await expect.element(bar).not.toBeInTheDocument();
    await expect.element(enterCapacity).not.toBeInTheDocument();
  });
});
