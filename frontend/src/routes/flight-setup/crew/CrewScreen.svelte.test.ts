import type { ComponentProps } from 'svelte';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../../app.css';
import 'virtual:uno.css';

import { loadFixture } from '#lib/load.fixture.js';
import { pilotsFixture } from '#lib/pilots.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import CrewScreen from './CrewScreen.svelte';

const seat = page.getByRole('group', { name: 'Where do you sit?' });
const onBoard = page.getByRole('switch', { name: 'Second person on board' });
const ownMass = page.getByRole('textbox', { name: 'Your mass' });
const secondPerson = page.getByRole('textbox', { name: 'Second person' });
const baggage = page.getByRole('textbox', { name: 'Baggage' });

const SECOND_PERSON = { mass: 70, inFront: false };

async function renderScreen(values: Partial<ComponentProps<typeof CrewScreen>> = {}) {
  let onChangeLoad = vi.fn().mockResolvedValue(undefined);
  let onChangePilot = vi.fn().mockResolvedValue(undefined);
  await render(CrewScreen, {
    seats: 'tandem',
    pilot: pilotsFixture().pilots[0]!,
    load: loadFixture(),
    wingLoading: 33,
    units: metricUnits,
    onChangeLoad,
    onChangePilot,
    onEnterEmptyMass: () => {},
    ...values,
  });
  return { onChangeLoad, onChangePilot };
}

describe('CrewScreen.svelte', () => {
  it.each(['one', null] as const)(
    'shows only the pilot and the baggage with seats "%s"',
    async (seats) => {
      await renderScreen({ seats });

      await expect.element(ownMass).toHaveValue('85');
      await expect.element(baggage).toHaveValue('0');
      for (let part of [seat, onBoard, secondPerson]) {
        await expect.element(part).not.toBeInTheDocument();
      }
    },
  );

  it('does not ask for the seat with seats side by side', async () => {
    let { onChangeLoad } = await renderScreen({ seats: 'sideBySide' });

    await expect.element(seat).not.toBeInTheDocument();
    await onBoard.click();
    expect(onChangeLoad.mock.calls).toEqual([[{ type: 'secondPersonOnBoard', onBoard: true }]]);
  });

  it('does not ask for a second person when the pilot has the rear seat', async () => {
    let load = loadFixture({ secondPerson: { mass: 70, inFront: true } });
    let { onChangeLoad } = await renderScreen({ load });

    await expect.element(seat.getByRole('radio', { name: 'Rear' })).toBeChecked();
    await expect.element(onBoard).not.toBeInTheDocument();
    await expect.element(secondPerson).toHaveValue('70');

    await seat.getByText('Front').click();
    expect(onChangeLoad.mock.calls).toEqual([[{ type: 'pilotSeat', rear: false }]]);
  });

  it('selects the seat first in a tandem aircraft', async () => {
    let { onChangeLoad } = await renderScreen();

    await expect.element(seat.getByRole('radio', { name: 'Front' })).toBeChecked();
    await expect.element(onBoard).not.toBeChecked();
    await expect.element(secondPerson).not.toBeInTheDocument();
    await seat.getByText('Rear').click();
    expect(onChangeLoad.mock.calls).toEqual([[{ type: 'pilotSeat', rear: true }]]);
  });

  it('changes the masses with the buttons and the fields', async () => {
    let load = loadFixture({ secondPerson: SECOND_PERSON, baggage: 2 });
    let { onChangeLoad, onChangePilot } = await renderScreen({ load });

    await page.getByRole('button', { name: 'Increase Your mass by 1 kg' }).click();
    expect(onChangePilot.mock.calls).toEqual([[{ type: 'mass', mass: 86 }]]);

    await secondPerson.fill('65,5');
    await userEvent.keyboard('{Enter}');
    await page.getByRole('button', { name: 'Decrease Baggage by 1 kg' }).click();
    expect(onChangeLoad.mock.calls).toEqual([
      [{ type: 'secondPersonMass', mass: 65.5 }],
      [{ type: 'baggage', baggage: 1 }],
    ]);
  });

  it('accepts no baggage, but not a person without a mass', async () => {
    let { onChangeLoad, onChangePilot } = await renderScreen({ load: loadFixture({ baggage: 2 }) });

    await baggage.fill('');
    await userEvent.keyboard('{Enter}');
    expect(onChangeLoad.mock.calls).toEqual([[{ type: 'baggage', baggage: 0 }]]);

    await ownMass.fill('0');
    await userEvent.keyboard('{Enter}');
    await expect.element(page.getByRole('alert')).toHaveTextContent('More than 0');
    expect(onChangePilot).not.toHaveBeenCalled();
  });

  it('counts the steps from the displayed number', async () => {
    let { onChangePilot } = await renderScreen({ units: { ...metricUnits, mass: 'lb' } });

    await expect.element(ownMass).toHaveValue('187.4');
    await page.getByRole('button', { name: 'Increase Your mass by 2 lb' }).click();
    expect(onChangePilot.mock.calls[0]![0].mass).toBeCloseTo(189.4 * 0.45359237, 6);
  });

  it('reports a failed change', async () => {
    let { onChangeLoad } = await renderScreen();
    onChangeLoad.mockRejectedValue('failed');

    await onBoard.click();
    await expect.element(page.getByRole('alert')).toHaveTextContent('Could not save the change.');
    await expect.element(onBoard).not.toBeChecked();
  });
});
