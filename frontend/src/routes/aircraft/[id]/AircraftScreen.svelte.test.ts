import { afterEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { fleetFixture, LS8_SPEEDS } from '#lib/aircraft.fixture.js';
import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { metricUnits } from '#lib/settings.fixture.js';
import AircraftScreen from './AircraftScreen.svelte';

const aircraft = fleetFixture();
const [ls8, ask21] = aircraft.aircraft;
const removeButton = page.getByRole('button', { name: 'Remove aircraft' });
const configurations = page.getByRole('region', { name: 'Configurations' });
const confirmation = page.getByRole('alertdialog', { name: 'Remove D-0021?' });

const props = {
  units: metricUnits,
  presetConfigurations: [],
  onAddConfiguration: vi.fn(),
  onRemove: vi.fn(),
};

afterEach(() => applyLocaleSetting('en'));

describe('AircraftScreen.svelte', () => {
  it('shows the identity of the aircraft', async () => {
    render(AircraftScreen, { ...props, aircraft: ls8!, active: true });

    await expect.element(page.getByText('D-0008')).toBeVisible();
    await expect.element(page.getByText('LS 8', { exact: true })).toBeVisible();
    let identity = page.getByRole('link', { name: 'Identity L8, DD0008, 3E0008' });
    await expect.element(identity).toHaveAttribute('href', `/aircraft/${ls8!.id}/identity`);
    await expect
      .element(page.getByRole('link', { name: 'Seats and baggage Single-seater' }))
      .toHaveAttribute('href', `/aircraft/${ls8!.id}/seats`);
    await expect
      .element(page.getByRole('link', { name: 'Engine No engine' }))
      .toHaveAttribute('href', `/aircraft/${ls8!.id}/engine`);
    await expect
      .element(
        page.getByRole('link', {
          name: 'Equipment and ballast 2 items, trim ballast up to 7.5 kg',
        }),
      )
      .toHaveAttribute('href', `/aircraft/${ls8!.id}/equipment`);
  });

  it('says that the aircraft has no IDs', async () => {
    render(AircraftScreen, { ...props, aircraft: ask21!, active: true });

    await expect
      .element(page.getByRole('link', { name: 'Identity No competition ID or radio IDs' }))
      .toBeVisible();
  });

  it('links to the values of the only configuration', async () => {
    render(AircraftScreen, { ...props, aircraft: ask21!, active: true });

    let path = `/aircraft/${ask21!.id}/configurations/${ask21!.configurations[0]!.id}`;
    for (let [name, target] of [
      ['Polar and wing area 33 @ 95 km/h, 17.95 m²', 'polar'],
      ['Water ballast No tanks', 'water-ballast'],
      ['Speeds No VNE', 'speeds'],
      ['Flaps No flaps', 'flaps'],
      ['Masses Empty 360 kg, max. 600 kg', 'masses'],
      ['Handicaps DMSt 92, OLC 92', 'handicaps'],
    ]) {
      await expect
        .element(page.getByRole('link', { name }))
        .toHaveAttribute('href', `${path}/${target}`);
    }
    await expect.element(configurations).not.toBeInTheDocument();
  });

  it('uses the decimal comma in German', async () => {
    applyLocaleSetting('de');
    let configuration = {
      ...ls8!.configurations[0]!,
      speeds: {
        ...LS8_SPEEDS,
        stallSpeed: { speedMetersPerSecond: 68.5 / 3.6, massKilograms: null },
        vne: { ...LS8_SPEEDS.vne!, speedMetersPerSecond: 280.5 / 3.6 },
      },
    };
    let aircraft = { ...ls8!, configurations: [configuration] };
    render(AircraftScreen, { ...props, aircraft, active: true });

    for (let name of [
      'Polare und Flügelfläche 44 @ 102 km/h, 10,5 m²',
      'Wasserballast 2 Tanks, 195,5 L',
      'Geschwindigkeiten VNE 280,5 km/h, VS 68,5 km/h',
    ]) {
      await expect.element(page.getByRole('link', { name })).toBeVisible();
    }
  });

  it('lists several configurations', async () => {
    render(AircraftScreen, { ...props, aircraft: ls8!, active: true });

    let [first, second] = ls8!.configurations;
    for (let [name, id] of [
      ['15 m 44 @ 102 km/h, 10.5 m²', first!.id],
      ['18 m 48 @ 99 km/h, 11.4 m²', second!.id],
    ]) {
      await expect
        .element(configurations.getByRole('link', { name }))
        .toHaveAttribute('href', `/aircraft/${ls8!.id}/configurations/${id}`);
    }
  });

  it('adds a configuration in a dialog', async () => {
    let onAddConfiguration = vi.fn().mockResolvedValue(undefined);
    render(AircraftScreen, { ...props, aircraft: ask21!, active: true, onAddConfiguration });

    await page.getByRole('button', { name: 'Add configuration' }).click();
    let dialog = page.getByRole('dialog', { name: 'Add configuration' });
    await dialog.getByRole('textbox', { name: 'Name' }).fill('Club');
    await dialog.getByRole('button', { name: 'Close' }).click();
    await expect.element(dialog).not.toBeInTheDocument();
    expect(onAddConfiguration).not.toHaveBeenCalled();

    // The dialog does not keep the old name.
    await page.getByRole('button', { name: 'Add configuration' }).click();
    await expect.element(dialog.getByRole('textbox', { name: 'Name' })).toHaveValue('');
  });

  it('does not offer to remove the active aircraft', async () => {
    render(AircraftScreen, { ...props, aircraft: ls8!, active: true });

    await expect
      .element(page.getByText('To remove this aircraft, activate another one first.'))
      .toBeVisible();
    await expect.element(removeButton).not.toBeInTheDocument();
  });

  it('asks before it removes the aircraft', async () => {
    let onRemove = vi.fn().mockResolvedValue(undefined);
    render(AircraftScreen, { ...props, aircraft: ask21!, active: false, onRemove });

    await removeButton.click();
    await confirmation.getByRole('button', { name: 'Cancel' }).click();
    await expect.element(confirmation).not.toBeInTheDocument();
    expect(onRemove).not.toHaveBeenCalled();

    await removeButton.click();
    await confirmation.getByRole('button', { name: 'Remove aircraft' }).click();
    expect(onRemove).toHaveBeenCalledOnce();
  });

  it('keeps the confirmation open when the removal fails', async () => {
    let onRemove = vi.fn().mockRejectedValue(new Error('driver stopped'));
    render(AircraftScreen, { ...props, aircraft: ask21!, active: false, onRemove });

    await removeButton.click();
    await confirmation.getByRole('button', { name: 'Remove aircraft' }).click();

    await expect
      .element(confirmation.getByRole('alert'))
      .toHaveTextContent('Could not remove the aircraft. Try again.');
  });
});
