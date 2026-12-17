import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { fleetFixture } from '#lib/aircraft.fixture.js';
import SeatsScreen from './SeatsScreen.svelte';

const [ls8] = fleetFixture().aircraft;

const one = page.getByRole('radio', { name: 'One seat' });
const tandem = page.getByRole('radio', { name: 'Two seats, one behind the other' });
const sideBySide = page.getByRole('radio', { name: 'Two seats side by side' });
const unknownHint = page.getByText(/does not know the seats/);

async function renderScreen(values: Partial<PublishedAircraft> = {}) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  await render(SeatsScreen, { aircraft: { ...ls8!, ...values }, onChange });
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

  it('keeps the old seats when the change fails', async () => {
    let onChange = await renderScreen();
    onChange.mockRejectedValue('failed');

    await tandem.click();
    await expect.element(page.getByRole('alert')).toBeVisible();
    await expect.element(one).toBeChecked();
  });
});
