import type { Page } from '@playwright/test';
import type { FeatureCollection, Point } from 'geojson';
import type { GeoJSONSource } from 'maplibre-gl';
import type { WeatherLayer, WeatherTile } from '#lib/client/index';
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

/** The satellite tile that contains the ownship. */
const TILES: WeatherTile[] = [{ zoom: 7, x: 66, y: 42 }];

/** The block of the radar file that contains the ownship. */
const BLOCKS: WeatherTile[] = [{ zoom: 0, x: 3, y: 5 }];

/** A white pixel. */
const IMAGE = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8/5+hHgAHggJ/PchI7wAAAABJRU5ErkJggg==',
  'base64',
);

function camera(page: Page) {
  return page.evaluate(() => {
    let { map, followMode } = window.__updraftApp!.mapState;
    let { lng, lat } = map!.getCenter();
    return { center: [lng, lat], zoom: map!.getZoom(), pitch: map!.getPitch(), followMode };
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

  let unixMilliseconds = Math.floor(Date.now() / 600_000) * 600_000 - 600_000;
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
  await expect.poll(() => requests).toContain(`/satellite/${unixMilliseconds}/7/66/42`);
  let layers = () => page.evaluate(() => window.__updraftApp!.mapState.map!.getLayersOrder());
  await expect.poll(layers).toContain(`satellite-${unixMilliseconds}-7-66-42`);

  let past = unixMilliseconds - 600_000;
  let pastTime = `${new Date(past).toISOString().slice(11, 16)} UTC`;
  let slider = page.getByRole('slider', { name: 'Time of the images' });
  await slider.fill('0');
  await expect(page.getByRole('status')).toContainText(pastTime);
  let selected = () => page.evaluate(() => window.__updraftFake!.weatherLayers.satellite.selected);
  await expect.poll(selected).toBe(past);
  await expect.poll(layers).toContain(`satellite-${past}-7-66-42`);
  await expect.poll(layers).not.toContain(`satellite-${unixMilliseconds}-7-66-42`);

  await page.getByRole('button', { name: 'Close weather' }).click();
  await expect(infoboxes).toBeVisible();
  await expect.poll(() => camera(page)).toEqual(before);
  await expect.poll(viewport).toBeNull();
  await expect.poll(layers).not.toContain(`satellite-${past}-7-66-42`);

  await openFromMenu(page);
  await expect(slider).toHaveValue('1');
});

test('shows rain above the satellite image and turns the layers off', async ({ page, app }) => {
  // Shortly after midnight UTC, the times also have a date.
  let now = Date.UTC(2026, 0, 2, 12);
  await page.clock.setFixedTime(now);
  let image = { contentType: 'image/png', body: IMAGE };
  await page.route('**/satellite/**', (route) => route.fulfill(image));
  await page.route('**/rain/**', (route) => route.fulfill(image));
  await app.open('/');
  await app.emitInstruments(OWNSHIP);
  await openFromMenu(page);

  let newest = now - 20 * 60_000;
  let rainTime = newest + 5 * 60_000;
  function emit(layer: WeatherLayer, unixMilliseconds: number, past: number[]) {
    let tiles = layer === 'rain' ? BLOCKS : TILES;
    let pastImages = past.map((unixMilliseconds) => ({ unixMilliseconds, tiles, gaps: null }));
    let status = { image: { unixMilliseconds, tiles }, pastImages, problem: null };
    return page.evaluate(
      ({ layer, status }) => window.__updraftFake!.weatherLayers[layer].emit(status),
      { layer, status },
    );
  }
  await emit('rain', rainTime, [newest - 600_000, newest]);
  await emit('satellite', newest, [newest - 600_000]);

  let weatherLayers = () =>
    page.evaluate(() => {
      let layers = window.__updraftApp!.mapState.map!.getLayersOrder();
      return layers.filter((id) => /^(satellite|rain)-\d/.test(id));
    });
  let status = page.getByRole('status');
  await expect(status).toContainText(/Satellite \d\d:\d\d UTC\s*Rain \d\d:\d\d UTC/);
  await expect
    .poll(weatherLayers)
    .toEqual([`satellite-${newest}-7-66-42`, `rain-${rainTime}-${BLOCKS.length}`]);

  // Both layers have this time.
  let slider = page.getByRole('slider');
  await slider.fill('1');
  await expect(status).toHaveText(/^\s*\d\d:\d\d UTC\s*$/);
  await slider.fill('0');
  let past = newest - 600_000;
  await expect
    .poll(weatherLayers)
    .toEqual([`satellite-${past}-7-66-42`, `rain-${past}-${BLOCKS.length}`]);

  let fake = () =>
    page.evaluate(() => {
      let { viewport, selected } = window.__updraftFake!.weatherLayers.rain;
      return { open: viewport !== null, selected };
    });
  await expect.poll(fake).toEqual({ open: true, selected: past });
  let button = page.getByRole('button', { name: 'Rain' });
  await button.click();
  await expect.poll(fake).toEqual({ open: false, selected: null });
  await expect.poll(weatherLayers).toEqual([`satellite-${past}-7-66-42`]);

  await page.getByRole('button', { name: 'Close weather' }).click();
  await openFromMenu(page);
  await expect(button).toHaveAttribute('aria-pressed', 'false');
  await button.click();
  await expect.poll(fake).toEqual({ open: true, selected: null });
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
  await page.evaluate(() => window.__updraftApp!.mapState.map!.setPitch(50));
  let before = await camera(page);
  expect(before).toMatchObject({ followMode: false, pitch: 50 });

  await openFromMenu(page);
  await expect
    .poll(() => camera(page))
    .toMatchObject({ center: [6.2, 50.83], pitch: 0, followMode: true });
  await page.evaluate(() => window.__updraftApp!.mapState.map!.setPitch(30));
  expect((await camera(page)).pitch).toBe(0);
  await page.goBack();

  await expect.poll(() => camera(page)).toEqual(before);
});

test('opens at zoom 6 and restores a map that is zoomed out farther', async ({ page, app }) => {
  await app.open('/');
  await app.emitInstruments(OWNSHIP);
  await expect.poll(async () => (await camera(page)).center).toEqual([6.2, 50.83]);
  function setZoom(zoom: number) {
    return page.evaluate((zoom) => window.__updraftApp!.mapState.map!.setZoom(zoom), zoom);
  }
  await setZoom(4.5);
  let before = await camera(page);
  expect(before.zoom).toBe(4.5);

  await openFromMenu(page);
  await expect.poll(async () => (await camera(page)).zoom).toBe(6);
  await setZoom(4);
  expect((await camera(page)).zoom).toBe(4);
  let viewport = () => page.evaluate(() => window.__updraftFake!.weatherLayers.satellite.viewport);
  await expect.poll(async () => (await viewport())?.zoom).toBe(4);

  await page.getByRole('button', { name: 'Close weather' }).click();
  await expect.poll(() => camera(page)).toEqual(before);
});

test('keeps the labels of the distance circles beside the controls', async ({ page, app }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  let image = { contentType: 'image/png', body: IMAGE };
  await page.route('**/satellite/**', (route) => route.fulfill(image));
  await app.open('/');
  await app.emitInstruments(OWNSHIP);
  await openFromMenu(page);

  function setZoom(zoom: number) {
    return page.evaluate((zoom) => window.__updraftApp!.mapState.map!.setZoom(zoom), zoom);
  }

  /** Returns the text of each label, and whether a control is at its center. */
  function labels() {
    return page.evaluate(async () => {
      let map = window.__updraftApp!.mapState.map!;
      let data = await map.getSource<GeoJSONSource>('distance-circle-labels')!.getData();
      let { features } = data as FeatureCollection<Point, { text: string }>;
      return features.map(({ geometry, properties }) => {
        let { x, y } = map.project(geometry.coordinates as [number, number]);
        let controls = [...document.querySelectorAll('[role=status], :has(> input), button')];
        let covered = controls.some((control) => {
          let { left, top, right, bottom } = control.getBoundingClientRect();
          return x > left && x < right && y > top && y < bottom;
        });
        return { text: properties.text, covered };
      });
    });
  }

  let visible = ['100 km', '200 km', '500 km'].map((text) => ({ text, covered: false }));
  // Only a small part of the largest circle is visible, and the slider then covers its left end.
  await setZoom(5.4);
  await expect.poll(labels).toEqual(visible);
  await page.evaluate((tiles) => {
    let unixMilliseconds = Math.floor(Date.now() / 600_000) * 600_000;
    let pastImages = [{ unixMilliseconds: unixMilliseconds - 600_000, tiles, gaps: null }];
    let status = { image: { unixMilliseconds, tiles }, pastImages, problem: null };
    window.__updraftFake!.weatherLayers.satellite.emit(status);
  }, TILES);
  await expect(page.getByRole('slider')).toBeVisible();
  await expect.poll(labels).toEqual(visible);

  // The top of the largest circle is behind the time.
  await setZoom(5.2);
  await expect.poll(labels).toEqual(visible);
});
