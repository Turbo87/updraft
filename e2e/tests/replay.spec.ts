import type { Engine } from '#lib/protocol/generated/Engine';
import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus';
import type { Topic } from '#lib/protocol/generated/Topic';

import { expect } from '@playwright/test';

import { aircraftFixture } from '../../frontend/src/lib/aircraft.fixture';
import { RECORDING_START, test, trailSample } from './app';

const REPLAY: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: Date.UTC(2026, 6, 4, 12, 39, 32),
  seek: null,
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
  expect(await app.replayCommands()).toEqual([['openReplay']]);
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
  expect(commands.slice(1)).toEqual([
    pause,
    ['stepReplay'],
    ['setReplaySpeed', 50],
    ['stopReplay'],
  ]);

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
  await expect(error.getByRole('alert')).toContainText('IGC file');
  await error.getByRole('button', { name: 'Choose another file' }).click();
  await expect(error).toBeHidden();

  for (let [reason, text] of [
    ['severalSections', 'more than one section'],
    ['noData', 'no data that Updraft can replay'],
  ]) {
    await select();
    await page.evaluate((it) => window.__updraftFake!.replayOpening!.reject(it), reason);
    await expect(error.getByRole('alert')).toContainText(text);
    await error.getByRole('button', { name: 'Choose another file' }).click();
  }

  let open = ['openReplay'];
  expect(await app.replayCommands()).toEqual([open, ['cancelReplay'], open, open, open, open]);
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
  await expect(page.getByRole('region', { name: 'Replay', exact: true })).toBeHidden();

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

test('hides the engine runs after a change to an aircraft without an engine', async ({
  page,
  app,
}) => {
  await app.open('/');
  let aircraft = (engine: Engine): Topic => {
    let value = aircraftFixture();
    for (let it of value.aircraft) it.engine = engine;
    return { topic: 'aircraft', value };
  };
  let jet = aircraft({ type: 'sustainer', drive: 'jet' });
  await app.emitMode([{ topic: 'replay', value: REPLAY }, jet]);
  let runs = page.getByRole('slider', { name: 'Replay position' }).locator('.engine');
  await expect(runs).not.toHaveCount(0);

  await app.emit(aircraft({ type: 'none' }));

  await expect(runs).toHaveCount(0);
});

test('moves the replay with the altitude graph and loads the trail again', async ({
  page,
  app,
}) => {
  await app.open('/');
  let trail = (seconds: number): Topic => ({
    topic: 'trail',
    value: {
      recordingStart: RECORDING_START,
      sample: trailSample(seconds),
      maxAltitudeMslMeters: 500,
      maxAltitudeAglMeters: 300,
    },
  });
  let segments = () =>
    page.evaluate(() => window.__updraftApp!.trail.segments.featureCollection().features.length);
  await app.setFlightRecording([0, 1, 2, 3].map(trailSample));
  await app.emitMode([{ topic: 'replay', value: REPLAY }, trail(3)]);
  await expect.poll(segments).toBe(3);
  await page.evaluate(() => (window.__updraftApp!.mapState.followMode = false));

  let bar = page.getByRole('region', { name: 'Replay' });
  let box = (await bar.getByRole('slider', { name: 'Replay position' }).boundingBox())!;
  await page.mouse.move(box.x + 14, box.y + 20);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width / 2, box.y + 20);
  expect(await app.replayCommands()).toEqual([]);
  await page.mouse.up();
  // The fake profile is from 10:04 to 15:04.
  let target = Date.UTC(2026, 6, 4, 12, 34);
  expect(await app.replayCommands()).toEqual([['seekReplay', target]]);

  await app.emit({ topic: 'replay', value: { ...REPLAY, seek: { target, percent: 40 } } });
  await expect(bar.getByText('Going to')).toBeVisible();
  await expect(bar.getByRole('progressbar')).toHaveAttribute('aria-valuenow', '40');
  await app.setFlightRecording([0, 1].map(trailSample));
  let replay = { ...REPLAY, unixMilliseconds: target };
  await app.emitSeek([{ topic: 'replay', value: replay }, trail(1)]);

  await expect(bar.getByText('Going to')).toBeHidden();
  await expect(bar).toContainText('12:34:00');
  await expect.poll(segments).toBe(1);
  // The map stays where the pilot moved it, because the mode is the same.
  expect(await page.evaluate(() => window.__updraftApp!.mapState.followMode)).toBe(false);
});
