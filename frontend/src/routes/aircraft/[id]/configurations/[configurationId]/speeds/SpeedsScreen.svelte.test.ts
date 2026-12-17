import type { AircraftSpeeds } from '#lib/protocol/generated/AircraftSpeeds.js';
import type { Vne } from '#lib/protocol/generated/Vne.js';

import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { fleetFixture, LS8_SPEEDS, NO_SPEEDS } from '#lib/aircraft.fixture.js';
import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { metricUnits } from '#lib/settings.fixture.js';
import { calculateVneTableFixture } from '#lib/vne.fixture.js';
import SpeedsScreen from './SpeedsScreen.svelte';

const configuration = fleetFixture().aircraft[0]!.configurations[0]!;
const kmh = (speed: number) => expect.closeTo(speed / 3.6, 9);
const ownTable: Vne = {
  speedMetersPerSecond: 250 / 3.6,
  constantUpToMeters: 4000,
  table: [
    { altitudeMeters: 6000, speedMetersPerSecond: 230 / 3.6 },
    { altitudeMeters: 9000, speedMetersPerSecond: 190 / 3.6 },
  ],
};

const button = (name: string | RegExp) => page.getByRole('button', { name });
// The name of a field contains its unit and its error.
const field = (name: string) => {
  let label = name.replace(/[()]/g, '\\$&');
  return page.getByRole('textbox', { name: new RegExp(`^${label} (km/h|m|kg)( |$)`) });
};
const sheet = page.getByRole('dialog');

function renderScreen(
  speeds: AircraftSpeeds,
  presetSpeeds: AircraftSpeeds = speeds,
  units = metricUnits,
) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  render(SpeedsScreen, {
    configuration: { ...configuration, speeds, presetSpeeds },
    subtitle: 'D-0008, 15 m',
    units,
    backHref: '/aircraft',
    backLabel: 'Back to the configuration',
    calculateVneTable: async (vne, altitudes) => calculateVneTableFixture(vne, altitudes),
    onChange,
  });
  return onChange;
}

function speedChange(kind: string, speed: unknown) {
  return { type: 'speed', configurationId: configuration.id, kind, speed };
}

function vneChange(vne: unknown) {
  return { type: 'vne', configurationId: configuration.id, vne };
}

afterEach(() => applyLocaleSetting('en'));

describe('SpeedsScreen.svelte', () => {
  it('shows the speeds of the preset as values that the pilot did not enter', async () => {
    renderScreen(LS8_SPEEDS);

    for (let name of [
      'Stall speed at 384 kg 69 km/h',
      'Approach speed 90 km/h',
      'Rough air 190 km/h',
      'Maneuvering 190 km/h',
      'VNE Up to 2000 m 280 km/h',
      'Winch launch 140 km/h',
      'Aerotow 190 km/h',
      'Landing gear 280 km/h',
      'Airbrakes 280 km/h',
    ]) {
      await expect.element(button(name)).toBeVisible();
    }
    await expect
      .element(page.getByRole('img', { name: 'Markings of the airspeed indicator' }))
      .toBeVisible();
    await expect.element(button(/Own value/)).not.toBeInTheDocument();
  });

  it('uses the decimal comma in German', async () => {
    applyLocaleSetting('de');
    let stallSpeed = { speedMetersPerSecond: 68.5 / 3.6, massKilograms: 346.5 };
    let table = [{ altitudeMeters: 6000, speedMetersPerSecond: 230.5 / 3.6 }];
    renderScreen({ ...LS8_SPEEDS, stallSpeed, vne: { ...ownTable, table } });

    await expect.element(button('Überziehen bei 346,5 kg 68,5 km/h')).toBeVisible();
    await expect.element(page.getByRole('definition')).toHaveTextContent('230,5 km/h');
  });

  it('uses the decimal comma for the placeholders in German', async () => {
    applyLocaleSetting('de');
    let vne = { ...LS8_SPEEDS.vne!, speedMetersPerSecond: 280.5 / 3.6 };
    renderScreen(NO_SPEEDS, { ...LS8_SPEEDS, vra: 190.5 / 3.6, vne });

    await button(/^Starke Turbulenz/).click();
    await expect.element(sheet.getByRole('textbox')).toHaveAttribute('placeholder', '190,5');
    await button('Schließen').click();
    await expect.element(sheet).not.toBeInTheDocument();

    await button(/^VNE/).click();
    await expect.element(sheet.getByRole('textbox').last()).toHaveAttribute('placeholder', '280,5');
  });

  it('shows missing speeds and uses VRA for VA', async () => {
    renderScreen({ ...NO_SPEEDS, vra: 50 });

    await expect.element(button('Stall speed Not set')).toBeVisible();
    await expect.element(button('Maneuvering Same as rough air 180 km/h')).toBeVisible();
    await expect.element(button('VNE Not set')).toBeVisible();
    await expect.element(page.getByRole('img')).not.toBeInTheDocument();
    await expect.element(page.getByRole('definition')).not.toBeInTheDocument();
  });

  it('saves a speed', async () => {
    let onChange = renderScreen(LS8_SPEEDS);

    await button(/^Maneuvering/).click();
    await expect.element(field('Maneuvering')).toHaveValue('190');
    await field('Maneuvering').fill('185,5');
    expect(onChange).not.toHaveBeenCalled();
    await userEvent.keyboard('{Enter}');

    expect(onChange).toHaveBeenCalledExactlyOnceWith(speedChange('va', kmh(185.5)));
    await expect.element(sheet).not.toBeInTheDocument();
  });

  it('uses the value of the preset for an empty field', async () => {
    let onChange = renderScreen({ ...LS8_SPEEDS, vra: 50 }, LS8_SPEEDS);

    await button(/^Rough air/).click();
    await field('Rough air').fill('');
    await expect.element(field('Rough air')).toHaveAttribute('placeholder', '190');
    await button('Save').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(speedChange('vra', null));
  });

  it('saves the stall speed with its mass', async () => {
    let onChange = renderScreen(LS8_SPEEDS);

    await button(/^Stall speed/).click();
    await field('At a mass of (optional)').fill('0');
    await button('Save').click();
    await expect.element(page.getByText('Enter a number above 0.')).toBeVisible();
    expect(onChange).not.toHaveBeenCalled();

    await field('At a mass of (optional)').fill('');
    await button('Save').click();
    expect(onChange).toHaveBeenCalledExactlyOnceWith({
      type: 'stallSpeed',
      configurationId: configuration.id,
      stallSpeed: { ...LS8_SPEEDS.stallSpeed, massKilograms: null },
    });
  });

  it('asks for the stall speed of a new mass', async () => {
    let onChange = renderScreen(NO_SPEEDS);

    await button(/^Stall speed/).click();
    await field('At a mass of (optional)').fill('350');
    await button('Save').click();

    await expect.element(field('Speed')).toHaveAccessibleName(/Enter a number above 0/);
    expect(onChange).not.toHaveBeenCalled();
  });

  it('restores the stall speed of the preset with an empty speed beside the old mass', async () => {
    let stallSpeed = { speedMetersPerSecond: 20, massKilograms: 350 };
    let onChange = renderScreen({ ...LS8_SPEEDS, stallSpeed }, LS8_SPEEDS);

    await button(/^Stall speed/).click();
    await field('Speed').fill('');
    await button('Save').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith({
      type: 'stallSpeed',
      configurationId: configuration.id,
      stallSpeed: null,
    });
  });

  it.each(['3000', 'abc'])('asks for the VNE of the new altitude "%s"', async (altitude) => {
    let onChange = renderScreen(NO_SPEEDS);

    await button('VNE Not set').click();
    await field('Up to').fill(altitude);
    await button('Save').click();

    await expect.element(field('Speed')).toHaveAccessibleName(/Enter a number above 0/);
    expect(onChange).not.toHaveBeenCalled();
  });

  it('restores the VNE of the preset with an empty speed beside the old altitude', async () => {
    let vne = { ...ownTable, table: [] };
    let onChange = renderScreen({ ...LS8_SPEEDS, vne }, LS8_SPEEDS);

    await button(/^VNE/).click();
    await field('Speed').fill('');
    await button('Save').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(vneChange(null));
  });

  it('keeps the sheet open when a change fails', async () => {
    let onChange = renderScreen(LS8_SPEEDS);
    onChange.mockRejectedValue(new Error('driver stopped'));

    await button(/^Aerotow/).click();
    await field('Aerotow').fill('180');
    await button('Save').click();

    await expect.element(page.getByRole('alert')).toHaveTextContent('Could not save the change.');
    await expect.element(field('Aerotow')).toHaveValue('180');
  });

  it('fills in the values of the preset', async () => {
    let stallSpeed = { speedMetersPerSecond: 20, massKilograms: 350 };
    let onChange = renderScreen({ ...LS8_SPEEDS, stallSpeed, vne: ownTable }, LS8_SPEEDS);

    await button('Rough air 190 km/h').click();
    await expect.element(button('Use preset')).not.toBeInTheDocument();
    await button('Close').click();

    await button('Stall speed at 350 kg Own value 72 km/h').click();
    await button('Use preset').click();
    await expect.element(field('Speed')).toHaveValue('69');
    await expect.element(field('At a mass of (optional)')).toHaveValue('384');
    expect(onChange).not.toHaveBeenCalled();
    await button('Save').click();
    await expect.element(sheet).not.toBeInTheDocument();

    await button('VNE Up to 4000 m Own value 250 km/h').click();
    await button('Use preset').click();
    await expect.element(field('Up to')).toHaveValue('2000');
    await expect.element(page.getByRole('radio', { name: 'Calculated' })).toBeChecked();
    await button('Save').click();

    expect(onChange.mock.calls).toEqual([
      [{ type: 'stallSpeed', configurationId: configuration.id, stallSpeed: null }],
      [vneChange(null)],
    ]);
  });

  it('warns about speeds that do not fit', async () => {
    renderScreen({ ...LS8_SPEEDS, maxAerotow: 90 });
    await expect.element(button('Aerotow Higher than VNE 324 km/h')).toBeVisible();
  });

  it('calculates VNE at higher altitudes', async () => {
    renderScreen({ ...LS8_SPEEDS, vne: { ...LS8_SPEEDS.vne!, constantUpToMeters: null } });

    await expect.element(button('VNE Up to 2000 m 280 km/h')).toBeVisible();
    let terms = page.getByRole('term');
    await expect.element(terms.first()).toHaveTextContent('3000 m');
    await expect.element(terms.last()).toHaveTextContent('10000 m');
    await expect.element(page.getByRole('definition').first()).toHaveTextContent('266 km/h');
    await expect.element(page.getByText('Calculated with a constant true airspeed')).toBeVisible();
  });

  it('uses altitudes in the display unit', async () => {
    renderScreen(LS8_SPEEDS, LS8_SPEEDS, { ...metricUnits, altitude: 'ft', speed: 'kt' });

    await expect.element(button('VNE Up to 6562 ft 151.2 kt')).toBeVisible();
    await expect.element(page.getByRole('term').first()).toHaveTextContent('10000 ft');
    await expect.element(page.getByRole('term').last()).toHaveTextContent('35000 ft');
  });

  it('shows the own table', async () => {
    renderScreen({ ...LS8_SPEEDS, vne: ownTable }, LS8_SPEEDS);

    await expect.element(page.getByRole('term').last()).toHaveTextContent('9000 m');
    await expect.element(page.getByRole('definition').last()).toHaveTextContent('190 km/h');
    await expect
      .element(page.getByText('Calculated with a constant true airspeed'))
      .not.toBeInTheDocument();
  });

  it('saves VNE without an altitude', async () => {
    let onChange = renderScreen(NO_SPEEDS);

    await button('VNE Not set').click();
    await expect.element(field('Up to')).toHaveAttribute('placeholder', '2000');
    await field('Speed').fill('250');
    await expect.element(sheet.getByRole('definition').first()).toHaveTextContent('238 km/h');
    await button('Save').click();

    let vne = { speedMetersPerSecond: kmh(250), constantUpToMeters: null, table: [] };
    expect(onChange).toHaveBeenCalledExactlyOnceWith(vneChange(vne));
  });

  it('fills the own table with the calculated values', async () => {
    let onChange = renderScreen(LS8_SPEEDS);

    await button(/^VNE/).click();
    await field('Up to').fill('7000');
    await page.getByText('Own table').click();
    await expect.element(field('Altitude 1')).toHaveValue('8000');
    await expect.element(field('Altitude 3')).toHaveValue('10000');
    await field('VNE 1').fill('260');
    await button('Remove altitude 2').click();
    await button('Save').click();

    let { vne } = onChange.mock.calls[0]![0] as { vne: Vne };
    expect(vne.constantUpToMeters).toBe(7000);
    expect(vne.table.map(({ altitudeMeters }) => altitudeMeters)).toEqual([8000, 10000]);
    let speeds = vne.table.map(({ speedMetersPerSecond }) => speedMetersPerSecond * 3.6);
    expect(speeds[0]).toBeCloseTo(260);
    // The table stores the number that the field shows.
    expect(speeds[1]).toBeCloseTo(Math.round(speeds[1]!), 9);
  });

  it('sorts the own table and ignores empty rows', async () => {
    let onChange = renderScreen({ ...LS8_SPEEDS, vne: ownTable }, LS8_SPEEDS);

    await button(/^VNE/).click();
    await button('Add altitude').click();
    await expect.element(field('Altitude 3')).toHaveFocus();
    await userEvent.keyboard('7500{Enter}215');
    await button('Add altitude').click();
    await button('Save').click();

    let added = { altitudeMeters: 7500, speedMetersPerSecond: kmh(215) };
    let table = [ownTable.table[0], added, ownTable.table[1]];
    expect(onChange).toHaveBeenCalledExactlyOnceWith(vneChange({ ...ownTable, table }));
  });

  it('goes back to the calculated values', async () => {
    let onChange = renderScreen({ ...LS8_SPEEDS, vne: ownTable }, LS8_SPEEDS);

    await button(/^VNE/).click();
    await page.getByText('Calculated', { exact: true }).click();
    await page.getByText('Own table').click();
    await expect.element(field('Altitude 2')).toHaveValue('9000');
    await page.getByText('Calculated', { exact: true }).click();
    await button('Save').click();

    expect(onChange).toHaveBeenCalledExactlyOnceWith(vneChange({ ...ownTable, table: [] }));
  });

  it('says why the own table cannot be saved', async () => {
    let onChange = renderScreen({ ...LS8_SPEEDS, vne: ownTable }, LS8_SPEEDS);

    await button(/^VNE/).click();
    await field('Altitude 1').fill('4000');
    await button('Save').click();
    await expect.element(page.getByText('Enter more than 4000 m.')).toBeVisible();
    await expect.element(field('Altitude 1')).toHaveFocus();

    await field('Altitude 1').fill('9000');
    await field('VNE 2').fill('0');
    await button('Save').click();
    await expect.element(page.getByText('Enter each altitude only once.')).toBeVisible();
    await expect.element(page.getByText('Enter a number above 0.')).toBeVisible();

    await field('Up to').fill('-1');
    await button('Save').click();
    await expect.element(page.getByText('Enter a number, 0 or higher.')).toBeVisible();
    expect(onChange).not.toHaveBeenCalled();
  });
});
