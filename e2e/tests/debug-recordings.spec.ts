import type { DebugRecordingFile } from '#lib/client';

import { expect } from '@playwright/test';

import { test } from './app';

const active: DebugRecordingFile = {
  name: '2026-12-10T08-00-00Z.pcapng.gz',
  startedAt: Date.UTC(2026, 11, 10, 8),
  size: 6_400_000,
};
const closed: DebugRecordingFile = {
  name: '2026-12-09T14-03-27Z.pcapng.gz',
  startedAt: Date.UTC(2026, 11, 9, 14, 3, 27),
  size: 38_200_000,
};

test('closes the map panel only once when two audio updates arrive before Back completes', async ({
  page,
  app,
}) => {
  await app.open('/');
  await page.evaluate(() => {
    window.__updraftFake!.emitDebugRecordingStatus({
      activeFile: 'flight.pcapng.gz',
      lastError: null,
      audio: { enabled: true, state: 'recording', frames: 48000, bytes: 19000, low: false },
    });
  });
  await page.getByRole('button', { name: 'Recording audio' }).click();
  await expect(page.getByRole('button', { name: 'Stop audio' })).toBeVisible();
  let backRequests = await page.evaluate(async () => {
    let back = history.back;
    let count = 0;
    history.back = () => {
      count++;
    };
    try {
      let fake = window.__updraftFake!;
      fake.emitDebugRecordingStatus({
        activeFile: 'flight.pcapng.gz',
        lastError: null,
        audio: { enabled: true, state: 'stopped', frames: 48000, bytes: 19000, low: false },
      });
      await new Promise(requestAnimationFrame);
      await fake.setDebugAudio(false);
      await new Promise(requestAnimationFrame);
      return count;
    } finally {
      history.back = back;
    }
  });
  expect(backRequests).toBe(1);
});

test('turns on debug recording from the Main Menu', async ({ page, app }) => {
  await app.open('/menu');
  await page.getByRole('link', { name: 'Debug recordings' }).click();

  await expect(page.getByRole('heading', { name: 'Debug recordings', exact: true })).toBeVisible();
  await expect(page.getByText('No debug recordings')).toBeVisible();
  await page.getByRole('switch', { name: 'Record debug data' }).click();

  await expect
    .poll(() => app.settingsCommands())
    .toEqual([['changeSetting', { type: 'debugRecording', enabled: true }]]);
});

test('shares and deletes a recording that is not being written', async ({ page, app }) => {
  await app.open('/debug-recordings');
  await page.evaluate(
    ({ active, closed }) => {
      let fake = window.__updraftFake!;
      fake.setDebugRecordings([active, closed]);
      fake.emitDebugRecordingStatus({ activeFile: active.name, lastError: null });
    },
    { active, closed },
  );

  let rows = page.getByRole('listitem');
  await expect(rows).toHaveCount(2);
  await expect(rows.first()).toContainText('Recording');
  await rows.last().getByRole('button').click();
  let sheet = page.getByRole('dialog');
  await sheet.getByRole('button', { name: 'Show in folder' }).click();
  await expect
    .poll(() => page.evaluate(() => window.__updraftFake!.sharedDebugRecordings))
    .toEqual([closed.name]);

  await sheet.getByRole('button', { name: 'Delete' }).click();
  let confirm = page.getByRole('alertdialog', { name: 'Delete debug recording?' });
  await confirm.getByRole('button', { name: 'Delete' }).click();

  await expect(confirm).toBeHidden();
  await expect(sheet).toBeHidden();
  await expect(rows).toHaveCount(1);
  await expect(rows.first()).toContainText('Recording');
});
