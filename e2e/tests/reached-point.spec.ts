import type { Topic } from '#lib/protocol/generated/Topic';

import { expect } from '@playwright/test';

import {
  localTime,
  publishedTaskFixture,
  taskTimingFixture,
  taskValuesFixture,
} from '../../frontend/src/lib/task/task.fixture';
import { test } from './app';
import { box, expectApart } from './layout';

const TARGET = { type: 'mapPosition', latitudeDegrees: 51, longitudeDegrees: 7 } as const;
const REPLAY: Topic = {
  topic: 'replay',
  value: {
    fileName: 'Flight.igc',
    unixMilliseconds: Date.UTC(2026, 6, 4, 12, 39, 32),
    seek: null,
    playback: 'playing',
    speed: 1,
  },
};
const START: Topic = { topic: 'detectedStart', value: localTime(13) };

/** Returns a task with 12 points. The glider reached the first `count` ones. */
function reached(count: number): Topic {
  let ids = Array.from({ length: 12 }, (_, id) => id);
  let points = ids.map((id) => ({ id, target: TARGET }));
  let times = ids.map((id) => (id < count ? localTime(16, 9 + id) : null));
  return { topic: 'task', value: publishedTaskFixture({ points, progress: { reached: times } }) };
}

test('tells when the glider reaches a turnpoint and the finish', async ({ page, app }) => {
  await page.clock.install();
  await app.open('/');
  await app.emit(reached(10));
  await app.emit(reached(11));
  let message = page.getByText('Turnpoint 10 reached');
  await expect(message).toBeVisible();
  let timing = taskTimingFixture({ elapsedSeconds: 14_016, speedMetersPerSecond: 27.2 });
  let value = taskValuesFixture({ timing, belowMinimumFinishHeightMeters: 30 });
  await app.emit({ topic: 'taskValues', value });
  await app.emit(reached(12));
  await expect(message).toBeHidden();
  let finish = page.getByText('Finish 4:20 PM · 98 km/h');
  await expect(finish).toBeVisible();
  await expect(finish).toContainText('30 m too low');
  await page.clock.runFor(10_000);
  await expect(finish).toBeHidden();
});

test('hides the message while a sheet is open, and its time continues', async ({ page, app }) => {
  await page.clock.install();
  await app.open('/');
  await app.emit(reached(10));
  await app.emit(reached(11));
  let message = page.getByText('Turnpoint 10 reached');
  await expect(message).toBeVisible();
  await page.locator('.maplibregl-canvas').click({ position: { x: 100, y: 200 } });
  await expect(page.getByRole('region', { name: 'Nearby' })).toBeVisible();
  await expect(message).toBeHidden();
  await page.clock.runFor(10_000);
  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(page.getByRole('region', { name: 'Nearby' })).toBeHidden();
  await expect(message).toBeHidden();
});

for (let [name, viewport, fontSize] of [
  ['portrait', { width: 360, height: 780 }, '100%'],
  ['landscape', { width: 780, height: 360 }, '100%'],
  ['portrait with large text', { width: 360, height: 780 }, '200%'],
] as const) {
  test(`covers no other control in ${name}`, async ({ page, app }) => {
    await page.setViewportSize(viewport);
    await app.open('/');
    await page.evaluate((size) => (document.documentElement.style.fontSize = size), fontSize);
    await app.emitNavigation({ type: 'task' });
    await app.emit(REPLAY);
    await app.emit(START);
    await app.emit(reached(10));
    await app.emit(reached(11));

    let message = page.getByText('Turnpoint 10 reached');
    let bar = page.getByRole('group', { name: 'Start detected' });
    let menu = page.getByRole('link', { name: 'Main menu' });
    let replay = page.getByRole('region', { name: 'Replay' });
    for (let control of [bar, menu, replay]) await expectApart(message, control);
    expect((await box(message)).bottom).toBeLessThan((await box(bar)).top);

    await app.emit({ topic: 'detectedStart', value: null });
    await page.mouse.move(100, 150);
    await page.mouse.down();
    await page.mouse.move(150, 180, { steps: 5 });
    await page.mouse.up();
    let position = page.getByRole('button', { name: 'Return to position' });
    for (let control of [position, menu, replay]) await expectApart(message, control);
  });
}
