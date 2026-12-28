import type { Locator } from '@playwright/test';
import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus';
import type { Topic } from '#lib/protocol/generated/Topic';

import { expect } from '@playwright/test';

import { TASK_ID } from '../../frontend/src/lib/task/task.fixture';
import { test } from './app';

const REPLAY: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: Date.UTC(2026, 6, 4, 12, 39, 32),
  seek: null,
  playback: 'playing',
  speed: 1,
};

/** Returns a start at a second after 13:04 in local time. */
function startAt(second: number): Topic {
  let unixMilliseconds = new Date(2026, 6, 4, 13, 4, second).getTime();
  return { topic: 'detectedStart', value: { unixMilliseconds } };
}

async function box(locator: Locator) {
  let { x, y, width, height } = (await locator.boundingBox())!;
  return { left: x, top: y, right: x + width, bottom: y + height };
}

/** Expects that two visible elements do not cover each other. */
async function expectApart(first: Locator, second: Locator) {
  await expect(async () => {
    let [a, b] = [await box(first), await box(second)];
    let isApart = a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top;
    expect(isApart, JSON.stringify([a, b])).toBe(true);
  }).toPass();
}

test('accepts and ignores a start on the map', async ({ page, app }) => {
  await app.open('/');
  let bar = page.getByRole('group', { name: 'Start detected' });
  await expect(bar).toBeHidden();
  await app.emit(startAt(27));
  await expect(bar).toContainText('1:04:27 PM');
  // The bar ignores a tap directly after it opens.
  await page.waitForTimeout(600);
  await bar.getByRole('button', { name: 'Ignore' }).click();
  await app.emit({ topic: 'detectedStart', value: null });
  await expect(bar).toBeHidden();

  await app.emit(startAt(40));
  await expect(bar).toContainText('1:04:40 PM');
  await page.waitForTimeout(600);
  await bar.getByRole('button', { name: 'Accept' }).click();
  expect(await app.navigationCommands()).toEqual([
    ['changeTask', TASK_ID, { type: 'ignoreStart' }],
    ['changeTask', TASK_ID, { type: 'acceptStart' }],
  ]);
});

for (let [name, viewport] of [
  ['portrait', { width: 360, height: 780 }],
  ['landscape', { width: 780, height: 360 }],
] as const) {
  test(`covers no other control in ${name}`, async ({ page, app }) => {
    await page.setViewportSize(viewport);
    await app.open('/');
    await app.emitNavigation({ type: 'task' });
    await app.emit(startAt(27));
    let bar = page.getByRole('group', { name: 'Start detected' });
    let menu = page.getByRole('link', { name: 'Main menu' });
    await expectApart(bar, menu);

    // A drag beside the bar moves the map.
    let { top } = await box(bar);
    await page.mouse.move(100, top - 60);
    await page.mouse.down();
    await page.mouse.move(150, top - 90, { steps: 5 });
    await page.mouse.up();
    let position = page.getByRole('button', { name: 'Return to position' });
    await expectApart(bar, position);

    await app.emit({ topic: 'replay', value: REPLAY });
    let replay = page.getByRole('region', { name: 'Replay' });
    for (let control of [replay, position, menu]) await expectApart(bar, control);
    // Without its controls, the replay bar has space for the Return to position control beside it.
    await replay.getByRole('button', { name: 'hide controls' }).click();
    for (let control of [replay, position, menu]) await expectApart(bar, control);
  });
}

test('hides the bar while a sheet is open', async ({ page, app }) => {
  await app.open('/');
  await app.emit(startAt(27));
  let bar = page.getByRole('group', { name: 'Start detected' });
  await expect(bar).toBeVisible();
  await page.locator('.maplibregl-canvas').click({ position: { x: 100, y: 200 } });
  await expect(page.getByRole('region', { name: 'Nearby' })).toBeVisible();
  await expect(bar).toBeHidden();
  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(bar).toBeVisible();
});

test('covers no other control with large text', async ({ page, app }) => {
  await page.setViewportSize({ width: 360, height: 780 });
  await app.open('/');
  await page.evaluate(() => (document.documentElement.style.fontSize = '200%'));
  await app.emitNavigation({ type: 'task' });
  await app.emit(startAt(27));
  let bar = page.getByRole('group', { name: 'Start detected' });
  let menu = page.getByRole('link', { name: 'Main menu' });
  let map = page.locator('.maplibregl-canvas');
  await expectApart(bar, menu);
  expect((await box(bar)).top).toBeGreaterThan((await box(map)).top);

  await map.dragTo(map, {
    sourcePosition: { x: 60, y: 60 },
    targetPosition: { x: 100, y: 80 },
  });
  let position = page.getByRole('button', { name: 'Return to position' });
  await expect(position).toBeVisible();
  for (let control of [position, menu]) {
    for (let button of await bar.getByRole('button').all()) await expectApart(button, control);
    await expectApart(bar, control);
  }
});

test('ignores taps during a seek in a replay', async ({ page, app }) => {
  await app.open('/');
  await app.emit(startAt(27));
  await app.emit({ topic: 'replay', value: { ...REPLAY, seek: { target: 0, percent: 50 } } });
  let accept = page.getByRole('button', { name: 'Accept' });
  await expect(accept).toBeDisabled();
  await app.emit({ topic: 'replay', value: REPLAY });
  await expect(accept).toBeEnabled();
});
