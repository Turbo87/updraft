import type { Flaps } from '#lib/protocol/generated/Flaps.js';
import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { fleetFixture, JS3_FLAPS, NO_FLAPS } from '#lib/aircraft.fixture.js';
import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { metricUnits } from '#lib/settings.fixture.js';
import FlapsScreen from './FlapsScreen.svelte';

const base = fleetFixture().aircraft[0]!.configurations[0]!;
const preset = { ...base, flaps: JS3_FLAPS, presetFlaps: JS3_FLAPS };
const unknown = { ...base, flaps: null, presetFlaps: null };
const [one, two, three, four, five, landing] = JS3_FLAPS.settings;

const button = (name: string | RegExp) => page.getByRole('button', { name });
const field = (name: string) => page.getByRole('textbox', { name });
const bestFrom = field('Best from');
const maxSpeed = field('Maximum speed');
const sheet = page.getByRole('dialog');

function renderScreen(configuration: PublishedAircraftConfiguration, units = metricUnits) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  render(FlapsScreen, {
    configuration,
    subtitle: 'D-0008, 15 m',
    units,
    backHref: '/aircraft',
    backLabel: 'Back to the configuration',
    onChange,
  });
  return onChange;
}

function changeTo(flaps: Flaps | null) {
  return { type: 'flaps', configurationId: preset.id, flaps };
}

afterEach(() => applyLocaleSetting('en'));

describe('FlapsScreen.svelte', () => {
  it('lists the settings of the preset with their best and maximum speeds', async () => {
    renderScreen(preset);

    await expect.element(page.getByText('6 settings')).toBeVisible();
    await expect.element(button('1 Best from 180 max. 280 km/h')).toBeVisible();
    await expect.element(button('3 Best 110–120 max. 230 km/h')).toBeVisible();
    await expect.element(button(/^L max. 160 km\/h$/)).toBeVisible();
    await expect.element(button('Reference mass For the best speeds 448 kg')).toBeVisible();
    await expect.element(button(/from the preset/)).not.toBeInTheDocument();
  });

  it('uses the selected units', async () => {
    renderScreen(preset, { ...metricUnits, speed: 'kt', mass: 'lb' });

    await expect.element(button('2 Best 64.8–97.2 max. 151.2 kt')).toBeVisible();
    await expect.element(button(/^Reference mass .* 987.7 lb$/)).toBeVisible();
  });

  it('warns about a speed above VNE', async () => {
    let settings = [one!, { ...two!, maxMetersPerSecond: 290 / 3.6 }];
    renderScreen({ ...preset, flaps: { ...JS3_FLAPS, settings } });

    await expect.element(button(/^2 .* Higher than VNE$/)).toBeVisible();
    await expect.element(button(/^1 .*max. 280 km\/h$/)).toBeVisible();
  });

  it('shows two settings with the same name', async () => {
    let settings = [four!, { ...five!, name: '4' }];
    renderScreen({ ...preset, flaps: { ...JS3_FLAPS, settings } });

    let rows = button(/^4 .* Another flap setting has this name$/);
    await expect.element(rows.nth(1)).toBeVisible();
    expect(rows.elements()).toHaveLength(2);
  });

  it('saves a changed setting as a part of the complete list', async () => {
    let onChange = renderScreen(preset);

    await button(/^3/).click();
    await expect
      .element(bestFrom)
      .toHaveAccessibleDescription('At the reference mass of 448\u00a0kg');
    await bestFrom.fill('105');
    await userEvent.keyboard('{Enter}');
    await expect.element(maxSpeed).toHaveFocus();
    await userEvent.keyboard('{Enter}');

    let changed = { ...three!, bestFromMetersPerSecond: 105 / 3.6 };
    let settings = [one!, two!, changed, four!, five!, landing!];
    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo({ ...JS3_FLAPS, settings }));
    await expect.element(sheet).not.toBeInTheDocument();
  });

  it('accepts the name of another setting and keeps the place', async () => {
    let onChange = renderScreen(preset);

    await button(/^L/).click();
    await field('Name').fill('5');
    await button('Save').click();

    let settings = [one!, two!, three!, four!, five!, { ...landing!, name: '5' }];
    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo({ ...JS3_FLAPS, settings }));
  });

  it('adds a setting at the end of the list', async () => {
    let onChange = renderScreen({
      ...preset,
      flaps: { ...JS3_FLAPS, settings: [one!, three!, landing!] },
    });

    await button('Add flap setting').click();
    await expect.element(button('Remove setting')).not.toBeInTheDocument();
    await field('Name').fill(' 2 ');
    await button('Save').click();

    let added = { name: '2', bestFromMetersPerSecond: null, maxMetersPerSecond: null };
    let settings = [one!, three!, landing!, added];
    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo({ ...JS3_FLAPS, settings }));
  });

  it('adds the first setting when the flaps are not known', async () => {
    let onChange = renderScreen(unknown);
    await expect
      .element(page.getByText('Updraft does not know if this aircraft has flaps.'))
      .toBeVisible();
    await expect.element(button(/^Reference mass/)).not.toBeInTheDocument();

    await button('Add flap setting').click();
    await field('Name').fill('0');
    await maxSpeed.fill('200');
    await button('Save').click();

    let added = { name: '0', bestFromMetersPerSecond: null, maxMetersPerSecond: 200 / 3.6 };
    expect(onChange).toHaveBeenCalledExactlyOnceWith(
      changeTo({ referenceMassKilograms: null, settings: [added] }),
    );
  });

  it('says why a setting cannot be saved', async () => {
    let onChange = renderScreen(preset);
    await button('Add flap setting').click();

    await bestFrom.fill('0');
    await maxSpeed.fill('x');
    await button('Save').click();
    await expect.element(page.getByText('Enter a name.')).toBeVisible();
    expect(page.getByText('Enter a number above 0.').elements()).toHaveLength(2);

    await field('Name').fill('6');
    await bestFrom.fill('100');
    await maxSpeed.fill('100');
    await button('Save').click();
    await expect.element(page.getByText('Enter more than 100 km/h.')).toBeVisible();
    expect(onChange).not.toHaveBeenCalled();
  });

  it('keeps the sheet open when a change fails', async () => {
    let onChange = renderScreen(preset);
    onChange.mockRejectedValue(new Error('driver stopped'));

    await button(/^5/).click();
    await maxSpeed.fill('170');
    await button('Save').click();

    await expect.element(page.getByRole('alert')).toHaveTextContent('Could not save the change.');
    await expect.element(maxSpeed).toHaveValue('170');
  });

  it('removes a setting', async () => {
    let onChange = renderScreen(preset);

    await button(/^1/).click();
    await button('Remove setting').click();

    let settings = [two!, three!, four!, five!, landing!];
    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo({ ...JS3_FLAPS, settings }));
  });

  it('removes the mass together with the last setting', async () => {
    let onChange = renderScreen({ ...preset, flaps: { ...JS3_FLAPS, settings: [one!] } });

    await button(/^1/).click();
    await button('Remove setting').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo(NO_FLAPS));
  });

  it('changes the reference mass', async () => {
    let onChange = renderScreen(preset);

    await button(/^Reference mass/).click();
    let mass = sheet.getByRole('textbox', { name: 'Reference mass' });
    await mass.fill('0');
    await button('Save').click();
    await expect.element(page.getByText('Enter a number above 0.')).toBeVisible();
    await mass.fill('');
    await button('Save').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(
      changeTo({ ...JS3_FLAPS, referenceMassKilograms: null }),
    );
  });

  it('restores all settings from the preset', async () => {
    let onChange = renderScreen({ ...preset, flaps: NO_FLAPS });
    await expect.element(page.getByText('This aircraft has no flaps.')).toBeVisible();

    await button('Use “6 settings” from the preset').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(changeTo(null));
  });
});
