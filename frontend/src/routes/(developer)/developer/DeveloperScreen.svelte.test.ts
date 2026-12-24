import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../app.css';

import DeveloperScreen from './DeveloperScreen.svelte';

it('turns off developer mode and blocks the switch until the change ends', async () => {
  let { promise, resolve } = Promise.withResolvers<void>();
  let onTurnOff = vi.fn(() => promise);
  render(DeveloperScreen, { onTurnOff });
  let developerMode = page.getByRole('switch', { name: 'Developer mode' });
  await expect.element(developerMode).toBeChecked();

  await developerMode.click();

  expect(onTurnOff).toHaveBeenCalledOnce();
  await expect.element(developerMode).toBeDisabled();
  await expect.element(developerMode).toBeChecked();
  resolve();
  await expect.element(developerMode).toBeEnabled();
});

it('keeps the switch on and shows an error when the change fails', async () => {
  let onTurnOff = vi.fn().mockRejectedValueOnce(new Error()).mockResolvedValueOnce(undefined);
  render(DeveloperScreen, { onTurnOff });
  let developerMode = page.getByRole('switch', { name: 'Developer mode' });

  await developerMode.click();
  let error = page.getByRole('alert');
  await expect.element(error).toHaveTextContent('Could not change developer mode.');
  await expect.element(developerMode).toBeChecked();

  await developerMode.click();
  await expect.element(error).not.toBeInTheDocument();
});
