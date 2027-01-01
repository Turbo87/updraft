import type { PublishedWaterDump } from '#lib/protocol/generated/PublishedWaterDump';

import { expect } from '@playwright/test';

import { glidePerformanceFixture } from '../../frontend/src/lib/glide-performance.fixture';
import { test } from './app';

function glidePerformance(dump: PublishedWaterDump) {
  let water = [{ name: 'Wing', capacityLiters: 190, liters: 100 }];
  return { topic: 'glidePerformance', value: glidePerformanceFixture({ water, dump }) } as const;
}

test('starts a dump in the sheet and stops it on the map', async ({ page, app }) => {
  await page.setViewportSize({ width: 360, height: 780 });
  await app.open('/');
  await app.emit(glidePerformance({ running: false, remainingSeconds: 95 }));
  let stop = page.getByRole('button', { name: /Stop/ });

  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: /^Water/ }).click();
  await page.getByRole('button', { name: 'Dump 1:35' }).click();
  expect(await app.settingsCommands()).toEqual([['setWaterDump', true]]);
  await app.emit(glidePerformance({ running: true, remainingSeconds: 94 }));
  await expect(stop).toHaveAccessibleName('Stop 1:34');

  await page.getByRole('button', { name: 'Back to map' }).click();
  let dump = page.getByRole('link', { name: 'Performance: 100 L, 1:34 min' });
  await dump.click();
  await expect(stop).toHaveAccessibleName('Stop 1:34');
  await page.goBack();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await dump.click();
  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(stop).toHaveAccessibleName('Stop');

  // The control and the button beside it do not overlap.
  await page.mouse.move(100, 300);
  await page.mouse.down();
  await page.mouse.move(150, 350, { steps: 5 });
  await page.mouse.up();
  let returnToPosition = await page
    .getByRole('button', { name: 'Return to position' })
    .boundingBox();
  let control = await stop.boundingBox();
  expect(control!.x + control!.width).toBeLessThan(returnToPosition!.x);

  await stop.click();
  expect(await app.settingsCommands()).toEqual([
    ['setWaterDump', true],
    ['setWaterDump', false],
  ]);
  await app.emit(glidePerformance({ running: false, remainingSeconds: 94 }));
  await expect(stop).toBeHidden();
});

test('hides the dump on the map while a map inspection is open', async ({ page, app }) => {
  await app.open('/');
  await app.emit(glidePerformance({ running: true, remainingSeconds: 94 }));
  let stop = page.getByRole('button', { name: /Stop/ });
  await expect(stop).toBeVisible();
  await page.locator('.maplibregl-canvas').click({ position: { x: 100, y: 200 } });
  await expect(page.getByRole('region', { name: 'Nearby' })).toBeVisible();
  await expect(stop).toBeHidden();
  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(stop).toBeVisible();
});

test('covers the dump on the map with the Main Menu', async ({ page, app }) => {
  await app.open('/');
  await app.emit(glidePerformance({ running: true, remainingSeconds: 94 }));
  let { x, y, width, height } = (await page.getByRole('button', { name: 'Stop' }).boundingBox())!;
  await page.getByRole('link', { name: 'Main menu' }).click();
  await expect(page.getByRole('link', { name: /^Water/ })).toBeVisible();
  let covered = await page.evaluate(
    ([x, y]) => !document.elementFromPoint(x, y)!.closest('.flight-view'),
    [x + width / 2, y + height / 2],
  );
  expect(covered).toBe(true);
});

test('stops audio while water and Return to position remain available', async ({ page, app }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await app.open('/');
  await app.emit(glidePerformance({ running: true, remainingSeconds: 94 }));
  await page.evaluate(() => {
    window.__updraftFake!.emitDebugRecordingStatus({
      activeFile: 'recording.pcapng.gz',
      lastError: null,
      audio: {
        mode: 'on',
        state: 'recording',
        frames: 728 * 48_000,
        bytes: 48_000_000,
        low: false,
      },
    });
  });
  await page.mouse.move(100, 300);
  await page.mouse.down();
  await page.mouse.move(150, 350, { steps: 5 });
  await page.mouse.up();
  let position = page.getByRole('button', { name: 'Return to position' });
  let audio = page.getByRole('button', { name: 'Recording audio' });
  await audio.click();
  await expect(page.getByRole('region', { name: 'Recording audio' })).toBeVisible();
  await page.goBack();
  await expect(audio).toBeVisible();
  await audio.click();
  let water = page.getByRole('button', { name: 'Stop', exact: true });
  await position.click({ trial: true });
  await water.click({ trial: true });
  await page.getByRole('button', { name: 'Stop audio' }).click();
  await expect(page.getByText('Audio stopped.', { exact: false })).toBeVisible();
  await expect(water).toBeVisible();
  expect(await app.settingsCommands()).toEqual([]);
});

test('shows the complete dump button in the performance sheet of a small phone in landscape', async ({
  page,
  app,
}) => {
  await page.setViewportSize({ width: 780, height: 360 });
  await app.open('/performance');
  await page.locator('html').evaluate((root) => {
    for (let [edge, inset] of Object.entries({ top: 24, bottom: 20, left: 32 }))
      root.style.setProperty(`--safe-area-${edge}`, `${inset}px`);
  });
  await app.emit(glidePerformance({ running: true, remainingSeconds: 94 }));
  let sheet = page.getByRole('region', { name: 'Performance' });
  await expect(sheet.getByRole('button', { name: 'Stop' })).toBeInViewport({ ratio: 1 });
});
