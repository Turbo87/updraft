import type { Page } from '@playwright/test';

import { expect } from '@playwright/test';

import { fleetFixture } from '../../frontend/src/lib/aircraft.fixture';
import { test } from './app';

async function expectPath(page: Page, path: string) {
  await expect(page).toHaveURL((url) => url.pathname === path);
}

async function openUnits(page: Page) {
  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'Settings' }).click();
  await page.getByRole('link', { name: 'Units' }).click();
  await expectPath(page, '/settings/units');
}

test('opens the Main Menu with Back after the arrow to the settings', async ({ page, app }) => {
  await app.open('/');
  await openUnits(page);
  await page.getByRole('link', { name: 'Back to settings' }).click();
  await expectPath(page, '/settings');

  await page.goBack();
  await expectPath(page, '/menu');
});

test('leaves the app with Back after the arrows to the Flight View', async ({ page, app }) => {
  await app.open('/');
  await openUnits(page);
  await page.getByRole('link', { name: 'Back to settings' }).click();
  await page.getByRole('link', { name: 'Back to main menu' }).click();
  await page.getByRole('link', { name: 'Back to flight view' }).click();
  await expectPath(page, '/');

  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('replaces a direct URL with the parent', async ({ page, app }) => {
  await app.open('/settings/units');
  await page.getByRole('link', { name: 'Back to settings' }).click();
  await expectPath(page, '/settings');

  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('opens the aircraft with Back after the arrow of the polar', async ({ page, app }) => {
  await app.open('/aircraft');
  await app.emit({ topic: 'aircraft', value: fleetFixture() });
  await page.getByRole('link', { name: 'Edit D-0008' }).click();
  await page.getByRole('link', { name: '18 m' }).click();
  await page.getByRole('link', { name: 'Polar and wing area' }).click();
  await expect(page).toHaveURL(/\/polar$/);
  await page.getByRole('textbox', { name: 'Reference mass' }).fill('380');
  await page.getByRole('button', { name: 'Back to the configuration' }).click();
  await page.getByRole('alertdialog').getByRole('button', { name: 'Discard' }).click();
  await expect(page.getByRole('link', { name: 'Polar and wing area' })).toBeVisible();

  await page.goBack();
  await expect(page).toHaveURL(/\/aircraft\/[^/]+$/);
});

test('goes up one level with two fast taps', async ({ page, app }) => {
  await app.open('/');
  await openUnits(page);
  await page.getByRole('link', { name: 'Back to settings' }).evaluate((arrow: HTMLElement) => {
    arrow.click();
    arrow.click();
  });
  await expectPath(page, '/settings');

  await page.goBack();
  await expectPath(page, '/menu');
});

test('opens the parent in a webview without the Navigation API', async ({ page, app }) => {
  await page.addInitScript(() => Reflect.deleteProperty(window, 'navigation'));
  await app.open('/');
  expect(await page.evaluate(() => 'navigation' in window)).toBe(false);
  await openUnits(page);
  await page.getByRole('link', { name: 'Back to settings' }).click();
  await expectPath(page, '/settings');

  await page.goBack();
  await expectPath(page, '/settings');
});
