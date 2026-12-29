import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus';
import type { Topic } from '#lib/protocol/generated/Topic';
import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun';

import { expect } from '@playwright/test';

import { engineRunFixture } from '../../frontend/src/lib/engine-run.fixture';
import { localTime } from '../../frontend/src/lib/task/task.fixture';
import { test } from './app';
import { box, expectApart } from './layout';

const START = new Date(2026, 6, 4, 14, 32).getTime();
const RUNNING = engineRunFixture(START, null);
const REPLAY: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: START,
  seek: null,
  playback: 'playing',
  speed: 1,
};

function runs(...value: TrailEngineRun[]): Topic {
  return { topic: 'trailEngineRuns', value };
}

function removed(...value: number[]): Topic {
  return { topic: 'removedEngineRuns', value };
}

test('asks about an engine run, removes it, and asks again after the undo', async ({
  page,
  app,
}) => {
  await page.clock.install();
  await app.open('/');
  let bar = page.getByRole('group', { name: 'Engine run' });
  await app.emit(runs(RUNNING));
  await expect(bar).toContainText('Engine running? since 2:32 PM');
  // The bar ignores a tap directly after it opens.
  await page.clock.runFor(600);
  await bar.getByRole('button', { name: 'No' }).click();
  await app.emit(removed(START));
  await expect(bar).toContainText('Engine run removed');
  await page.clock.runFor(600);
  await bar.getByRole('button', { name: 'Undo' }).click();
  await app.emit(removed());
  await expect(bar).toContainText('Engine running?');
  expect(await app.flightCommands()).toEqual([
    ['setEngineRunRemoved', START, true],
    ['setEngineRunRemoved', START, false],
  ]);
  await page.clock.runFor(600);
  await bar.getByRole('button', { name: 'Yes' }).click();
  await expect(bar).toBeHidden();
});

test('hides the bar while a sheet is open, and its time continues', async ({ page, app }) => {
  await page.clock.install();
  await app.open('/');
  await app.emit(runs(RUNNING));
  let bar = page.getByRole('group', { name: 'Engine run' });
  await expect(bar).toBeVisible();
  let nearby = page.getByRole('region', { name: 'Nearby' });
  for (let isOpenAfter of [true, false]) {
    await page.locator('.maplibregl-canvas').click({ position: { x: 100, y: 200 } });
    await expect(nearby).toBeVisible();
    await expect(bar).toBeHidden();
    await page.clock.runFor(30_000);
    await page.getByRole('button', { name: 'Back to map' }).click();
    await expect(nearby).toBeHidden();
    await expect(bar).toBeVisible({ visible: isOpenAfter });
  }
});

test('does not ask during a replay or about its engine runs after it', async ({ page, app }) => {
  await app.open('/');
  let bar = page.getByRole('group', { name: 'Engine run' });
  await app.emit(runs(RUNNING));
  await expect(bar).toBeVisible();
  await app.emitMode([{ topic: 'replay', value: REPLAY }, runs()]);
  await expect(bar).toBeHidden();
  await app.emit(runs(RUNNING));
  await app.emitMode([{ topic: 'replay', value: null }, runs(RUNNING)]);
  await expect(page.getByRole('region', { name: 'Replay' })).toBeHidden();
  await expect(bar).toBeHidden();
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
    await app.emit(runs(RUNNING));
    await app.emit(runs(engineRunFixture(START, START + 250_000)));

    let bar = page.getByRole('group', { name: 'Engine run' });
    let menu = page.getByRole('link', { name: 'Main menu' });
    await expectApart(bar, menu);

    await page.mouse.move(100, 150);
    await page.mouse.down();
    await page.mouse.move(150, 180, { steps: 5 });
    await page.mouse.up();
    let position = page.getByRole('button', { name: 'Return to position' });
    for (let control of [position, menu]) await expectApart(bar, control);
  });
}

for (let [name, viewport] of [
  ['portrait', { width: 360, height: 780 }],
  ['landscape', { width: 780, height: 360 }],
] as const) {
  test(`shows above the bar for a detected start in ${name}`, async ({ page, app }) => {
    await page.setViewportSize(viewport);
    await app.open('/');
    await app.emitNavigation({ type: 'task' });
    await app.emit(runs(RUNNING));
    await app.emit({ topic: 'detectedStart', value: localTime(13) });
    let bar = page.getByRole('group', { name: 'Engine run' });
    let start = page.getByRole('group', { name: 'Start detected' });
    await expectApart(bar, page.getByRole('link', { name: 'Main menu' }));
    expect((await box(bar)).bottom).toBeLessThan((await box(start)).top);
  });
}
