import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { fleetFixture } from '#lib/aircraft.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import SeatsScreen from './SeatsScreen.svelte';

const [ls8, ask21] = fleetFixture().aircraft;

const one = page.getByRole('radio', { name: 'One seat' });
const tandem = page.getByRole('radio', { name: 'Two seats, one behind the other' });
const sideBySide = page.getByRole('radio', { name: 'Two seats side by side' });
const unknownHint = page.getByText(/does not know the seats/);
const arm = (name: string | RegExp) => page.getByRole('textbox', { name });

async function renderScreen(values: Partial<PublishedAircraft> = {}) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  await render(SeatsScreen, {
    aircraft: { ...ls8!, ...values },
    units: metricUnits,
    backHref: '/aircraft',
    backLabel: 'Back to the aircraft',
    onChange,
  });
  return onChange;
}

describe('SeatsScreen.svelte', () => {
  it('selects the seats and names the seats of the preset', async () => {
    let onChange = await renderScreen({ seats: 'sideBySide', presetSeats: 'tandem' });

    await expect.element(sideBySide).toBeChecked();
    await expect.element(tandem).toHaveAccessibleName(/From the preset$/);
    await expect.element(unknownHint).not.toBeInTheDocument();

    await tandem.click();
    expect(onChange.mock.calls).toEqual([[{ type: 'seats', seats: 'tandem' }]]);
  });

  it('selects nothing when the seats are not known', async () => {
    let onChange = await renderScreen({ seats: null, presetSeats: null });

    for (let option of [one, tandem, sideBySide]) {
      await expect.element(option).not.toBeChecked();
    }
    await expect.element(unknownHint).toBeVisible();

    await one.click();
    expect(onChange.mock.calls).toEqual([[{ type: 'seats', seats: 'one' }]]);
  });

  it('has an arm for each seat and for the baggage', async () => {
    let onChange = await renderScreen(ask21);

    await expect.element(arm('Arm of the front seat')).toHaveValue('-1185');
    await expect.element(arm('Arm of the rear seat')).toHaveValue('-80');
    await expect.element(arm('Arm of the baggage')).toHaveValue('250');

    await arm('Arm of the rear seat').fill('-75,5');
    await userEvent.keyboard('{Enter}');
    await arm('Arm of the baggage').fill('300');
    await userEvent.keyboard('{Enter}');
    await arm('Arm of the front seat').fill('');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([
      [{ type: 'seatArm', seat: 'rear', armMeters: -0.0755 }],
      [{ type: 'baggageArm', armMeters: 0.3 }],
      [{ type: 'seatArm', seat: 'front', armMeters: null }],
    ]);
  });

  it('has one arm for a single seat', async () => {
    await renderScreen();
    await expect.element(arm('Arm of the seat')).toHaveValue('-537.5');
    await expect.element(arm(/(front|rear) seat/)).not.toBeInTheDocument();
  });

  it('has one arm for both seats side by side', async () => {
    await renderScreen({ seats: 'sideBySide' });
    await expect.element(arm('Arm of both seats')).toBeVisible();
    await expect.element(arm(/(front|rear) seat/)).not.toBeInTheDocument();
  });

  it('keeps the old seats when the change fails', async () => {
    let onChange = await renderScreen();
    onChange.mockRejectedValue('failed');

    await tandem.click();
    await expect.element(page.getByRole('alert')).toBeVisible();
    await expect.element(one).toBeChecked();
  });
});
