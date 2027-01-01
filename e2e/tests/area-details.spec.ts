import type { Page } from '@playwright/test';
import type { GeoJSONSource } from 'maplibre-gl';
import type { LatLon } from '#lib/protocol/generated/LatLon';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask';
import type { TaskValues } from '#lib/protocol/generated/TaskValues';
import type { TestApp } from './app';

import { expect } from '@playwright/test';

import {
  localTime,
  publishedTaskFixture,
  TASK_ID,
  taskTimingFixture,
  taskValuesFixture,
} from '../../frontend/src/lib/task/task.fixture';
import { AAT_RULES, AAT_ZONES } from '../../frontend/src/lib/task/zones.fixture';
import { targetNavigation, test } from './app';
import { waitForCamera, waitForFrames } from './camera';
import { passTapLock, withPausedClock } from './clock';
import { LIFT, touchscreen } from './touch';

const CENTERS = [50.8, 51.2, 51.6, 50.8].map((latitude) => at(latitude, 6.2));
const POINTS = ['Alpha', 'Bravo', 'Charlie', 'Alpha'].map((name, id) => ({
  id,
  target: { type: 'waypoint' as const, name, ...CENTERS[id], elevationMeters: 190 },
}));
/** The places of the route in flight. The targets are not at the centers. */
const ROUTE = [CENTERS[0], at(51.25, 6.3), at(51.65, 6.1), CENTERS[3]];

function at(latitudeDegrees: number, longitudeDegrees: number): LatLon {
  return { latitudeDegrees, longitudeDegrees };
}

/** Returns an AAT with two areas of 20 km. `target` is the index of the next point. */
function taskTo(target: number | null, values: Partial<PublishedTask> = {}): PublishedTask {
  let reached = POINTS.map((_, index) => (index < (target ?? 4) ? localTime(13, index) : null));
  return publishedTaskFixture({
    points: POINTS,
    rules: AAT_RULES,
    zones: AAT_ZONES,
    target,
    progress: { reached },
    ...values,
  });
}

/** Publishes an AAT with 1:30 left and 100 km to fly. */
async function emitTask(app: TestApp, target: number | null = 1, values: Partial<TaskValues> = {}) {
  await app.emit({ topic: 'task', value: taskTo(target) });
  await emitValues(app, values);
}

async function emitValues(app: TestApp, values: Partial<TaskValues> = {}) {
  let value = taskValuesFixture({
    route: ROUTE,
    distanceMeters: 180_000,
    remainingDistance: { meters: 100_000, stale: false },
    lastStart: localTime(13),
    timing: taskTimingFixture({ elapsedSeconds: 5_400 }),
    ...values,
  });
  await app.emit({ topic: 'taskValues', value });
}

/** Publishes the place to which the task navigation goes. */
async function emitNextTarget(app: TestApp, position: LatLon) {
  let navigation = { ...targetNavigation({ type: 'task' }), position };
  await app.emit({ topic: 'navigation', value: navigation });
}

/** Opens the results at a place in the first area, and then its details. */
async function openFirstArea(page: Page, app: TestApp) {
  await app.open('/nearby/51.15/6.2');
  await app.emitNavigation({ type: 'task' });
  await emitTask(app);
  await list(page).getByRole('link', { name: 'Bravo' }).click();
  await expect(area(page, 1)).toBeVisible();
  await waitForCamera(page);
  // The buttons and the map ignore a tap directly after the details open.
  await passTapLock(page);
}

function list(page: Page) {
  return page.getByRole('region', { name: 'Nearby' });
}

function area(page: Page, number: number) {
  return page.getByRole('region', { name: `Area ${number}`, exact: true });
}

async function readCamera(page: Page) {
  await waitForCamera(page);
  return page.evaluate(() => {
    let map = window.__updraftApp!.mapState.map!;
    let { lat: latitude, lng: longitude } = map.getCenter();
    return { latitude, longitude, zoom: map.getZoom() };
  });
}

/** Returns the places of these positions on the screen. */
function screenPlaces(page: Page, positions: LatLon[]) {
  return page.evaluate((positions) => {
    let map = window.__updraftApp!.mapState.map!;
    let { left, top } = map.getCanvas().getBoundingClientRect();
    return positions.map(({ latitudeDegrees, longitudeDegrees }) => {
      let { x, y } = map.project([longitudeDegrees, latitudeDegrees]);
      return { x: x + left, y: y + top };
    });
  }, positions);
}

/**
 * Taps the map when its next movement starts.
 *
 * The page sends the events itself. A tap from Playwright can arrive after the end of the movement.
 */
function tapWhenMapMoves(page: Page, { x, y }: { x: number; y: number }) {
  return page.evaluate(
    async ([x, y]) => {
      let map = window.__updraftApp!.mapState.map!;
      await map.once('movestart');
      let init = { clientX: x, clientY: y, bubbles: true, cancelable: true };
      let canvas = map.getCanvas();
      canvas.dispatchEvent(new PointerEvent('pointerdown', init));
      for (let type of ['mousedown', 'mouseup', 'click']) {
        canvas.dispatchEvent(new MouseEvent(type, init));
      }
    },
    [x, y],
  );
}

function positionAt(page: Page, { x, y }: { x: number; y: number }): Promise<LatLon> {
  return page.evaluate(
    ([x, y]) => {
      let map = window.__updraftApp!.mapState.map!;
      let { left, top } = map.getCanvas().getBoundingClientRect();
      let { lat: latitudeDegrees, lng: longitudeDegrees } = map.unproject([x - left, y - top]);
      return { latitudeDegrees, longitudeDegrees };
    },
    [x, y],
  );
}

/** Expects that the map shows the complete area above the sheet. */
async function expectAreaInView(page: Page, number: number) {
  await waitForCamera(page);
  let { latitudeDegrees } = CENTERS[number];
  let [north, south] = await screenPlaces(page, [
    at(latitudeDegrees + 0.18, 6.2),
    at(latitudeDegrees - 0.18, 6.2),
  ]);
  let canvas = (await page.locator('.maplibregl-canvas').boundingBox())!;
  let sheet = (await area(page, number).boundingBox())!;
  expect(north.y).toBeGreaterThan(canvas.y);
  expect(south.y).toBeLessThan(sheet.y);
  expect(south.y - north.y).toBeGreaterThan((sheet.y - canvas.y) / 2);
}

/** Returns the marks of the targets on the map. */
function targetMarks(page: Page) {
  return page.evaluate(async () => {
    let source = window.__updraftApp!.mapState.map!.getSource<GeoJSONSource>('task-targets');
    let data = (await source?.getData()) as GeoJSON.FeatureCollection<GeoJSON.Point> | undefined;
    return data?.features.map(({ geometry, properties }) => [
      geometry.coordinates[0],
      ...Object.keys(properties!).filter((key) => properties![key]),
    ]);
  });
}

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 780 });
  // The tests end the time in which the app ignores taps with this clock.
  await page.clock.install();
});

test('opens an area from the results, goes to the next one, and returns', async ({ page, app }) => {
  await app.open('/nearby/51.15/6.2');
  await app.emitNavigation({ type: 'task' });
  await emitTask(app);
  let row = list(page).getByRole('link', { name: 'Bravo' });
  await expect(row).toContainText('Area 1 · Cylinder 20 km');
  await expect(list(page).getByRole('link', { name: 'Charlie' })).toHaveCount(0);
  let before = await readCamera(page);
  await row.click();

  await expect(area(page, 1)).toContainText(/Time left\s*1:30/);
  await expect(area(page, 1)).toContainText(/Remaining\s*100\s*km/);
  await expect(area(page, 1)).toContainText(/Required\s*67\s*km\/h/);
  await expectAreaInView(page, 1);
  await expect.poll(() => targetMarks(page)).toEqual([[6.3, 'next', 'selected'], [6.1]]);
  await expect(area(page, 1).getByRole('button', { name: 'Previous area' })).toBeDisabled();

  await passTapLock(page);
  await area(page, 1).getByRole('button', { name: 'Next area' }).click();
  await expect(area(page, 2)).toContainText('Charlie');
  await expectAreaInView(page, 2);
  await expect.poll(() => targetMarks(page)).toEqual([[6.1, 'selected']]);
  await expect(area(page, 2).getByRole('button', { name: 'Next area' })).toBeDisabled();
  await passTapLock(page);
  await area(page, 2).getByRole('button', { name: 'Previous area' }).click();
  await expect(area(page, 1)).toBeVisible();
  // An arrow only opens other details.
  expect(await app.navigationCommands()).toEqual([]);

  await page.goBack();
  await expect(row).toBeVisible();
  expect(await readCamera(page)).toEqual({
    latitude: expect.closeTo(before.latitude, 5),
    longitude: expect.closeTo(before.longitude, 5),
    zoom: expect.closeTo(before.zoom, 5),
  });
  await expect.poll(() => targetMarks(page)).toEqual([[6.1]]);
});

test('fixes a target at its place and makes it automatic again', async ({ page, app }) => {
  await openFirstArea(page, app);
  let automatic = area(page, 1).getByRole('button', { name: 'Automatic' });
  let fixed = area(page, 1).getByRole('button', { name: 'Fixed' });
  await expect(automatic).toHaveAttribute('aria-pressed', 'true');
  await fixed.click();
  await emitValues(app, { manualTargets: [1] });
  await expect(fixed).toHaveAttribute('aria-pressed', 'true');
  await expect.poll(() => targetMarks(page)).toEqual([[6.3, 'next', 'manual', 'selected'], [6.1]]);
  await passTapLock(page);
  await automatic.click();
  expect(await app.navigationCommands()).toEqual([
    ['changeTask', TASK_ID, { type: 'setTarget', id: 1, position: ROUTE[1] }],
    ['changeTask', TASK_ID, { type: 'setTarget', id: 1, position: null }],
  ]);
});

test('keeps the map in place when a change fails, and shows the error', async ({ page, app }) => {
  await openFirstArea(page, app);
  let before = await screenPlaces(page, CENTERS);
  await page.evaluate(() => {
    window.__updraftFake!.changeTask = () => Promise.reject(new Error('Rejected'));
  });
  await area(page, 1).getByRole('button', { name: 'Fixed' }).click();
  await expect(area(page, 1).getByRole('alert')).toContainText('The task change failed');
  await waitForCamera(page);
  let after = await screenPlaces(page, CENTERS);
  expect(after).toEqual(before.map(({ x, y }) => ({ x: expect.closeTo(x), y: expect.closeTo(y) })));
});

test('moves the target with a tap in the area and at its edge', async ({ page, app }) => {
  await openFirstArea(page, app);
  let before = await screenPlaces(page, CENTERS);
  // The area ends 0.18° to the north of its center.
  let places = [at(51.1, 6.15), at(51.38, 6.2)];
  let [inside, edge] = await screenPlaces(page, places);
  await page.mouse.click(inside.x, inside.y);
  await page.mouse.click(edge.x, edge.y - 15);
  await expect.poll(async () => (await app.navigationCommands()).length).toBe(2);
  let moved = (await app.navigationCommands()).map(([, , command]) => command);
  let near = ({ latitudeDegrees, longitudeDegrees }: LatLon) => ({
    latitudeDegrees: expect.closeTo(latitudeDegrees, 2),
    longitudeDegrees: expect.closeTo(longitudeDegrees, 2),
  });
  let beyond = await positionAt(page, { x: edge.x, y: edge.y - 15 });
  expect(moved).toEqual([
    { type: 'setTarget', id: 1, position: near(places[0]) },
    { type: 'setTarget', id: 1, position: near(beyond) },
  ]);

  // A tap on the mark moves nothing, and the map does not move.
  let [mark] = await screenPlaces(page, [ROUTE[1]]);
  await page.mouse.click(mark.x + 8, mark.y);
  expect(await screenPlaces(page, CENTERS)).toEqual(before);
  expect(await app.navigationCommands()).toHaveLength(2);

  await page.mouse.click(edge.x, edge.y - 40);
  await expect(list(page)).toBeVisible();
  expect(await app.navigationCommands()).toHaveLength(2);
});

test('does not move the target with a drag of the map or during a seek', async ({ page, app }) => {
  await openFirstArea(page, app);
  let [start] = await screenPlaces(page, [at(51.15, 6.1)]);
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move(start.x + 40, start.y + 30, { steps: 5 });
  await page.mouse.up();
  await waitForCamera(page);

  let replay = {
    fileName: 'Flight.igc',
    unixMilliseconds: Date.UTC(2026, 6, 4, 12),
    playback: 'playing',
    speed: 1,
    seek: { target: 0, percent: 50 },
  } as const;
  await app.emit({ topic: 'replay', value: replay });
  await expect(area(page, 1).getByRole('button', { name: 'Fixed' })).toBeDisabled();
  let [place] = await screenPlaces(page, [at(51.1, 6.15)]);
  await page.mouse.click(place.x, place.y);
  await expect(area(page, 1)).toBeVisible();
  expect(await app.navigationCommands()).toEqual([]);
});

test('ignores a tap that stops the map, and then still shows the complete area', async ({
  page,
  app,
}) => {
  await app.open('/nearby/51.15/6.2');
  await emitTask(app);
  await waitForCamera(page);
  // The buttons and the map also ignore taps directly after the details open.
  let tapped = tapWhenMapMoves(page, { x: 195, y: 200 });
  await list(page).getByRole('link', { name: 'Bravo' }).click();
  await tapped;
  await expectAreaInView(page, 1);

  // The same applies after the buttons accept taps again.
  await passTapLock(page);
  await area(page, 1).getByRole('button', { name: 'Next area' }).click();
  await expect(area(page, 2)).toBeVisible();
  await waitForCamera(page);
  // The map still moves at the time of the tap, because the clock stands still.
  await withPausedClock(page, async () => {
    await page.evaluate(() => {
      window.__updraftApp!.mapState.map!.easeTo({ zoom: 9, duration: 5_000 });
    });
    await page.mouse.click(195, 300);
  });
  await expectAreaInView(page, 2);
  expect(await app.navigationCommands()).toEqual([]);
});

test('shows only the values of the rest in an area behind the glider', async ({ page, app }) => {
  await openFirstArea(page, app);
  // The glider enters the second area.
  await emitTask(app, 2, { remainingDistance: { meters: 60_000, stale: false } });
  await expect(area(page, 1)).toContainText(/Remaining\s*60\s*km/);
  await expect(area(page, 1).getByRole('button', { name: 'Automatic' })).toHaveCount(0);
  await expect(area(page, 1).getByRole('button', { name: 'Next area' })).toHaveCount(0);
  await expect.poll(() => targetMarks(page)).toEqual([]);

  await emitTask(app, null, { remainingDistance: null });
  await expect(area(page, 1)).toContainText('Bravo');
  await expect(area(page, 1)).not.toContainText('Remaining');
});

test('tells when the task has no such area any more', async ({ page, app }) => {
  await openFirstArea(page, app);
  let task = taskTo(0, { points: [POINTS[0], POINTS[2], POINTS[3]] });
  await app.emit({ topic: 'task', value: task });
  let sheet = page.getByRole('region', { name: 'Task', exact: true });
  await expect(sheet).toContainText('This area is no longer in the task.');
  await sheet.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL('/');
});

/** A place in the first area, without a mark on it. */
const PLACE = at(51.1, 6.15);

/** Returns where Updraft guides to, and the place of the first area on the route in flight. */
function shownTarget(page: Page) {
  return page.evaluate(async () => {
    let { mapState, navigation } = window.__updraftApp!;
    let source = mapState.map!.getSource<GeoJSONSource>('route-in-flight');
    let route = (await source?.getData()) as GeoJSON.LineString;
    let [longitudeDegrees, latitudeDegrees] = route.coordinates[1];
    return [navigation.current!.position, { latitudeDegrees, longitudeDegrees }];
  });
}

test.describe('drag of the target', () => {
  test.use({ hasTouch: true });

  /**
   * Opens the details of the first area. `drag()` drags its target to `PLACE`, with the finger at the place `finger` at
   * the end. `mark` is the place of the target.
   */
  async function setUpDrag(page: Page, app: TestApp) {
    await openFirstArea(page, app);
    await emitNextTarget(app, ROUTE[1]);
    let touch = await touchscreen(page);
    let [mark, place] = await screenPlaces(page, [ROUTE[1], PLACE]);
    let finger = { ...place, y: place.y + LIFT };
    async function drag() {
      // The finger is beside the mark.
      await touch('touchStart', { x: mark.x + 15, y: mark.y });
      await touch('touchMove', { x: mark.x - 15, y: mark.y + 30 });
      await touch('touchMove', finger);
      await expectTargetAt(page, PLACE);
    }
    return { touch, mark, finger, drag };
  }

  async function expectTargetAt(page: Page, position: LatLon) {
    let expected = {
      latitudeDegrees: expect.closeTo(position.latitudeDegrees, 3),
      longitudeDegrees: expect.closeTo(position.longitudeDegrees, 3),
    };
    await expect.poll(() => shownTarget(page)).toEqual([expected, expected]);
  }

  test('shows the values for the place above the finger, and moves the target with the drop', async ({
    page,
    app,
  }) => {
    let { touch, drag } = await setUpDrag(page, app);
    let before = await screenPlaces(page, CENTERS);
    await page.evaluate(() => {
      let fake = window.__updraftFake!;
      let preview = fake.previewTarget.bind(fake);
      fake.previewTarget = async (...place) => {
        let { taskValues, navigation } = await preview(...place);
        let remainingDistance = { meters: 120_000, stale: false };
        return { taskValues: { ...taskValues, remainingDistance }, navigation };
      };
    });

    await drag();
    await expect(area(page, 1)).toContainText(/Remaining\s*120\s*km/);
    await expect(area(page, 1).getByRole('button', { name: 'Fixed' })).toHaveAttribute(
      'aria-pressed',
      'true',
    );
    expect(await targetMarks(page)).toEqual([
      [expect.closeTo(6.15, 3), 'next', 'manual', 'selected'],
      [6.1],
    ]);
    expect(await app.navigationCommands()).toEqual([]);

    await touch('touchEnd');
    await expect.poll(async () => (await app.navigationCommands()).length).toBe(1);
    let position = {
      latitudeDegrees: expect.closeTo(PLACE.latitudeDegrees, 3),
      longitudeDegrees: expect.closeTo(PLACE.longitudeDegrees, 3),
    };
    let command = { type: 'setTarget', id: 1, position };
    expect(await app.navigationCommands()).toEqual([['changeTask', TASK_ID, command]]);
    // The old place does not come back before the core publishes the new one.
    await waitForFrames(page);
    await page.clock.runFor(200);
    await expectTargetAt(page, PLACE);
    expect(await screenPlaces(page, CENTERS)).toEqual(before);

    let [, dropped] = await shownTarget(page);
    await emitNextTarget(app, dropped!);
    let remainingDistance = { meters: 119_000, stale: false };
    await emitValues(app, {
      route: ROUTE.with(1, dropped!),
      manualTargets: [1],
      remainingDistance,
    });
    await expect(area(page, 1)).toContainText(/Remaining\s*119\s*km/);
  });

  test('moves the map with a drag that begins beside the target', async ({ page, app }) => {
    let { touch, mark } = await setUpDrag(page, app);
    let [before] = await screenPlaces(page, CENTERS);
    await touch('touchStart', { x: mark.x - 40, y: mark.y });
    for (let way of [20, 40, 60]) {
      await touch('touchMove', { x: mark.x - 40 - way, y: mark.y });
    }
    await touch('touchEnd');
    await waitForCamera(page);
    let [after] = await screenPlaces(page, CENTERS);
    expect(after.x).toBeLessThan(before.x - 30);
    expect((await shownTarget(page))[1]).toEqual(ROUTE[1]);
    expect(await app.navigationCommands()).toEqual([]);
  });

  test('moves the map while the finger is near an edge, and then keeps it in place', async ({
    page,
    app,
  }) => {
    let { touch, mark } = await setUpDrag(page, app);
    let [before] = await screenPlaces(page, CENTERS);
    await touch('touchStart', mark);
    await touch('touchMove', { x: 380, y: mark.y + 40 });
    await expect(async () => {
      let [after] = await screenPlaces(page, CENTERS);
      expect(after.x).toBeLessThan(before.x - 50);
    }).toPass();
    await touch('touchMove', { x: 200, y: mark.y + 40 });
    await touch('touchEnd');
    await expect.poll(async () => (await app.navigationCommands()).length).toBe(1);
    let [after] = await screenPlaces(page, CENTERS);
    await waitForFrames(page);
    await page.clock.runFor(500);
    expect(await screenPlaces(page, [CENTERS[0]])).toEqual([after]);
  });

  test('keeps the map in place when the sheet gets higher during a short drag', async ({
    page,
    app,
  }) => {
    let { touch, mark } = await setUpDrag(page, app);
    let before = await screenPlaces(page, CENTERS);
    let { height } = (await area(page, 1).boundingBox())!;
    await page.evaluate(() => {
      let fake = window.__updraftFake!;
      let preview = fake.previewTarget.bind(fake);
      fake.previewTarget = async (...place) => {
        let { taskValues, navigation } = await preview(...place);
        // The long number needs a row of its own.
        let remainingDistance = { meters: 1e18, stale: false };
        return { taskValues: { ...taskValues, remainingDistance }, navigation };
      };
    });
    await touch('touchStart', mark);
    await touch('touchMove', { x: mark.x - 20, y: mark.y });
    await expect
      .poll(async () => (await area(page, 1).boundingBox())!.height)
      .toBeGreaterThan(height);
    await waitForCamera(page);
    expect(await screenPlaces(page, CENTERS)).toEqual(
      before.map(({ x, y }) => ({ x: expect.closeTo(x), y: expect.closeTo(y) })),
    );

    await touch('touchEnd');
    await expect.poll(async () => (await app.navigationCommands()).length).toBe(1);
  });

  test('cancels the drag with a second finger, Back, or a rotation', async ({ page, app }) => {
    let { touch, mark, finger, drag } = await setUpDrag(page, app);

    await drag();
    await page.evaluate(() => history.back());
    await expectTargetAt(page, ROUTE[1]);
    await expect(area(page, 1)).toBeVisible();
    // The finger is still on the screen, but it does not start another drag.
    await touch('touchMove', { ...finger, x: finger.x + 10 });
    await touch('touchEnd');
    await expectTargetAt(page, ROUTE[1]);

    await drag();
    // A browser sends `resize` before the next frame. The frames of the fake clock do not wait for this event, and
    // the drag would move the map in such a frame.
    await withPausedClock(page, async () => {
      await page.setViewportSize({ width: 780, height: 390 });
      await expectTargetAt(page, ROUTE[1]);
    });
    await touch('touchEnd');
    // The page gets the rotation later, and it would cancel the next drag.
    let rotated = page.evaluate(
      () => new Promise<void>((resolve) => (window.onresize = () => resolve())),
    );
    await page.setViewportSize({ width: 390, height: 780 });
    await rotated;
    await expect
      .poll(() => screenPlaces(page, [ROUTE[1]]))
      .toEqual([{ x: expect.closeTo(mark.x, 0), y: expect.closeTo(mark.y, 0) }]);
    await waitForCamera(page);

    await drag();
    let { zoom } = await readCamera(page);
    let second = { x: finger.x + 60, y: finger.y };
    await touch('touchStart', finger, second);
    await expectTargetAt(page, ROUTE[1]);
    // Both fingers zoom the map at once.
    for (let offset of [20, 40, 60]) {
      await touch('touchMove', finger, { ...second, x: second.x + offset });
    }
    await touch('touchEnd');
    expect((await readCamera(page)).zoom).toBeGreaterThan(zoom + 0.3);
    expect(await app.navigationCommands()).toEqual([]);
  });

  test('cancels the drag when the glider enters the next area or a seek starts', async ({
    page,
    app,
  }) => {
    let { touch, finger, drag } = await setUpDrag(page, app);
    await drag();
    let replay = {
      fileName: 'Flight.igc',
      unixMilliseconds: Date.UTC(2026, 6, 4, 12),
      playback: 'playing',
      speed: 1,
      seek: { target: 0, percent: 50 },
    } as const;
    await app.emit({ topic: 'replay', value: replay });
    await expectTargetAt(page, ROUTE[1]);
    await touch('touchEnd');
    await app.emit({ topic: 'replay', value: { ...replay, seek: null } });

    await drag();
    let passed = at(51.3, 6.25);
    await emitTask(app, 2, { route: ROUTE.with(1, passed) });
    await expect.poll(async () => (await shownTarget(page))[1]).toEqual(passed);
    await expect(area(page, 1)).toBeVisible();
    await expect.poll(() => targetMarks(page)).toEqual([]);
    await touch('touchMove', { ...finger, x: finger.x + 10 });
    await touch('touchEnd');
    expect((await shownTarget(page))[1]).toEqual(passed);
    expect(await app.navigationCommands()).toEqual([]);
  });

  test('puts the target back when the core rejects the drop', async ({ page, app }) => {
    let { touch, drag } = await setUpDrag(page, app);
    await page.evaluate(() => {
      window.__updraftFake!.changeTask = () => Promise.reject(new Error('Rejected'));
    });
    await drag();
    await touch('touchEnd');
    await expect(area(page, 1).getByRole('alert')).toContainText('The task change failed');
    await expectTargetAt(page, ROUTE[1]);
  });
});

/** Opens the details of the next area from the target bar and the task panel. */
async function openFromPanel(page: Page) {
  await page.getByRole('link', { name: 'Target details' }).click();
  await page.getByRole('button', { name: 'Move target' }).click();
  await expect(area(page, 1)).toBeVisible();
  await waitForCamera(page);
  await passTapLock(page);
}

test('opens the next area from the task panel, and returns to the map', async ({ page, app }) => {
  await app.open('/');
  await app.emitNavigation({ type: 'task' });
  await emitTask(app);
  await openFromPanel(page);
  await expectAreaInView(page, 1);
  await expect(area(page, 1).getByRole('button', { name: 'Back', exact: true })).toHaveCount(0);
  await area(page, 1).getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');

  // A tap outside of the area replaces the details.
  await openFromPanel(page);
  await page.mouse.click(15, 110);
  await expect(list(page)).toBeVisible();
  await page.goBack();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('opens the next area from a task panel above the map inspector', async ({ page, app }) => {
  await app.open('/');
  await app.emitNavigation({ type: 'task' });
  await emitTask(app);
  await waitForCamera(page);
  await page.mouse.click(190, 300);
  await expect(list(page)).toBeVisible();

  // The results stay below the details.
  await openFromPanel(page);
  await area(page, 1).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(list(page)).toBeVisible();

  // The details of the next area replace the open ones.
  await openFromPanel(page);
  await area(page, 1).getByRole('button', { name: 'Next area' }).click();
  await expect(area(page, 2)).toBeVisible();
  await openFromPanel(page);
  await area(page, 1).getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});
