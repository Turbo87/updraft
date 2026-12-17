import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
import type { WaterTank } from '#lib/protocol/generated/WaterTank.js';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { fleetFixture } from '#lib/aircraft.fixture.js';
import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { metricUnits } from '#lib/settings.fixture.js';
import WaterBallastScreen from './WaterBallastScreen.svelte';

const preset = fleetFixture().aircraft[0]!.configurations[0]!;
const [wing, tail] = preset.waterTanks!;
const trim: WaterTank = { name: 'Trim', capacityLiters: 6.2, dump: null, armMeters: null };
const unknown = { ...preset, waterTanks: null, presetWaterTanks: null };

const button = (name: string | RegExp) => page.getByRole('button', { name });
const field = (name: string) => page.getByRole('textbox', { name });
const dumpTime = field('Time from full to empty');
const arm = field('Arm behind the datum');
const canDump = page.getByRole('switch', { name: 'Can dump in flight' });
const sheet = page.getByRole('dialog');

function renderScreen(configuration: PublishedAircraftConfiguration, units = metricUnits) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  render(WaterBallastScreen, {
    configuration,
    subtitle: 'D-0008, 15 m',
    units,
    backHref: '/aircraft',
    backLabel: 'Back to the configuration',
    onChange,
  });
  return onChange;
}

function changeTo(waterTanks: WaterTank[] | null) {
  return { type: 'waterTanks', configurationId: preset.id, waterTanks };
}

afterEach(() => applyLocaleSetting('en'));

describe('WaterBallastScreen.svelte', () => {
  it('lists the tanks of the preset without a button that restores them', async () => {
    let untimed = { ...tail!, dump: { timeSeconds: null } };
    let tanks = [wing!, untimed, trim];
    renderScreen({ ...preset, waterTanks: tanks, presetWaterTanks: tanks });

    await expect.element(page.getByText('3 tanks, 201.7 L')).toBeVisible();
    await expect.element(button('Wing Empty in 3:00 min 190 L')).toBeVisible();
    await expect.element(button('Tail Dump time unknown 5.5 L')).toBeVisible();
    await expect.element(button('Trim Cannot dump in flight 6.2 L')).toBeVisible();
    await expect.element(button(/from the preset/)).not.toBeInTheDocument();
  });

  it('uses the decimal comma in German', async () => {
    applyLocaleSetting('de');
    renderScreen(preset);

    await expect.element(page.getByText('2 Tanks, 195,5 L')).toBeVisible();
    await expect.element(button('Tail Leer in 3:00 min 5,5 L')).toBeVisible();
  });

  it('saves a changed tank as a part of the complete list', async () => {
    let onChange = renderScreen(preset);

    await button(/^Tail/).click();
    await field('Capacity').fill('7,5');
    await dumpTime.fill('90');
    expect(onChange).not.toHaveBeenCalled();
    await button('Save').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(
      changeTo([wing!, { ...tail!, capacityLiters: 7.5, dump: { timeSeconds: 90 } }]),
    );
    await expect.element(sheet).not.toBeInTheDocument();
  });

  it('saves the arm of a tank', async () => {
    let onChange = renderScreen(preset);

    await button(/^Tail/).click();
    await expect.element(arm).toHaveValue('4230');
    await arm.fill('4250');
    await button('Save').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith(
      changeTo([wing!, { ...tail!, armMeters: 4.25 }]),
    );
  });

  it('rejects an arm that is not a number', async () => {
    let onChange = renderScreen(preset);

    await button(/^Tail/).click();
    await arm.fill('-');
    await button('Save').click();
    await expect.element(arm).toHaveAttribute('aria-invalid', 'true');
    expect(onChange).not.toHaveBeenCalled();
  });

  it('keeps the exact capacity when only another value changes', async () => {
    let onChange = renderScreen(preset, { ...metricUnits, volume: 'US gal' });

    await button(/^Wing/).click();
    await expect.element(field('Capacity')).toHaveValue('50.19');
    await canDump.click();
    await button('Save').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo([{ ...wing!, dump: null }, tail!]));
  });

  it('keeps the exact capacity with a decimal comma in the field', async () => {
    applyLocaleSetting('de');
    let onChange = renderScreen(preset, { ...metricUnits, volume: 'US gal' });

    await button(/^Wing/).click();
    await expect.element(field('Fassungsvermögen')).toHaveValue('50,19');
    await page.getByRole('switch').click();
    await button('Speichern').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo([{ ...wing!, dump: null }, tail!]));
  });

  it('puts the colon into the dump time while the pilot types', async () => {
    let onChange = renderScreen(preset);
    await button(/^Wing/).click();
    await expect.element(dumpTime).toHaveValue('3:00');

    // The focus selects the stored time, so the first digit replaces it.
    await dumpTime.click();
    let steps = [
      ['0', ''],
      ['4', '0:04'],
      ['3', '0:43'],
      ['x', '0:43'],
      ['5', '4:35'],
      ['{Backspace}', '0:43'],
      ['0', '4:30'],
    ];
    for (let [key, text] of steps) {
      await userEvent.keyboard(key!);
      await expect.element(dumpTime).toHaveValue(text!);
    }
    await userEvent.keyboard('{Enter}');
    await expect.element(arm).toHaveFocus();
    await userEvent.keyboard('{Enter}');

    expect(onChange).toHaveBeenCalledExactlyOnceWith(
      changeTo([{ ...wing!, dump: { timeSeconds: 270 } }, tail!]),
    );
  });

  it('makes the dump time unknown when the field is empty', async () => {
    let onChange = renderScreen(preset);

    await button(/^Wing/).click();
    await dumpTime.fill('');
    await button('Save').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(
      changeTo([{ ...wing!, dump: { timeSeconds: null } }, tail!]),
    );
  });

  it('adds a tank with an unknown dump time', async () => {
    let onChange = renderScreen(unknown);
    await expect
      .element(page.getByText('Updraft does not know if this aircraft has water tanks.'))
      .toBeVisible();

    await button('Add tank').click();
    await expect.element(button('Remove tank')).not.toBeInTheDocument();
    await field('Name').fill(' Wing ');
    await userEvent.keyboard('{Enter}');
    await expect.element(field('Capacity')).toHaveFocus();
    await userEvent.keyboard('100');
    await button('Save').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(
      changeTo([
        { name: 'Wing', capacityLiters: 100, dump: { timeSeconds: null }, armMeters: null },
      ]),
    );
  });

  it('says why a tank cannot be saved', async () => {
    let onChange = renderScreen(preset);
    await button('Add tank').click();

    await button('Save').click();
    await expect.element(page.getByText('Enter a name.')).toBeVisible();
    await expect.element(page.getByText('Enter a number above 0.')).toBeVisible();

    await field('Name').fill('wing');
    await field('Capacity').fill('0');
    await button('Save').click();
    await expect.element(page.getByText('Another tank has this name.')).toBeVisible();
    await expect.element(page.getByText('Enter a number above 0.')).toBeVisible();
    expect(onChange).not.toHaveBeenCalled();
  });

  it('keeps the sheet open when a change fails', async () => {
    let onChange = renderScreen(preset);
    onChange.mockRejectedValue(new Error('driver stopped'));

    await button(/^Tail/).click();
    await field('Name').fill('Fin');
    await button('Save').click();

    await expect.element(page.getByRole('alert')).toHaveTextContent('Could not save the change.');
    await expect.element(field('Name')).toHaveValue('Fin');
  });

  it('removes a tank', async () => {
    let onChange = renderScreen(preset);

    await button(/^Wing/).click();
    await button('Remove tank').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo([tail!]));
    await expect.element(sheet).not.toBeInTheDocument();
  });

  it('restores all tanks from the preset', async () => {
    let onChange = renderScreen({ ...preset, waterTanks: [] });
    await expect.element(page.getByText('This aircraft has no water tanks.')).toBeVisible();

    await button('Use “2 tanks, 195.5 L” from the preset').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo(null));
  });
});
