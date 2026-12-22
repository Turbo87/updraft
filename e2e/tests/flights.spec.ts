import type { StoredIgcLog } from '#lib/client';

import { expect } from '@playwright/test';

import { test } from './app';

const TAKEOFF = Date.UTC(2026, 11, 22, 12);
const finished: StoredIgcLog = {
  name: '2026-12-22-XUP-K7M2QX-01.igc',
  date: Date.UTC(2026, 11, 22),
  flight: { takeoff: TAKEOFF, duration: 4_380 },
};

test('stops the open log and shows the finished one in the folder', async ({ page, app }) => {
  await app.open('/menu');
  await page.getByRole('link', { name: 'Flights' }).click();
  await expect(page.getByRole('heading', { name: 'No flights yet' })).toBeVisible();

  await page.evaluate((takeoff) => {
    window.__updraftFake!.emitIgcLogStatus({ openLog: { takeoff }, writeFailed: false });
  }, TAKEOFF);
  await page.getByRole('button', { name: 'Stop' }).click();
  let confirm = page.getByRole('alertdialog', { name: 'Stop the recording?' });
  await confirm.getByRole('button', { name: 'Stop' }).click();
  await expect(confirm).toBeHidden();

  // The page loads the list again when the status changes.
  await page.evaluate((finished) => {
    let fake = window.__updraftFake!;
    fake.setIgcLogs([finished]);
    fake.emitIgcLogStatus({ openLog: null, writeFailed: false });
  }, finished);
  await expect(page.getByRole('listitem')).toContainText('1:13 h');
  await page.getByRole('button', { name: 'Show in folder' }).click();

  await expect
    .poll(() => page.evaluate(() => window.__updraftFake!.igcLogCommands))
    .toEqual([['stopIgcLog'], ['showIgcLogInFolder', finished.name]]);
});

test('Main Menu on Android has no link to the flights', async ({ browser, baseURL }) => {
  let userAgent = 'Mozilla/5.0 (Linux; Android 15; wv) Chrome/140.0';
  let page = await browser.newPage({ userAgent, ...(baseURL && { baseURL }) });
  await page.goto('/menu?testMode=1');

  await expect(page.getByRole('link', { name: 'Replay' })).toBeVisible();
  await expect(page.getByRole('link', { name: 'Flights' })).toBeHidden();
  await page.close();
});
