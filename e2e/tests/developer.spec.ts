import type { TestApp } from './app';

import { expect } from '@playwright/test';

import { settingsFixture } from '../../frontend/src/lib/settings.fixture';
import { test } from './app';

function emitDeveloperMode(app: TestApp, developerMode: boolean) {
  return app.emit({ topic: 'settings', value: settingsFixture({ developerMode }) });
}

test('returns to the Main Menu when developer mode goes off', async ({ page, app }) => {
  await app.open('/menu');
  await emitDeveloperMode(app, true);
  await page.getByRole('link', { name: 'Developer' }).click();

  await page.getByRole('switch', { name: 'Developer mode' }).click();
  await expect
    .poll(() => app.settingsCommands())
    .toEqual([['changeSetting', { type: 'developerMode', enabled: false }]]);
  await expect(page).toHaveURL(/\/developer/);

  await emitDeveloperMode(app, false);
  await expect(page).toHaveURL(/\/menu/);
  await expect(page.getByRole('link', { name: 'Settings' })).toBeVisible();
  await expect(page.getByRole('link', { name: 'Developer' })).toBeHidden();
});

test('opens the Main Menu instead of the Developer page while developer mode is off', async ({
  page,
  app,
}) => {
  await app.open('/developer');

  await expect(page).toHaveURL(/\/menu/);
});
