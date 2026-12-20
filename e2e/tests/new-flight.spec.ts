import { expect } from '@playwright/test';

import { test } from './app';

test('starts a new flight from the Main Menu after a confirmation', async ({ page, app }) => {
  await app.open('/menu');
  await page.getByRole('button', { name: 'New flight' }).click();

  let dialog = page.getByRole('alertdialog', { name: 'Start a new flight?' });
  await expect(dialog).toContainText(
    'This resets MC, bugs, water, QNH, the second person, and baggage, and deletes the current flight recording.',
  );
  await dialog.getByRole('button', { name: 'New flight' }).click();

  await expect(dialog).toBeHidden();
  expect(await app.flightCommands()).toEqual([['startNewFlight']]);
});

test('keeps the confirmation open when the new flight fails', async ({ page, app }) => {
  await app.open('/menu');
  await page.evaluate(() => {
    window.__updraftFake!.startNewFlight = () => Promise.reject(new Error('driver stopped'));
  });
  await page.getByRole('button', { name: 'New flight' }).click();

  let dialog = page.getByRole('alertdialog', { name: 'Start a new flight?' });
  await dialog.getByRole('button', { name: 'New flight' }).click();

  await expect(dialog.getByRole('alert')).toHaveText('Could not start a new flight.');
  await expect(dialog).toBeVisible();
});
