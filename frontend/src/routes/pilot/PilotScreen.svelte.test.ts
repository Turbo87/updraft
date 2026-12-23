import type { Pilot } from '#lib/protocol/generated/Pilot.js';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { pilotsFixture } from '#lib/pilots.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import PilotScreen from './PilotScreen.svelte';

const name = page.getByRole('textbox', { name: 'Name' });
const mass = page.getByRole('textbox', { name: 'Your mass, with parachute' });
const secondPersonMass = page.getByRole('textbox', { name: 'Usual mass of the second person' });

async function renderScreen(values: Partial<Pilot> = {}, units = metricUnits) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  await render(PilotScreen, { pilot: pilotsFixture(values).pilots[0]!, units, onChange });
  return onChange;
}

describe('PilotScreen.svelte', () => {
  it('shows the values of a new installation', async () => {
    await renderScreen();

    await expect.element(name).toHaveValue('');
    await expect.element(mass).toHaveValue('85');
    await expect.element(secondPersonMass).toHaveValue('85');
  });

  it('saves each value alone', async () => {
    let onChange = await renderScreen();

    await name.fill(' Otto ');
    await userEvent.keyboard('{Enter}');
    await mass.fill('92,5');
    await userEvent.keyboard('{Enter}');
    await secondPersonMass.fill('70');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([
      [{ type: 'name', name: 'Otto' }],
      [{ type: 'mass', mass: 92.5 }],
      [{ type: 'secondPersonMass', secondPersonMass: 70 }],
    ]);
  });

  it('removes the name', async () => {
    let onChange = await renderScreen({ name: 'Otto' });

    await name.fill('');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls).toEqual([[{ type: 'name', name: null }]]);
  });

  it('limits the name to 100 characters', async () => {
    await renderScreen();

    await userEvent.type(name, 'a'.repeat(101));
    await expect.element(name).toHaveValue('a'.repeat(100));
  });

  it('uses the mass unit', async () => {
    let onChange = await renderScreen({}, { ...metricUnits, mass: 'lb' });

    await expect.element(mass).toHaveValue('187.4');
    await mass.fill('200');
    await userEvent.keyboard('{Enter}');
    expect(onChange.mock.calls[0]![0].mass).toBeCloseTo(90.718, 3);
  });

  it('rejects an empty mass and a mass that is not above 0', async () => {
    let onChange = await renderScreen();

    for (let text of ['', '0', 'abc']) {
      await mass.fill(text);
      await userEvent.keyboard('{Enter}');
      await expect.element(page.getByRole('alert')).toHaveTextContent('Enter a number above 0.');
    }
    expect(onChange).not.toHaveBeenCalled();
  });
});
