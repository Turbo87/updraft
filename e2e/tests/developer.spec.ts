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

test('follows the status of the WeGlide Live requests', async ({ page, app }) => {
  await app.open('/menu');
  await app.emitDeveloperMode(true);
  await page.getByRole('link', { name: 'Developer' }).click();
  let section = page.getByRole('region', { name: 'WeGlide Live traffic' });
  await expect(section).toContainText('Waiting for a response');

  await page.evaluate(() =>
    window.__updraftFake!.emitOgnStatus({
      state: { type: 'paused', reason: 'noNetwork' },
      lastSuccess: null,
    }),
  );

  await expect(section).toContainText('No network');
});

test('lists the log files and shows one in its folder', async ({ page, app }) => {
  let newer = { name: 'updraft.2026-12-26.log', date: Date.UTC(2026, 11, 26), size: 86_000 };
  let older = { name: 'updraft.2026-12-25.log', date: Date.UTC(2026, 11, 25), size: 1_240_000 };
  await page.clock.setFixedTime(Date.UTC(2026, 11, 25, 12));
  await app.openLogFiles([older]);
  let rows = page.getByRole('listitem');
  await expect(rows).toHaveText([/Today/]);

  // The app comes back from the background on the next day.
  await page.clock.setFixedTime(Date.UTC(2026, 11, 26, 12));
  await page.evaluate(
    (files) => {
      window.__updraftFake!.setLogFiles(files);
      document.dispatchEvent(new Event('visibilitychange'));
    },
    [newer, older],
  );
  await expect(rows).toHaveText([/Today/, /Yesterday/]);

  await page.getByRole('button', { name: 'Show in folder Yesterday' }).click();
  await expect
    .poll(() => page.evaluate(() => window.__updraftFake!.sharedLogFiles))
    .toEqual([older.name]);

  await page.getByRole('link', { name: 'Back to the Developer page' }).click();
  await expect(page.getByRole('link', { name: 'Log files' })).toBeVisible();
});

test('scrolls the log files below the header in landscape', async ({ page, app }) => {
  await page.setViewportSize({ width: 740, height: 360 });
  let days = [26, 25, 24, 23, 22, 21, 20];
  await app.openLogFiles(
    days.map((day) => ({
      name: `updraft.2026-12-${day}.log`,
      date: Date.UTC(2026, 11, day),
      size: 86_000,
    })),
  );
  await expect(page.getByRole('listitem')).toHaveCount(days.length);

  expect(await page.evaluate(() => document.documentElement.scrollHeight)).toBe(360);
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
