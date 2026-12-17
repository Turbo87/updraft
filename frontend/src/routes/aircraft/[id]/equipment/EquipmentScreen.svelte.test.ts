import type { Equipment } from '#lib/protocol/generated/Equipment.js';
import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
import type { TrimBallast } from '#lib/protocol/generated/TrimBallast.js';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { fleetFixture } from '#lib/aircraft.fixture.js';
import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { metricUnits } from '#lib/settings.fixture.js';
import EquipmentScreen from './EquipmentScreen.svelte';

const ls8 = fleetFixture().aircraft[0]!;
const [front, fin] = ls8.presetEquipment;
const nose = ls8.presetTrimBallast[0]!;
const empty: PublishedAircraft = {
  ...ls8,
  equipment: [],
  presetEquipment: [],
  trimBallast: [],
  presetTrimBallast: [],
};

const button = (name: string | RegExp) => page.getByRole('button', { name });
const field = (name: string | RegExp) => page.getByRole('textbox', { name });
const arm = field(/^Arm/);
const sheet = page.getByRole('dialog');

function renderScreen(aircraft: PublishedAircraft = ls8, units = metricUnits) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  render(EquipmentScreen, {
    aircraft,
    units,
    backHref: '/aircraft',
    backLabel: 'Back to the aircraft',
    onChange,
  });
  return onChange;
}

function equipmentChange(equipment: Equipment[] | null) {
  return { type: 'equipment', equipment };
}

function ballastChange(trimBallast: TrimBallast[] | null) {
  return { type: 'trimBallast', trimBallast };
}

afterEach(() => applyLocaleSetting('en'));

describe('EquipmentScreen.svelte', () => {
  it('lists the values of the preset without a button that restores them', async () => {
    renderScreen();

    await expect.element(button('Front battery Arm -1060 mm 2.7 kg')).toBeVisible();
    await expect.element(button('Fin battery Arm 4430 mm 2.7 kg')).toBeVisible();
    await expect.element(button('Nose Arm -1660 mm 3 × 2.5 kg')).toBeVisible();
    await expect.element(button(/from the preset/)).not.toBeInTheDocument();
  });

  it('adds equipment without an arm', async () => {
    let onChange = renderScreen(empty);
    await expect.element(page.getByText('No removable equipment')).toBeVisible();
    await expect.element(page.getByText('No trim ballast')).toBeVisible();

    await button('Add equipment').click();
    await expect.element(button('Remove equipment')).not.toBeInTheDocument();
    await field('Name').fill(' Battery A ');
    await userEvent.keyboard('{Enter}');
    await expect.element(field('Mass')).toHaveFocus();
    await userEvent.keyboard('3,5');
    await button('Save').click();

    let battery = { name: 'Battery A', mass: 3.5, armMeters: null };
    expect(onChange).toHaveBeenCalledExactlyOnceWith(equipmentChange([battery]));
    await expect.element(sheet).not.toBeInTheDocument();
  });

  it('changes the sign of the arm with a button', async () => {
    let onChange = renderScreen();
    await button(/^Fin battery/).click();
    await expect.element(arm).toHaveValue('4430');

    await arm.fill('');
    await button('Change the sign of the arm').click();
    await expect.element(arm).toHaveValue('-');
    // The button keeps the focus in the field, so that the keyboard stays open.
    await expect.element(arm).toHaveFocus();
    await arm.fill('-900');
    await button('Change the sign of the arm').click();
    await expect.element(arm).toHaveValue('900');
    await button('Change the sign of the arm').click();
    await button('Save').click();

    let changed = { ...fin!, armMeters: -0.9 };
    expect(onChange).toHaveBeenCalledExactlyOnceWith(equipmentChange([front!, changed]));
  });

  it('keeps the exact values when only the name changes', async () => {
    let onChange = renderScreen(ls8, { ...metricUnits, mass: 'lb', centerOfGravity: 'in' });

    await button('Fin battery Arm 174.41 in 6 lb').click();
    await field('Name').fill('Tail battery');
    await button('Save').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(
      equipmentChange([front!, { ...fin!, name: 'Tail battery' }]),
    );
  });

  it('adds trim ballast with pieces of 1 kg', async () => {
    let onChange = renderScreen();

    await button('Add trim ballast').click();
    await expect.element(field('Mass of one piece')).toHaveValue('1');
    await field('Name').fill('Fin');
    await field('Maximum mass').fill('12');
    await button('Save').click();

    let added = { name: 'Fin', maxMass: 12, pieceMass: 1, armMeters: null };
    expect(onChange).toHaveBeenCalledExactlyOnceWith(ballastChange([nose, added]));
  });

  it('says why an item cannot be saved', async () => {
    let onChange = renderScreen();

    await button('Add equipment').click();
    await arm.fill('-');
    await button('Save').click();
    await expect.element(page.getByText('Enter a name.')).toBeVisible();
    await expect.element(page.getByText('Enter a number above 0.')).toBeVisible();
    await expect.element(page.getByText('Enter a number.', { exact: true })).toBeVisible();
    await field('Name').fill('fin battery');
    await button('Save').click();
    await expect.element(page.getByText('Another item has this name.')).toBeVisible();
    await userEvent.keyboard('{Escape}');

    await button(/^Nose/).click();
    await field('Mass of one piece').fill('8');
    await button('Save').click();
    await expect
      .element(page.getByText('One piece is heavier than the maximum mass.'))
      .toBeVisible();
    expect(onChange).not.toHaveBeenCalled();
  });

  it('keeps the sheet open when a change fails', async () => {
    let onChange = renderScreen();
    onChange.mockRejectedValue(new Error('driver stopped'));

    await button(/^Nose/).click();
    await field('Name').fill('Cockpit');
    await button('Save').click();

    await expect.element(page.getByRole('alert')).toHaveTextContent('Could not save the change.');
    await expect.element(field('Name')).toHaveValue('Cockpit');
  });

  it('removes an item', async () => {
    let onChange = renderScreen();

    await button(/^Front battery/).click();
    await button('Remove equipment').click();
    await expect.element(sheet).not.toBeInTheDocument();
    await button(/^Nose/).click();
    await button('Remove trim ballast').click();

    expect(onChange.mock.calls).toEqual([[equipmentChange([fin!])], [ballastChange([])]]);
  });

  it('restores the equipment and the trim ballast separately', async () => {
    let heavy = { ...nose, pieceMass: 3.7 };
    let onChange = renderScreen({
      ...ls8,
      equipment: [],
      trimBallast: [{ ballast: heavy, pieces: 0, maxPieces: 2 }],
    });

    await button('Use “Front battery, Fin battery” from the preset').click();
    await button('Use “Nose” from the preset').click();

    expect(onChange.mock.calls).toEqual([[equipmentChange(null)], [ballastChange(null)]]);
  });

  it('uses the decimal comma in German', async () => {
    applyLocaleSetting('de');
    renderScreen();

    await expect.element(button('Nose Hebelarm -1660 mm 3 × 2,5 kg')).toBeVisible();
  });
});
