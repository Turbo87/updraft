import type { Page } from '@playwright/test';
import type { WeatherTile } from '#lib/client/index';
import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments';

import { expect } from '@playwright/test';

import { test } from './app';

const OWNSHIP: GpsInstruments = {
  position: { latitudeDegrees: 50.83, longitudeDegrees: 6.2 },
  trackDegrees: 45,
  groundSpeedMetersPerSecond: null,
  turnRateDegreesPerSecond: null,
  altitudeMeters: 400,
  fixTime: null,
  stale: false,
};

/** The tile that contains the ownship. */
const TILES: WeatherTile[] = [{ x: 66, y: 42, bounds: [5.625, 50.736, 8.4375, 52.483] }];

/** A white pixel. */
const IMAGE = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8/5+hHgAHggJ/PchI7wAAAABJRU5ErkJggg==',
  'base64',
);

function camera(page: Page) {
  return page.evaluate(() => {
    let { map, followMode } = window.__updraftApp!.mapState;
    let { lng, lat } = map!.getCenter();
    return { center: [lng, lat], zoom: map!.getZoom(), followMode };
  });
}

async function openFromMenu(page: Page) {
  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'Weather' }).click();
  await expect(page.getByRole('button', { name: 'Close weather' })).toBeVisible();
}

test('shows the satellite image and restores the flight map', async ({ page, app }) => {
  let requests: string[] = [];
  await page.route('**/satellite/**', (route) => {
    requests.push(new URL(route.request().url()).pathname);
    return route.fulfill({ contentType: 'image/png', body: IMAGE });
  });
  await app.open('/');
  await app.emitInstruments(OWNSHIP);
  await expect.poll(async () => (await camera(page)).center).toEqual([6.2, 50.83]);
  let before = await camera(page);
  let infoboxes = page.getByText('AGL', { exact: true });
  await expect(infoboxes).toBeVisible();

  await openFromMenu(page);
  await expect(page.getByRole('status')).toHaveText('Loading');
  await expect(infoboxes).toBeHidden();
  await expect.poll(() => camera(page)).toEqual({ ...before, zoom: 6 });
  let viewport = () => page.evaluate(() => window.__updraftFake!.weatherLayers.satellite.viewport);
  await expect.poll(viewport).not.toBeNull();

  let unixMilliseconds = Date.now() - 20 * 60_000;
  await page.evaluate(
    ({ unixMilliseconds, tiles }) =>
      window.__updraftFake!.weatherLayers.satellite.emit({
        image: { unixMilliseconds, tiles },
        pastImages: [{ unixMilliseconds: unixMilliseconds - 600_000, tiles, gaps: null }],
        problem: null,
      }),
    { unixMilliseconds, tiles: TILES },
  );
  await expect(page.getByRole('status')).toContainText(/\d\d:\d\d UTC/);
  await expect.poll(() => requests).toContain(`/satellite/${unixMilliseconds}/66/42`);
  let layers = () => page.evaluate(() => window.__updraftApp!.mapState.map!.getLayersOrder());
  await expect.poll(layers).toContain(`satellite-${unixMilliseconds}-66-42`);

  let past = unixMilliseconds - 600_000;
  let pastTime = `${new Date(past).toISOString().slice(11, 16)} UTC`;
  let slider = page.getByRole('slider', { name: 'Time of the satellite image' });
  await slider.fill('0');
  await expect(page.getByRole('status')).toContainText(pastTime);
  let selected = () => page.evaluate(() => window.__updraftFake!.weatherLayers.satellite.selected);
  await expect.poll(selected).toBe(past);
  await expect.poll(layers).toContain(`satellite-${past}-66-42`);
  await expect.poll(layers).not.toContain(`satellite-${unixMilliseconds}-66-42`);

  await page.getByRole('button', { name: 'Close weather' }).click();
  await expect(infoboxes).toBeVisible();
  await expect.poll(() => camera(page)).toEqual(before);
  await expect.poll(viewport).toBeNull();
  await expect.poll(layers).not.toContain(`satellite-${past}-66-42`);

  await openFromMenu(page);
  await expect(slider).toHaveValue('1');
});

test('restores a map that does not follow the ownship', async ({ page, app }) => {
  await app.open('/');
  await app.emitInstruments(OWNSHIP);
  await expect.poll(async () => (await camera(page)).center).toEqual([6.2, 50.83]);
  await page.mouse.move(200, 200);
  await page.mouse.down();
  await page.mouse.move(250, 260, { steps: 5 });
  await page.mouse.up();
  await page.waitForFunction(() => !window.__updraftApp!.mapState.map!.isMoving());
  let before = await camera(page);
  expect(before.followMode).toBe(false);

  await openFromMenu(page);
  await expect.poll(async () => (await camera(page)).center).toEqual([6.2, 50.83]);
  await page.goBack();

  await expect.poll(() => camera(page)).toEqual(before);
});
