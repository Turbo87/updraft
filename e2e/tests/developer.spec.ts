import { expect } from '@playwright/test';

import { test } from './app';

test('unlocks developer mode on the About page', async ({ page, app }) => {
  await app.open('/about');
  let buildTime = page.getByText('Built', { exact: true });
  await buildTime.click({ clickCount: 6 });
  await page.getByRole('link', { name: 'Back to main menu' }).click();
  await page.getByRole('link', { name: 'About' }).click();
  await buildTime.click({ clickCount: 6 });
  expect(await app.settingsCommands()).toEqual([]);

  await buildTime.click();
  await expect
    .poll(() => app.settingsCommands())
    .toEqual([['changeSetting', { type: 'developerMode', enabled: true }]]);
  await app.emitDeveloperMode(true);

  await page.getByRole('link', { name: 'Developer' }).click();
  await expect(page).toHaveURL(/\/developer/);
  await expect(page.getByRole('button', { name: 'Disable developer mode' })).toBeVisible();
});

test('returns to the Main Menu when developer mode goes off', async ({ page, app }) => {
  await app.open('/menu');
  await app.emitDeveloperMode(true);
  await page.getByRole('link', { name: 'Developer' }).click();

  await page.getByRole('button', { name: 'Disable developer mode' }).click();
  await expect
    .poll(() => app.settingsCommands())
    .toEqual([['changeSetting', { type: 'developerMode', enabled: false }]]);
  await expect(page).toHaveURL(/\/developer/);

  await app.emitDeveloperMode(false);
  await expect(page).toHaveURL(/\/menu/);
  await expect(page.getByRole('link', { name: 'Settings' })).toBeVisible();
  await expect(page.getByRole('link', { name: 'Developer' })).toBeHidden();
});

test('has no button to disable developer mode while it is always on', async ({ page, app }) => {
  await app.open('/menu');
  await page.evaluate(() => (window.__updraftFake!.developerModeAlwaysOn = true));
  await app.emitDeveloperMode(true);
  await page.getByRole('link', { name: 'Developer' }).click();

  await expect(page.getByRole('link', { name: 'Debug recordings' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Disable developer mode' })).toBeHidden();
});

test('follows the status of the OGN requests', async ({ page, app }) => {
  await app.open('/menu');
  await app.emitDeveloperMode(true);
  await page.getByRole('link', { name: 'Developer' }).click();
  let section = page.getByRole('region', { name: 'OGN traffic' });
  await expect(section).toContainText('Waiting for a response');

  await page.evaluate(() =>
    window.__updraftFake!.emitOgnStatus({
      state: { type: 'paused', reason: 'noNetwork' },
      lastSuccess: null,
    }),
  );

  await expect(section).toContainText('No network');
});

test('opens the Main Menu instead of the Developer page while developer mode is off', async ({
  page,
  app,
}) => {
  await app.open('/developer');

  await expect(page).toHaveURL(/\/menu/);
});

test('keeps the debug recordings closed after developer mode goes off', async ({ page, app }) => {
  await app.openDebugRecordings();
  await page.getByRole('link', { name: 'Back to the Developer page' }).click();
  await expect(page).toHaveURL(/\/developer/);
  await app.emitDeveloperMode(false);
  await expect(page).toHaveURL(/\/menu/);

  await page.evaluate(
    () =>
      new Promise((resolve) => {
        window.addEventListener('popstate', resolve, { once: true });
        history.back();
      }),
  );

  await expect(page).toHaveURL(/\/menu/);
  await expect(page.getByRole('heading', { name: 'Main menu' })).toBeVisible();
});

test('opens the Main Menu when developer mode goes off right after a tap on a link', async ({
  page,
  app,
}) => {
  await app.openDebugRecordings();
  let back = page.getByRole('link', { name: 'Back to the Developer page' });
  await expect(back).toBeVisible();

  await back.evaluate((link: HTMLAnchorElement) => {
    link.click();
    let value = { ...window.__updraftApp!.settings.current, developerMode: false };
    // SvelteKit starts the navigation of the link after the next frame.
    requestAnimationFrame(() => window.__updraftFake!.emit({ topic: 'settings', value }));
  });

  await expect(page).toHaveURL(/\/menu/);
});
