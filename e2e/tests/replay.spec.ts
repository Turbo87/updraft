import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus';
import type { Topic } from '#lib/protocol/generated/Topic';

import { expect } from '@playwright/test';

import { test } from './app';

const REPLAY: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: Date.UTC(2026, 6, 4, 12, 39, 32),
  seekTarget: null,
  playback: 'playing',
  speed: 1,
};

const JUMP: Topic = {
  topic: 'flightBoundaryQuestion',
  value: { cause: 'positionJump', meters: 120_400 },
};

test('opens a replay from the menu and returns to normal mode', async ({ page, app }) => {
  await app.open('/');
  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'Replay' }).click();
  expect(await app.replayCommands()).toEqual(['openReplay']);
  await expect(page.getByRole('dialog')).toBeHidden();

  await page.evaluate(() => window.__updraftFake!.replayOpening!.onReading('Flight.igc'));
  let dialog = page.getByRole('dialog', { name: 'Opening replay' });
  await expect(dialog).toContainText('Flight.igc');

  await app.emitMode([{ topic: 'replay', value: REPLAY }]);
  await page.evaluate(() => window.__updraftFake!.replayOpening!.resolve(true));
  await expect(dialog).toBeHidden();
  await expect(page).toHaveURL(/\/(\?.*)?$/);
  let bar = page.getByRole('region', { name: 'Replay' });
  await expect(bar).toContainText('12:39:32');
  await expect(bar.getByText('No position yet')).toBeHidden();
  // The fake profile has its first fix at 10:04.
  let beforeFirstFix = Date.UTC(2026, 6, 4, 10, 3);
  await app.emit({ topic: 'replay', value: { ...REPLAY, unixMilliseconds: beforeFirstFix } });
  await expect(bar.getByText('No position yet')).toBeVisible();

  await bar.getByRole('button', { name: 'Pause' }).click();
  await app.emit({ topic: 'replay', value: { ...REPLAY, playback: 'paused' } });
  await bar.getByRole('button', { name: 'Next fix' }).click();
  await bar.getByRole('button', { name: 'Speed' }).click();
  await bar.getByRole('button', { name: '50×' }).click();
  await bar.getByRole('button', { name: 'Stop replay' }).click();
  let commands = await app.replayCommands();
  let pause = ['setReplayPlaying', false];
  expect(commands.slice(1)).toEqual([pause, 'stepReplay', ['setReplaySpeed', 50], 'stopReplay']);

  await app.emitMode([{ topic: 'replay', value: null }]);
  await expect(bar).toBeHidden();
});

test('cancels the opening and offers another file after an error', async ({ page, app }) => {
  await app.open('/menu');
  let replay = page.getByRole('link', { name: 'Replay' });
  let select = () =>
    page.evaluate(() => window.__updraftFake!.replayOpening!.onReading('Broken.igc'));

  await replay.click();
  await select();
  await page.getByRole('button', { name: 'Cancel' }).click();
  await expect(page.getByRole('dialog')).toBeHidden();

  await replay.click();
  await select();
  await page.evaluate(() => window.__updraftFake!.replayOpening!.reject(new Error('unusable')));
  let error = page.getByRole('dialog', { name: 'Cannot open replay' });
  await expect(error.getByRole('alert')).toContainText('IGC or NMEA');
  await error.getByRole('button', { name: 'Choose another file' }).click();
  await expect(error).toBeHidden();

  let open = 'openReplay';
  expect(await app.replayCommands()).toEqual([open, 'cancelReplay', open, open]);
});

test('follows the glider of the new mode and hides an alert of the previous mode', async ({
  page,
  app,
}) => {
  await app.open('/');
  await app.emit(JUMP);
  let question = page.getByRole('alertdialog', { name: 'New flight?' });
  await expect(question).toBeVisible();
  await page.evaluate(() => (window.__updraftApp!.mapState.followMode = false));

  await app.emitMode([
    { topic: 'replay', value: REPLAY },
    { topic: 'flightBoundaryQuestion', value: null },
  ]);

  await expect(question).toBeHidden();
  expect(await page.evaluate(() => window.__updraftApp!.mapState.followMode)).toBe(true);
});

test('shows the replay on other screens and locks the devices', async ({ page, app }) => {
  await app.open('/');
  await app.emitMode([{ topic: 'replay', value: REPLAY }]);
  await page.getByRole('link', { name: 'Main menu' }).click();
  await expect(page.getByRole('link', { name: 'Replay Flight.igc' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'New flight' })).toBeHidden();

  await page.getByRole('link', { name: 'Navigation' }).click();
  await page.getByRole('link', { name: 'Task' }).click();
  await expect(page.getByRole('heading', { name: 'Replay task', exact: true })).toBeVisible();
  await expect(page.getByText('Changes apply only to the replay.')).toBeVisible();

  await app.emitMode([{ topic: 'replay', value: null }]);
  await expect(page.getByRole('heading', { name: 'Task', exact: true })).toBeVisible();
});

test('replaces each device page during a replay', async ({ page, app }) => {
  for (let path of ['/settings/devices', '/settings/devices/new', '/settings/devices/1']) {
    await app.open(path);
    // A page that loads during a replay gets the replay as its first mode.
    await app.emit({ topic: 'replay', value: REPLAY });
    await expect(page.getByRole('heading', { name: 'Locked during a replay' })).toBeVisible();
  }
});
