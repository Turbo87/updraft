import type { Page } from '@playwright/test';

import { expect } from '@playwright/test';

import { test } from './app';

/** Goes back without a wait for a navigation, because an open dialog can stop it. */
async function pressBack(page: Page) {
  await page.evaluate(() => history.back());
}

/**
 * Goes back and waits until the app has stopped the navigation.
 *
 * A stopped navigation has two `popstate` events: the step back, and the step
 * that undoes it.
 */
async function pressBlockedBack(page: Page) {
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        let events = 0;
        window.addEventListener('popstate', () => {
          if (++events === 2) resolve();
        });
        history.back();
      }),
  );
}

test('closes the debug recording sheet and its confirmation one after the other', async ({
  page,
  app,
}) => {
  await app.open('/menu');
  await page.getByRole('link', { name: 'Debug recordings' }).click();
  await page.evaluate(() => {
    let fake = window.__updraftFake!;
    fake.setDebugRecordings([{ name: '2026.pcapng.gz', startedAt: 0, size: 6_400_000 }]);
    fake.emitDebugRecordingStatus({ activeFile: null, lastError: null });
  });
  await page.getByRole('listitem').getByRole('button').click();
  let sheet = page.getByRole('dialog');
  await sheet.getByRole('button', { name: 'Delete' }).click();
  let confirmation = page.getByRole('alertdialog');
  await expect(confirmation).toBeVisible();

  await pressBack(page);
  await expect(confirmation).toBeHidden();
  await expect(sheet).toBeVisible();

  await pressBack(page);
  await expect(sheet).toBeHidden();
  await expect(page).toHaveURL(/\/debug-recordings/);

  await pressBack(page);
  await expect(page).toHaveURL(/\/menu/);
});

test('closes the menu of a flight, and later only the confirmation that it opened', async ({
  page,
  app,
}) => {
  await app.open('/menu');
  await page.getByRole('link', { name: 'Flights' }).click();
  await page.evaluate(() => {
    let fake = window.__updraftFake!;
    fake.setIgcLogs([
      { name: '2026-12-22-XUP-K7M2QX-01.igc', date: 0, flight: null, signed: false },
    ]);
    fake.emitIgcLogStatus({ openLog: null, writeFailed: false, missingKey: null });
  });
  let openMenu = page.getByRole('button', { name: 'More actions' });
  let menu = page.getByRole('menu');
  await openMenu.click();
  await expect(menu).toBeVisible();

  await pressBack(page);
  await expect(menu).toBeHidden();
  await expect(page).toHaveURL(/\/flights/);

  await openMenu.click();
  await menu.getByRole('menuitem', { name: 'Delete' }).click();
  let confirmation = page.getByRole('alertdialog');
  await expect(confirmation).toBeVisible();

  await pressBack(page);
  await expect(confirmation).toBeHidden();
  await expect(menu).toBeHidden();
  await expect(page).toHaveURL(/\/flights/);

  await pressBack(page);
  await expect(page).toHaveURL(/\/menu/);
});

test('closes the import question before the data catalog', async ({ page, app }) => {
  await app.open('/settings');
  await page.getByRole('link', { name: 'Data', exact: true }).click();
  await app.emit({
    topic: 'airspace',
    value: { generation: 1, sources: [{ type: 'disabled', sourceName: 'local.txt' }] },
  });
  await page.evaluate(() => {
    window.__updraftApp!.client.selectDataFile = async () => ({
      selectionId: '1',
      sourceName: 'local.txt',
      dataType: 'airspace',
    });
  });
  await page.getByRole('button', { name: 'Add data' }).click();
  let importFile = page.getByRole('button', { name: 'Import custom file…', exact: true });
  await importFile.click();
  let question = page.getByRole('alertdialog');
  await expect(question).toBeVisible();

  await pressBack(page);
  await expect(question).toBeHidden();
  await expect(importFile).toBeVisible();

  await pressBack(page);
  await expect(importFile).toBeHidden();
  await expect(page).toHaveURL(/\/settings\/data/);

  await pressBack(page);
  await expect(page).toHaveURL(/\/settings\?/);
});

test('cancels a confirmation in the Main Menu', async ({ page, app }) => {
  await app.open('/');
  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('button', { name: 'Quit Updraft' }).click();
  let confirmation = page.getByRole('alertdialog');
  await expect(confirmation).toBeVisible();

  await pressBack(page);
  await expect(confirmation).toBeHidden();
  await expect(page).toHaveURL(/\/menu/);

  await pressBack(page);
  await expect(page).toHaveURL(/\/\?/);
});

test('does nothing while the flight boundary question is open', async ({ page, app }) => {
  await app.open('/');
  await page.getByRole('link', { name: 'Main menu' }).click();
  await app.emit({
    topic: 'flightBoundaryQuestion',
    value: { cause: 'positionJump', meters: 120_400 },
  });
  let question = page.getByRole('alertdialog');
  await expect(question).toBeVisible();

  await pressBlockedBack(page);
  await expect(question).toBeVisible();
  await expect(page).toHaveURL(/\/menu/);
  expect(await app.flightCommands()).toEqual([]);

  await question.getByRole('button', { name: 'Continue flight' }).click();
  await app.emit({ topic: 'flightBoundaryQuestion', value: null });
  await expect(question).toBeHidden();
  await pressBack(page);
  await expect(page).toHaveURL(/\/\?/);
});

test('keeps a confirmation open while its action runs', async ({ page, app }) => {
  await app.open('/menu');
  await page.getByRole('link', { name: 'Debug recordings' }).click();
  await page.evaluate(() => {
    let fake = window.__updraftFake!;
    fake.deleteDebugRecording = () => new Promise(() => {});
    fake.setDebugRecordings([{ name: '2026.pcapng.gz', startedAt: 0, size: 6_400_000 }]);
    fake.emitDebugRecordingStatus({ activeFile: null, lastError: null });
  });
  await page.getByRole('listitem').getByRole('button').click();
  await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
  let confirmation = page.getByRole('alertdialog');
  await confirmation.getByRole('button', { name: 'Delete' }).click();

  await pressBlockedBack(page);
  await expect(confirmation).toBeVisible();
  await expect(page).toHaveURL(/\/debug-recordings/);
});
