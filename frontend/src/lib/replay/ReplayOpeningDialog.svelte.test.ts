import type { OpenReplayError } from '#lib/client/index.js';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import ReplayOpeningDialog from './ReplayOpeningDialog.svelte';

function props(error: OpenReplayError | null) {
  let opening = { fileName: 'Flight.igc', error };
  return { opening, onCancel: vi.fn(), onChooseAnother: () => {} };
}

async function clickScrim(): Promise<void> {
  let scrim = document.querySelector<HTMLElement>('[data-dialog-overlay]');
  await page.elementLocator(scrim!).click({ position: { x: 4, y: 4 } });
}

it('continues the opening after a click on the scrim', async () => {
  let opening = props(null);
  await render(ReplayOpeningDialog, opening);

  await clickScrim();
  // An outside click closes a dialog after a short debounce.
  await new Promise((resolve) => setTimeout(resolve, 100));
  expect(opening.onCancel).not.toHaveBeenCalled();

  await page.getByRole('button', { name: 'Cancel' }).click();
  expect(opening.onCancel).toHaveBeenCalledOnce();
});

it('closes an error after a click on the scrim', async () => {
  let failed = props('unusable');
  await render(ReplayOpeningDialog, failed);

  await clickScrim();
  await expect.poll(() => failed.onCancel).toHaveBeenCalledOnce();
});
