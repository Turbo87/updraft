import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { fleetFixture } from '#lib/aircraft.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import ConfigurationScreen from './ConfigurationScreen.svelte';

const [ls8] = fleetFixture().aircraft;
const [ls815m, ls818m] = ls8!.configurations;
const removeButton = page.getByRole('button', { name: 'Remove configuration' });
const name = page.getByRole('textbox', { name: 'Name' });

function renderScreen(configuration: Partial<typeof ls815m> = {}) {
  let onChange = vi.fn().mockResolvedValue(undefined);
  let changed = { ...ls818m!, ...configuration };
  let aircraft = { ...ls8!, configurations: [ls815m!, changed] };
  render(ConfigurationScreen, {
    aircraft,
    configuration: changed,
    active: false,
    units: metricUnits,
    onChange,
    onRemove: vi.fn(),
  });
  return onChange;
}

it('changes the name', async () => {
  let onChange = renderScreen();

  await expect.element(name).toHaveValue('18 m');
  await name.fill(' Competition ');
  await userEvent.keyboard('{Enter}');

  expect(onChange.mock.calls).toEqual([
    [{ type: 'configurationName', configurationId: ls818m!.id, name: 'Competition' }],
  ]);
});

it('restores the name from the preset', async () => {
  let onChange = renderScreen({ name: 'Competition' });

  await page.getByRole('button', { name: 'Use “18 m” from the preset' }).click();

  expect(onChange.mock.calls).toEqual([
    [{ type: 'configurationName', configurationId: ls818m!.id, name: null }],
  ]);
});

it('rejects the name of another configuration', async () => {
  let onChange = renderScreen({ name: 'Competition' });

  await name.fill('15 M');
  await userEvent.keyboard('{Enter}');

  await expect
    .element(page.getByRole('alert'))
    .toHaveTextContent('Another configuration of this aircraft has this name.');
  expect(onChange).not.toHaveBeenCalled();
});

it('rejects an empty field only without a name from the preset', async () => {
  let onChange = renderScreen({ name: 'Club', presetName: null });

  await name.fill('');
  await userEvent.keyboard('{Enter}');

  await expect.element(page.getByRole('alert')).toHaveTextContent('Enter a name.');
  expect(onChange).not.toHaveBeenCalled();
});

it('asks before it removes the configuration', async () => {
  let onRemove = vi.fn().mockResolvedValue(undefined);
  render(ConfigurationScreen, {
    aircraft: ls8!,
    configuration: ls818m!,
    active: false,
    units: metricUnits,
    onChange: vi.fn(),
    onRemove,
  });

  await removeButton.click();
  expect(onRemove).not.toHaveBeenCalled();
  await page
    .getByRole('alertdialog', { name: 'Remove 18 m?' })
    .getByRole('button', { name: 'Remove configuration' })
    .click();
  expect(onRemove).toHaveBeenCalledOnce();
});

it('does not offer to remove the active configuration', async () => {
  render(ConfigurationScreen, {
    aircraft: ls8!,
    configuration: ls815m!,
    active: true,
    units: metricUnits,
    onChange: vi.fn(),
    onRemove: vi.fn(),
  });

  await expect
    .element(page.getByText('To remove this configuration, activate another one first.'))
    .toBeVisible();
  await expect.element(removeButton).not.toBeInTheDocument();
});

it('does not offer to remove the last configuration', async () => {
  render(ConfigurationScreen, {
    aircraft: { ...ls8!, configurations: [ls818m!] },
    configuration: ls818m!,
    active: false,
    units: metricUnits,
    onChange: vi.fn(),
    onRemove: vi.fn(),
  });

  await expect.element(name).toBeVisible();
  await expect.element(removeButton).not.toBeInTheDocument();
});

it('shows a name for a configuration without one', async () => {
  renderScreen({ name: null, presetName: null, presetConfigurationId: null });

  await expect.element(page.getByRole('heading', { name: 'Standard' })).toBeVisible();
  await expect.element(name).toHaveValue('');
  await expect.element(name).toHaveAttribute('placeholder', 'Standard');
});

it('shows the ID from the preset for an unknown configuration', async () => {
  renderScreen({ name: null, presetName: null, presetPolar: null, presetConfigurationId: '20m' });

  await expect.element(page.getByRole('heading', { name: '20m' })).toBeVisible();
});
