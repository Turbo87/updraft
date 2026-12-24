import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../app.css';

import { settingsFixture } from '#lib/settings.fixture.js';
import DeveloperScreen from './DeveloperScreen.svelte';

it('turns off developer mode and blocks the switch until the change ends', async () => {
  let { promise, resolve } = Promise.withResolvers<void>();
  let changeSetting = vi.fn(() => promise);
  render(DeveloperScreen, { settings: settingsFixture(), changeSetting });
  let developerMode = page.getByRole('switch', { name: 'Developer mode' });
  await expect.element(developerMode).toBeChecked();

  await developerMode.click();

  expect(changeSetting).toHaveBeenCalledExactlyOnceWith({ type: 'developerMode', enabled: false });
  await expect.element(developerMode).toBeDisabled();
  await expect.element(developerMode).toBeChecked();
  resolve();
  await expect.element(developerMode).toBeEnabled();
});

it('keeps the switch on and shows an error when the change fails', async () => {
  let changeSetting = vi.fn().mockRejectedValueOnce(new Error()).mockResolvedValueOnce(undefined);
  render(DeveloperScreen, { settings: settingsFixture(), changeSetting });
  let developerMode = page.getByRole('switch', { name: 'Developer mode' });

  await developerMode.click();
  let error = page.getByRole('alert');
  await expect.element(error).toHaveTextContent('Could not change developer mode.');
  await expect.element(developerMode).toBeChecked();

  await developerMode.click();
  await expect.element(error).not.toBeInTheDocument();
});

it.each([
  { type: 'debugPanel', name: 'Debug panel' },
  { type: 'tileBoundaries', name: 'Tile boundaries' },
  { type: 'hitAreas', name: 'Hit areas of traffic and waypoints' },
  { type: 'collisionBoxes', name: 'Label collision boxes' },
  { type: 'mapPadding', name: 'Map padding' },
  { type: 'overdraw', name: 'Overdraw Hides the normal map colours.' },
  { type: 'continuousRedraw', name: 'Continuous redraw Uses more battery.' },
] as const)('turns $type on and off', async ({ type, name }) => {
  let { promise, resolve } = Promise.withResolvers<void>();
  let changeSetting = vi.fn().mockReturnValueOnce(promise).mockRejectedValueOnce(new Error());
  let view = await render(DeveloperScreen, { settings: settingsFixture(), changeSetting });
  let option = page.getByRole('switch', { name });
  await expect.element(option).not.toBeChecked();

  await option.click();

  expect(changeSetting).toHaveBeenLastCalledWith({ type, enabled: true });
  await expect.element(option).toBeDisabled();
  await expect.element(option).not.toBeChecked();
  await view.rerender({ settings: settingsFixture({ [type]: true }) });
  resolve();
  await expect.element(option).toBeEnabled();
  await expect.element(option).toBeChecked();
  expect(page.getByRole('switch', { checked: true }).elements()).toHaveLength(2);

  await option.click();

  expect(changeSetting).toHaveBeenLastCalledWith({ type, enabled: false });
  await expect.element(page.getByRole('alert')).toHaveTextContent('Could not save the change.');
  await expect.element(option).toBeChecked();
});
