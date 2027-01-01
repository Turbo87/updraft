import type { Page } from '@playwright/test';
import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments';
import type { TestApp } from './app';

import { expect } from '@playwright/test';

import { glidePerformanceFixture } from '../../frontend/src/lib/glide-performance.fixture';
import { test } from './app';
import { waitForCamera, waitForFrames } from './camera';
import { passTapLock, withPausedClock } from './clock';
import { touchscreen, waitForClicks } from './touch';

const OWNSHIP: GpsInstruments = {
  position: { latitudeDegrees: 50.83, longitudeDegrees: 6.2 },
  trackDegrees: 45,
  groundSpeedMetersPerSecond: null,
  turnRateDegreesPerSecond: null,
  altitudeMeters: 400,
  fixTime: null,
  stale: false,
};

const MOVED_OWNSHIP: GpsInstruments = {
  ...OWNSHIP,
  position: { latitudeDegrees: 50.84, longitudeDegrees: 6.22 },
};

function qnhSheet(page: Page) {
  return page.getByRole('region', { name: 'QNH' });
}

async function openFromMenu(page: Page) {
  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: /^QNH/ }).click();
  await expect(qnhSheet(page)).toBeVisible();
}

function mapCenter(page: Page) {
  return page.evaluate(() => {
    let { lng, lat } = window.__updraftApp!.mapState.map!.getCenter();
    return [lng, lat];
  });
}

/** Reads the screen position of a map coordinate in CSS pixels. */
function screenPoint(
  page: Page,
  { latitudeDegrees, longitudeDegrees }: GpsInstruments['position'],
) {
  return page.evaluate(
    ([longitude, latitude]) => {
      let map = window.__updraftApp!.mapState.map!;
      let point = map.project([longitude, latitude]);
      let canvas = map.getCanvas().getBoundingClientRect();
      return { x: canvas.x + point.x, y: canvas.y + point.y };
    },
    [longitudeDegrees, latitudeDegrees],
  );
}

/** Calculates the middle of the map area that the sheet does not cover, in CSS pixels. */
async function freeMapCenter(page: Page, panel: boolean) {
  let map = await page.locator('.maplibregl-canvas').boundingBox();
  let sheet = await qnhSheet(page).boundingBox();
  if (!map || !sheet) throw new Error('The map or the sheet is not visible');
  let left = panel ? sheet.x + sheet.width : map.x;
  let bottom = panel ? map.y + map.height : Math.min(sheet.y, map.y + map.height);
  return { x: (left + map.x + map.width) / 2, y: (map.y + bottom) / 2 };
}

/** The covered area has whole pixels, so half of its rounding shows in the position. */
function near({ x, y }: { x: number; y: number }) {
  return { x: expect.closeTo(x, 0), y: expect.closeTo(y, 0) };
}

async function openInspection(page: Page) {
  await waitForCamera(page);
  await page.locator('.maplibregl-canvas').click({ position: { x: 100, y: 200 } });
  await expect(page.getByRole('region', { name: 'Nearby' })).toBeVisible();
  return page.url();
}

async function openMapWithOwnship(page: Page, app: TestApp) {
  await app.open('/');
  await app.emitInstruments(OWNSHIP);
  await expect.poll(() => mapCenter(page)).toEqual([6.2, 50.83]);
}

test('changes the QNH over the Flight View', async ({ page, app }) => {
  await app.open('/');
  await app.emit({ topic: 'qnh', value: 1010 });
  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'QNH 1010 hPa' }).click();

  await qnhSheet(page).getByRole('button', { name: 'Increase by 5 hPa' }).click();
  expect(await app.settingsCommands()).toEqual([['setQnh', 1015]]);
  await app.emit({ topic: 'qnh', value: 1015 });

  await qnhSheet(page).getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await page.getByRole('link', { name: 'Main menu' }).click();
  await expect(page.getByRole('link', { name: 'QNH 1015 hPa' })).toBeVisible();
});

test('changes MC and bugs in one sheet over the Flight View', async ({ page, app }) => {
  await app.open('/');
  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'Bugs 0 %' }).click();

  let sheet = page.getByRole('region', { name: 'Performance' });
  await sheet.getByRole('button', { name: 'Increase Bugs by 5 %' }).click();
  await sheet.getByRole('button', { name: 'Increase MC by 0.5 m/s' }).click();
  expect(await app.settingsCommands()).toEqual([
    ['setBugs', 5],
    ['setMacCready', 0.5],
  ]);
  let value = glidePerformanceFixture({ macCready: 0.5, bugs: 5, glideRatio: 41 });
  await app.emit({ topic: 'glidePerformance', value });
  await expect(sheet).toContainText(/L\/D\s*41/);

  await sheet.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await page.getByRole('link', { name: 'Main menu' }).click();
  await expect(page.getByRole('link', { name: 'Bugs 5 %' })).toBeVisible();
  await page.getByRole('link', { name: 'MC 0.5 m/s' }).click();
  await expect(sheet).toBeVisible();
});

test('changes the water in all tanks and in one tank', async ({ page, app }) => {
  await app.open('/performance');
  let sheet = page.getByRole('region', { name: 'Performance' });
  let water = [
    { name: 'Wing', capacityLiters: 150, liters: 100 },
    { name: 'Tail', capacityLiters: 6, liters: 2 },
  ];
  await app.emit({ topic: 'glidePerformance', value: glidePerformanceFixture({ water }) });

  let bar = sheet.getByRole('slider', { name: 'Water' });
  let box = await bar.boundingBox();
  if (!box) throw new Error('The water bar is not visible');
  let y = box.y + box.height / 2;
  await page.mouse.move(box.x + 100, y);
  await page.mouse.down();
  await page.mouse.move(box.x + 95, y);
  await page.mouse.move(box.x - 200, y);
  await page.mouse.up();
  let start = { Wing: 100, Tail: 2 };
  await expect
    .poll(() => app.settingsCommands())
    .toEqual([['setWater', expect.any(Number), start]]);

  await sheet.getByRole('button', { name: 'Each tank' }).click();
  await sheet.getByRole('button', { name: 'Increase Tail by 0.5 L' }).click();
  expect((await app.settingsCommands()).at(-1)).toEqual(['setTankWater', 'Tail', 2.5]);
});

test.describe('history', () => {
  for (let [way, leave] of [
    ['Close', (page: Page) => page.getByRole('button', { name: 'Back to map' }).click()],
    ['Back', (page: Page) => page.goBack()],
  ] as const) {
    test(`${way} returns to the Flight View without the Main Menu`, async ({ page, app }) => {
      await app.open('/');
      await openFromMenu(page);

      await leave(page);
      await expect(page).toHaveURL((url) => url.pathname === '/');
      await expect(qnhSheet(page)).not.toBeAttached();

      // The map entry is the first entry, so Back leaves the application.
      await page.goBack();
      await expect(page).toHaveURL('about:blank');
    });

    test(`${way} returns to the map inspection`, async ({ page, app }) => {
      await app.open('/');
      let inspection = await openInspection(page);
      await openFromMenu(page);

      await leave(page);
      await expect(page).toHaveURL(inspection);
      await expect(page.getByRole('region', { name: 'Nearby' })).toBeVisible();

      await page.goBack();
      await expect(page).toHaveURL((url) => url.pathname === '/');
    });

    test(`${way} returns to the Flight View after a visit to the settings`, async ({
      page,
      app,
    }) => {
      await app.open('/');
      await page.getByRole('link', { name: 'Main menu' }).click();
      await page.getByRole('link', { name: 'Settings' }).click();
      await page.getByRole('link', { name: 'Back to main menu' }).click();
      await page.getByRole('link', { name: /^QNH/ }).click();
      await expect(qnhSheet(page)).toBeVisible();

      await leave(page);
      await expect(page).toHaveURL((url) => url.pathname === '/');
    });
  }

  test('returns to the map inspection after Back from the settings', async ({ page, app }) => {
    await app.open('/');
    let inspection = await openInspection(page);
    await page.getByRole('link', { name: 'Main menu' }).click();
    await page.getByRole('link', { name: 'Settings' }).click();
    await expect(page).toHaveURL('/settings');
    await page.goBack();
    await page.getByRole('link', { name: /^QNH/ }).click();

    await qnhSheet(page).getByRole('button', { name: 'Back to map' }).click();
    await expect(page).toHaveURL(inspection);
  });

  test('returns to the map inspection after the arrow from the settings', async ({ page, app }) => {
    await app.open('/');
    let inspection = await openInspection(page);
    await page.getByRole('link', { name: 'Main menu' }).click();
    await page.getByRole('link', { name: 'Settings' }).click();
    await page.getByRole('link', { name: 'Back to main menu' }).click();
    await page.getByRole('link', { name: /^QNH/ }).click();

    await qnhSheet(page).getByRole('button', { name: 'Back to map' }).click();
    await expect(page).toHaveURL(inspection);
  });

  test('replaces a direct URL with the map on close', async ({ page, app }) => {
    await app.open('/qnh');
    await qnhSheet(page).getByRole('button', { name: 'Back to map' }).click();
    await expect(page).toHaveURL((url) => url.pathname === '/');

    await page.goBack();
    await expect(page).toHaveURL('about:blank');
  });
});

test.describe('map input', () => {
  test.use({ hasTouch: true, viewport: { width: 360, height: 780 } });

  test('closes on a tap on the map without an inspection', async ({ page, app }) => {
    await page.clock.install();
    await app.open('/');
    await page.getByRole('link', { name: 'Main menu' }).click();
    // The second tap of a double tap does not close the sheet.
    await withPausedClock(page, async () => {
      await page.getByRole('link', { name: /^QNH/ }).click();
      // SvelteKit opens the page of a link after the next frame, or after 100 ms at the latest.
      await page.clock.runFor(100);
      await expect(qnhSheet(page)).toBeVisible();
      await waitForClicks(page, 1, () => page.touchscreen.tap(100, 200));
    });
    await waitForFrames(page);
    await expect(qnhSheet(page)).toBeVisible();
    await passTapLock(page);
    await page.touchscreen.tap(100, 200);
    await expect(page).toHaveURL((url) => url.pathname === '/');
    await expect(qnhSheet(page)).not.toBeAttached();
  });

  test('ignores drags and zooms on the map', async ({ page, app }) => {
    await app.open('/');
    await openFromMenu(page);
    await waitForCamera(page);
    let center = await mapCenter(page);
    let zoom = await page.evaluate(() => window.__updraftApp!.mapState.map!.getZoom());

    let touch = await touchscreen(page);
    let finger = (x: number) => ({ x, y: 200 });
    await touch('touchStart', finger(100));
    for (let step = 1; step <= 5; step++) await touch('touchMove', finger(100 + 20 * step));
    await touch('touchEnd');

    await touch('touchStart', finger(150), finger(200));
    for (let step = 1; step <= 5; step++) {
      await touch('touchMove', finger(150 - 20 * step), finger(200 + 20 * step));
    }
    await touch('touchEnd');
    await page.mouse.move(100, 200);
    await page.mouse.wheel(0, -300);

    await waitForCamera(page);
    expect(await mapCenter(page)).toEqual(center);
    expect(await page.evaluate(() => window.__updraftApp!.mapState.map!.getZoom())).toBe(zoom);
    expect(await page.evaluate(() => window.visualViewport!.scale)).toBe(1);
    await expect(qnhSheet(page)).toBeVisible();
  });
});

test.describe('camera', () => {
  for (let { name, panel, ...viewport } of [
    { name: 'phone in portrait', width: 360, height: 780, panel: false },
    { name: 'phone in landscape', width: 780, height: 360, panel: true },
    { name: 'tablet in landscape', width: 1280, height: 800, panel: false },
  ]) {
    test(`keeps the ownship in the middle of the free map area on a ${name}`, async ({
      page,
      app,
    }) => {
      await page.setViewportSize(viewport);
      await openMapWithOwnship(page, app);
      let start = await screenPoint(page, OWNSHIP.position);
      await openFromMenu(page);

      let center = await freeMapCenter(page, panel);
      expect(center).not.toEqual(near(start));
      await expect.poll(() => screenPoint(page, OWNSHIP.position)).toEqual(near(center));
      await app.emitInstruments(MOVED_OWNSHIP);
      await expect.poll(() => screenPoint(page, MOVED_OWNSHIP.position)).toEqual(near(center));

      await page.getByRole('button', { name: 'Back to map' }).click();
      await expect.poll(() => screenPoint(page, MOVED_OWNSHIP.position)).toEqual(near(start));
    });
  }

  test('keeps the ownship in the middle after a rotation of the device', async ({ page, app }) => {
    await page.setViewportSize({ width: 360, height: 780 });
    await openMapWithOwnship(page, app);
    await openFromMenu(page);
    await page.setViewportSize({ width: 780, height: 360 });
    await expect
      .poll(async () => {
        let { x, y } = await screenPoint(page, OWNSHIP.position);
        let center = await freeMapCenter(page, true);
        return { x: x - center.x, y: y - center.y };
      })
      .toEqual(near({ x: 0, y: 0 }));
  });

  test('does not move a map that does not follow the ownship', async ({ page, app }) => {
    await page.setViewportSize({ width: 780, height: 360 });
    await openMapWithOwnship(page, app);
    await page.mouse.move(400, 150);
    await page.mouse.down();
    await page.mouse.move(300, 200, { steps: 5 });
    await page.mouse.up();
    await expect(page.getByRole('button', { name: 'Return to position' })).toBeVisible();
    await waitForCamera(page);
    let dragged = await screenPoint(page, OWNSHIP.position);

    await openFromMenu(page);
    await waitForCamera(page);
    expect(await screenPoint(page, OWNSHIP.position)).toEqual(near(dragged));

    await page.getByRole('button', { name: 'Back to map' }).click();
    await expect(page).toHaveURL((url) => url.pathname === '/');
    await waitForCamera(page);
    expect(await screenPoint(page, OWNSHIP.position)).toEqual(near(dragged));
    await expect(page.getByRole('button', { name: 'Return to position' })).toBeVisible();
  });

  test('leaves no padding behind when a drag stops the camera after the close', async ({
    page,
    app,
  }) => {
    await page.setViewportSize({ width: 780, height: 360 });
    await openMapWithOwnship(page, app);
    await openFromMenu(page);
    await waitForCamera(page);
    await page.mouse.move(600, 150);
    await page.evaluate(() => history.back());
    await page.waitForFunction(() => window.__updraftApp!.mapState.map!.isMoving());
    await page.mouse.down();
    await page.mouse.move(500, 200, { steps: 5 });
    await page.mouse.up();
    await waitForCamera(page);
    expect(await page.evaluate(() => window.__updraftApp!.mapState.map!.getPadding())).toEqual({
      top: 0,
      right: 0,
      bottom: 0,
      left: 0,
    });
  });

  test('follows the ownship over an open map inspection', async ({ page, app }) => {
    await page.setViewportSize({ width: 360, height: 780 });
    await openMapWithOwnship(page, app);
    await openInspection(page);
    await waitForCamera(page);
    let selected = await mapCenter(page);

    await openFromMenu(page);
    await expect.poll(() => mapCenter(page)).toEqual([6.2, 50.83]);

    await page.getByRole('button', { name: 'Back to map' }).click();
    await expect(page.getByRole('region', { name: 'Nearby' })).toBeVisible();
    await waitForCamera(page);
    for (let [axis, value] of (await mapCenter(page)).entries()) {
      expect(value).toBeCloseTo(selected[axis], 5);
    }
    await page.getByRole('button', { name: 'Back to map' }).click();
    await expect.poll(() => mapCenter(page)).toEqual([6.2, 50.83]);
  });
});
