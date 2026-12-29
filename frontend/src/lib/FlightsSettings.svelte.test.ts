import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import FlightsSettings from './FlightsSettings.svelte';

const props = { engineNoise: true, setEngineNoise: async () => {}, microphoneAccess: true };

it('turns the engine noise measurement off', async () => {
  let setEngineNoise = vi.fn().mockResolvedValue(undefined);
  await render(FlightsSettings, { ...props, setEngineNoise });

  await page.getByRole('switch', { name: 'Measure engine noise' }).click();

  expect(setEngineNoise).toHaveBeenCalledExactlyOnceWith(false);
});

it('explains missing access to the microphone only while the measurement is on', async () => {
  let screen = await render(FlightsSettings, { ...props, microphoneAccess: false });
  let notice = page.getByRole('status');
  await expect.element(notice).toHaveTextContent('Updraft is not allowed to use the microphone.');

  await screen.rerender({ engineNoise: false });
  await expect.element(notice).not.toBeInTheDocument();

  // The access is not known until the first answer.
  await screen.rerender({ engineNoise: true, microphoneAccess: null });
  await expect.element(notice).not.toBeInTheDocument();
});
