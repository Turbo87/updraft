import type { Locator, Page } from '@playwright/test';
import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint';
import type { Zone } from '#lib/protocol/generated/Zone';
import type { TestApp } from './app';

import { expect } from '@playwright/test';

import { waypointsFixture } from '../../frontend/src/lib/map/waypoint.fixture';
import { publishedTaskFixture, TASK_ID } from '../../frontend/src/lib/task/task.fixture';
import {
  AAT_RULES,
  AAT_ZONES,
  DAEC_KEYHOLE,
  RACING_RULES,
  RACING_ZONES,
  zoneFixture,
} from '../../frontend/src/lib/task/zones.fixture';
import { test as base, pinnedTarget } from './app';
import { doubleTap, LIFT, tap, touchscreen, waitForClicks } from './touch';

const PORTRAIT = { width: 390, height: 844 };
const LANDSCAPE = { width: 844, height: 390 };

/**
 * The page has a fake clock, so that the tests can end the time in which the editor ignores taps. With this
 * clock, an event has the time at which the page handles it. Turn it off to test the time of an event.
 */
const test = base.extend<{ fakeClock: boolean }>({
  fakeClock: [true, { option: true }],
  page: async ({ page, fakeClock }, use) => {
    if (fakeClock) await page.clock.install();
    await use(page);
  },
});

test.use({ viewport: PORTRAIT });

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

function point(id: number, latitudeDegrees: number, longitudeDegrees: number): TaskPoint {
  let target = { name: `Point ${id}`, latitudeDegrees, longitudeDegrees, elevationMeters: 100 };
  return { id, target: { type: 'waypoint', ...target } };
}

function freePoint(id: number, latitudeDegrees: number, longitudeDegrees: number): TaskPoint {
  return { id, target: { type: 'mapPosition', latitudeDegrees, longitudeDegrees } };
}

/** Accepts rounding errors in the coordinates of the free points. */
function approximately(points: TaskPoint[]): unknown[] {
  return points.map(({ id, target }) => {
    if (target.type !== 'mapPosition') return { id, target };
    let latitudeDegrees = expect.closeTo(target.latitudeDegrees, 3);
    let longitudeDegrees = expect.closeTo(target.longitudeDegrees, 3);
    return { id, target: { type: 'mapPosition', latitudeDegrees, longitudeDegrees } };
  });
}

/** Returns the recorded call for a change of the points or of the rules. */
function edit(points: TaskPoint[], rules = RACING_RULES) {
  return ['changeTask', TASK_ID, { type: 'edit', points, rules }];
}

/** Returns the points of each `edit` command. */
async function sentPoints(app: TestApp): Promise<TaskPoint[][]> {
  let commands = await app.navigationCommands();
  return commands.flatMap(([name, , command]) =>
    name === 'changeTask' && command.type === 'edit' ? [command.points] : [],
  );
}

/** The total distance is 728 km, up to the edge of the finish cylinder. */
const LARGE_TASK = [point(0, 50.82, 6.19), point(1, 52.63, 11.82), point(2, 49.98, 11.64)];

/** All points fit on a phone at a zoom that shows waypoints. */
const REGIONAL_TASK = [point(0, 51.03, 7.78), point(1, 51.83, 10.23), point(2, 50.67, 10.15)];

/** A waypoint that is not in `REGIONAL_TASK`. */
const BESIDE = point(3, 51.1, 9.4);

/** Returns the waypoints at the places of these points. */
function waypointsAt(points: TaskPoint[]): typeof waypointsFixture {
  let [{ properties }] = waypointsFixture.features;
  let features = coordinates(points).map((position, index) => {
    let id = `1:0:${index}`;
    let geometry = { type: 'Point' as const, coordinates: position };
    return {
      type: 'Feature' as const,
      id,
      geometry,
      properties: { ...properties, id, name: `Point ${index}` },
    };
  });
  return { type: 'FeatureCollection', features };
}

function taskSheet(page: Page) {
  return page.getByRole('region', { name: 'Task', exact: true });
}

function pointSheet(page: Page) {
  return page.getByRole('region', { name: 'Task point', exact: true });
}

/** The sheet with the preview of a new point. */
function previewSheet(page: Page) {
  return page.getByRole('region', { name: 'New point', exact: true });
}

/** The bar with the values of a dragged point. */
function dragBar(page: Page) {
  return page.locator('.bar').filter({ has: page.locator('.legs') });
}

function searchSheet(page: Page) {
  return page.getByRole('region', { name: 'Add by name', exact: true });
}

/**
 * Opens the editor with a waypoint file. Without `waypoints`, the file has `Point 0` to `Point 2` near
 * the ownship.
 */
async function openEditorWithWaypoints(
  page: Page,
  app: TestApp,
  points: TaskPoint[],
  waypoints = waypointsFixture,
) {
  await page.addInitScript((data) => {
    window.__updraftTestWaypointData = data;
  }, waypoints);
  await openEditor(page, app, points);
  let source = { type: 'active' as const, sourceName: 'local.cup', waypointCount: 3, warnings: [] };
  await app.emit({ topic: 'waypoints', value: { generation: 1, sources: [source] } });
}

/**
 * Opens an empty task on a map that shows the places of `REGIONAL_TASK`, which are also the waypoints.
 * The camera moves without the pilot, so the editor can move it again.
 */
async function openAddMode(page: Page, app: TestApp, waypoints = waypointsAt(REGIONAL_TASK)) {
  await openEditorWithWaypoints(page, app, [], waypoints);
  await expect(message(page, 'Tap where you start')).toBeVisible();
  await waitForCamera(page);
  await page.evaluate(() => {
    window.__updraftApp!.mapState.map!.jumpTo({ center: [9, 51.2], zoom: 6.1 });
  });
  await waitForWaypoints(page);
}

/** Waits until the editor can find the waypoints. */
async function waitForWaypoints(page: Page) {
  await page.waitForFunction(() => window.__updraftApp!.mapState.map!.isSourceLoaded('waypoints'));
  // The editor requested the same data before, and the worker of the map answers in this order.
  await page.evaluate(async () => {
    let source = window.__updraftApp!.mapState.map!.getSource('waypoints');
    await (source as import('maplibre-gl').GeoJSONSource).getData();
  });
}

/** Opens the search from the list of a task with at least two points. */
async function openSearch(page: Page) {
  await taskSheet(page).getByRole('button', { name: 'Add by name' }).click();
  await expect(searchSheet(page).getByRole('listitem')).toHaveCount(3);
}

/** Opens the details of the point in this row, which counts from 0. */
async function openPoint(page: Page, row: number) {
  await taskSheet(page).getByRole('listitem').nth(row).getByRole('button').click();
  await expect(pointSheet(page)).toBeVisible();
  // The details ignore the second tap of a double tap.
  await passTapLock(page);
}

function rulesSheet(page: Page) {
  return page.getByRole('region', { name: 'Rules', exact: true });
}

function rulesRow(page: Page) {
  return taskSheet(page).getByRole('button', { name: 'Rules' });
}

function zoneSheet(page: Page) {
  return page.getByRole('region', { name: 'Zone', exact: true });
}

/** Opens the page for the zone of the point in this row, which counts from 0. */
async function openZone(page: Page, row: number) {
  await openPoint(page, row);
  await pointSheet(page).getByRole('button', { name: 'Zone' }).click();
  await expect(zoneSheet(page)).toBeVisible();
}

async function removePoint(page: Page, row: number) {
  await openPoint(page, row);
  await pointSheet(page).getByRole('button', { name: 'Remove' }).click();
}

async function emitTask(app: TestApp, points: TaskPoint[], values: Partial<PublishedTask> = {}) {
  let target = points[0]?.id ?? null;
  let value = publishedTaskFixture({ points, nextId: 9, target, ...values });
  await app.emit({ topic: 'task', value });
}

/** Opens the Flight View with the ownship, and then the editor from the pin of the task. */
async function openEditor(page: Page, app: TestApp, points: TaskPoint[]) {
  await app.open('/');
  await app.emitInstruments(OWNSHIP);
  await emitTask(app, points);
  await app.emitPins([pinnedTarget(0, { type: 'task' })]);
  await expect.poll(async () => (await camera(page)).center).toEqual([6.2, 50.83]);
  let before = await camera(page);
  await page.getByRole('link', { name: 'Pinned target details: Task' }).click();
  // The pin opens the task panel of a task with at least two points. The panel and the editor have the same name.
  if (points.length >= 2) {
    let edit = page.getByRole('button', { name: 'Edit task' });
    await edit.click();
    await expect(edit).toBeHidden();
  }
  await expect(taskSheet(page)).toBeVisible();
  return before;
}

/** Emits the tasks that are not open. All of them have the rules of a racing task. */
async function emitOtherTasks(app: TestApp, tasks: Record<string, TaskPoint[]>) {
  let common = { rules: RACING_RULES, zones: RACING_ZONES, nextId: 9 };
  let value = Object.entries(tasks).map(([id, points]) => ({ id, points, ...common }));
  await app.emit({ topic: 'otherTasks', value });
}

function taskListSheet(page: Page) {
  return page.getByRole('region', { name: 'Tasks', exact: true });
}

function camera(page: Page) {
  return page.evaluate(() => {
    let { followMode, map } = window.__updraftApp!.mapState;
    let { lng, lat } = map!.getCenter();
    let zoom = map!.getZoom();
    return {
      center: [lng, lat],
      zoom,
      maxPitch: map!.getMaxPitch(),
      pitch: map!.getPitch(),
      followMode,
    };
  });
}

/** Ends the time in which the editor ignores taps at the place of the last one. */
async function passTapLock(page: Page) {
  await page.clock.fastForward(600);
}

/**
 * Runs `action` while the clock of the page stands still. Its taps thus follow each other at once, also on
 * a slow machine, and no animation of the map goes on. The clock jumps forward first, which also ends the
 * time in which the editor ignores taps.
 */
async function withPausedClock(page: Page, action: () => Promise<unknown>) {
  // The clock cannot go back, and it runs on until the page gets the command.
  await page.clock.pauseAt(await page.evaluate(() => Date.now() + 10_000));
  await action();
  await page.clock.resume();
}

/** Taps twice, without time between the taps on the clock of the page. */
async function fastDoubleTap(page: Page, place: { x: number; y: number }) {
  await withPausedClock(page, () => doubleTap(page, place));
}

/**
 * Waits until the browser rendered some frames. A new sheet measures itself in the first one, and the
 * next ones have the layout that follows from that.
 */
async function waitForFrames(page: Page) {
  await page.evaluate(async () => {
    for (let frame = 0; frame < 3; frame++) {
      // The fake clock also replaces `requestAnimationFrame()`. An observer always reports in a real frame.
      await new Promise<void>((resolve) => {
        let observer = new ResizeObserver(() => {
          observer.disconnect();
          resolve();
        });
        observer.observe(document.documentElement);
      });
    }
  });
}

/** Waits until the map has the size of its container and the camera is at its place. */
async function waitForCamera(page: Page) {
  // The sheet reports its size after the first frame, and the camera moves after that.
  await waitForFrames(page);
  await page.waitForFunction(() => {
    let map = window.__updraftApp!.mapState.map!;
    let { clientWidth, clientHeight } = map.getContainer();
    let canvas = map.getCanvas();
    let isResized = canvas.clientWidth === clientWidth && canvas.clientHeight === clientHeight;
    return isResized && !map.isMoving();
  });
}

/** Returns the box of a sheet or of an element in it after the sheet has its final height. */
async function settledBox(locator: Locator) {
  let page = locator.page();
  await waitForFrames(page);
  await page.waitForFunction(
    () => !document.getAnimations().some((animation) => animation instanceof CSSTransition),
  );
  return (await locator.boundingBox())!;
}

/** A message or a hint of the editor. Another part of the page can also show a status message. */
function message(page: Page, text: string | RegExp) {
  return page.getByRole('status').getByText(text, { exact: true });
}

/** Expects the center and the zoom of an earlier `camera()`. A second fit can have a rounding error. */
async function expectSameView(page: Page, { center, zoom }: Awaited<ReturnType<typeof camera>>) {
  let after = await camera(page);
  expect(after.zoom).toBeCloseTo(zoom, 6);
  expect(after.center[0]).toBeCloseTo(center[0], 6);
  expect(after.center[1]).toBeCloseTo(center[1], 6);
}

/** Reads the screen positions of map coordinates in CSS pixels. */
function screenPoints(page: Page, coordinates: [number, number][]) {
  return page.evaluate((coordinates) => {
    let map = window.__updraftApp!.mapState.map!;
    let canvas = map.getCanvas().getBoundingClientRect();
    return coordinates.map((position) => {
      let { x, y } = map.project(position);
      return { x: canvas.x + x, y: canvas.y + y };
    });
  }, coordinates);
}

function coordinates(points: TaskPoint[]): [number, number][] {
  return points.map(({ target }) =>
    'latitudeDegrees' in target ? [target.longitudeDegrees, target.latitudeDegrees] : [0, 0],
  );
}

/** Returns the edges of the map area that the sheet does not cover, in CSS pixels. */
async function freeMapArea(page: Page, sheetLocator = taskSheet(page)) {
  let { width, height } = page.viewportSize()!;
  let sheet = await sheetLocator.boundingBox();
  if (!sheet) throw new Error('The sheet is not visible');
  let panel = width > height;
  return {
    left: panel ? sheet.x + sheet.width : 0,
    right: width,
    top: 0,
    bottom: panel ? height : sheet.y,
  };
}

async function expectInFreeMapArea(page: Page, points: TaskPoint[], sheet = taskSheet(page)) {
  await expect(async () => {
    let { left, right, top, bottom } = await freeMapArea(page, sheet);
    for (let { x, y } of await screenPoints(page, coordinates(points))) {
      expect(x).toBeGreaterThan(left);
      expect(x).toBeLessThan(right);
      expect(y).toBeGreaterThan(top);
      expect(y).toBeLessThan(bottom);
    }
  }).toPass({ timeout: 5000 });
}

async function expectInMiddleOfFreeMapArea(
  page: Page,
  position: [number, number],
  sheet = taskSheet(page),
) {
  await expect(async () => {
    let { left, right, top, bottom } = await freeMapArea(page, sheet);
    let [{ x, y }] = await screenPoints(page, [position]);
    expect(Math.abs(x - (left + right) / 2)).toBeLessThan(1);
    expect(Math.abs(y - (top + bottom) / 2)).toBeLessThan(1);
  }).toPass({ timeout: 5000 });
}

async function dragMap(page: Page) {
  await waitForCamera(page);
  let { right } = await freeMapArea(page);
  await page.mouse.move(right - 150, 60);
  await page.mouse.down();
  await page.mouse.move(right - 50, 120, { steps: 5 });
  await page.mouse.up();
  await waitForCamera(page);
}

/** Taps the map at these coordinates. */
async function tapMap(page: Page, position: [number, number]) {
  let [{ x, y }] = await screenPoints(page, [position]);
  await page.mouse.click(x, y);
}

/** Reads the route that the map shows. */
function mapRoute(page: Page) {
  return page.evaluate(async () => {
    let source = window.__updraftApp!.mapState.map!.getSource('task-route');
    let data = await (source as import('maplibre-gl').GeoJSONSource).getData();
    return (data as unknown as GeoJSON.LineString).coordinates;
  });
}

/** Reads the lines that the map marks for the preview of a point. */
function previewLines(page: Page) {
  return page.evaluate(async () => {
    let source = window.__updraftApp!.mapState.map!.getSource('task-preview');
    let data = await (source as import('maplibre-gl').GeoJSONSource).getData();
    return (data as GeoJSON.FeatureCollection<GeoJSON.LineString>).features.map(
      ({ geometry, properties }) => [properties!.change, geometry.coordinates],
    );
  });
}

/** Reads for the zone of each task point whether the map highlights it. */
function selectedZones(page: Page) {
  return page.evaluate(async () => {
    let source = window.__updraftApp!.mapState.map!.getSource('task-zones');
    let data = await (source as import('maplibre-gl').GeoJSONSource).getData();
    return (data as GeoJSON.FeatureCollection).features.map((zone) => zone.properties!.selected);
  });
}

/** Opens the editor with waypoints at the places of `REGIONAL_TASK` and at these other places. */
async function openEditorForDrag(page: Page, app: TestApp, points: TaskPoint[], others = [BESIDE]) {
  await openEditorWithWaypoints(page, app, points, waypointsAt([...REGIONAL_TASK, ...others]));
  await waitForWaypoints(page);
  await waitForCamera(page);
}

/** Returns the positions of these points on the screen, and of a finger that drags a point there. */
async function dragPlaces(page: Page, points: TaskPoint[]) {
  let circles = await screenPoints(page, coordinates(points));
  return circles.map((circle) => ({ circle, finger: { ...circle, y: circle.y + LIFT } }));
}

function middle(a: { x: number; y: number }, b: { x: number; y: number }) {
  return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
}

/** Returns the middle of the handle in this row, which counts from 0. */
async function handle(page: Page, row: number) {
  let box = await taskSheet(page).getByRole('listitem').nth(row).locator('.handle').boundingBox();
  return { x: box!.x + box!.width / 2, y: box!.y + box!.height / 2 };
}

for (let { name, viewport, sheetMargin, heightWithKeyboard } of [
  { name: 'portrait', viewport: PORTRAIT, sheetMargin: 24, heightWithKeyboard: 500 },
  { name: 'landscape', viewport: LANDSCAPE, sheetMargin: 16, heightWithKeyboard: 150 },
]) {
  test.describe(name, () => {
    test.use({ viewport });

    /** Waits until a sheet has its full height on a screen of this height. */
    async function expectFullHeight(sheet: Locator, screenHeight: number) {
      await expect
        .poll(async () => (await settledBox(sheet)).height)
        .toBe(screenHeight - sheetMargin);
    }

    test('shows the complete task without the flight data', async ({ page, app }) => {
      await openEditor(page, app, LARGE_TASK);

      await expectInFreeMapArea(page, LARGE_TASK);
      await waitForCamera(page);
      await expect(page.getByRole('link', { name: 'Main menu' })).toBeHidden();
      await expect(page.getByRole('link', { name: /^Pinned target details/ })).toBeHidden();
      await expect(page.getByText('Netto', { exact: true })).toBeHidden();
      await expect(page.getByRole('button', { name: 'Return to position' })).toBeHidden();
      expect((await camera(page)).zoom).toBeLessThan(6);
    });

    test('puts the glider or a single point in the middle', async ({ page, app }) => {
      let { zoom } = await openEditor(page, app, []);
      await expectInMiddleOfFreeMapArea(page, [6.2, 50.83]);

      await emitTask(app, LARGE_TASK.slice(1, 2));
      await expectInMiddleOfFreeMapArea(page, [11.82, 52.63]);
      await waitForCamera(page);
      expect((await camera(page)).zoom).toBe(zoom);
    });

    test('undoes and redoes a change at each sheet height', async ({ page, app }) => {
      await openEditor(page, app, LARGE_TASK);
      let undo = page.getByRole('button', { name: 'Undo' });
      let redo = page.getByRole('button', { name: 'Redo' });
      await expect(undo).toBeHidden();
      await removePoint(page, 0);
      await emitTask(app, LARGE_TASK.slice(1));

      await undo.click();
      await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
      await expectInFreeMapArea(page, LARGE_TASK);
      await emitTask(app, LARGE_TASK);

      let inSheet = name === 'portrait' ? 1 : 0;
      if (inSheet) await page.getByRole('button', { name: 'Resize panel' }).click();
      await expect(taskSheet(page).getByRole('button', { name: 'Redo' })).toHaveCount(inSheet);
      await redo.click();
      await expect(taskSheet(page).getByRole('listitem')).toHaveCount(2);
      expect(await app.navigationCommands()).toEqual([
        edit(LARGE_TASK.slice(1)),
        edit(LARGE_TASK),
        edit(LARGE_TASK.slice(1)),
      ]);
    });

    test('opens the details with a tap on the circle of a point', async ({ page, app }) => {
      let closed = [...LARGE_TASK, { ...LARGE_TASK[0], id: 3 }];
      await openEditor(page, app, closed);
      await waitForCamera(page);
      let before = await camera(page);
      let [start, first] = coordinates(closed);
      let role = pointSheet(page).locator('.identity');

      await tapMap(page, first);
      await expect(role).toContainText('Turnpoint 1');
      await tapMap(page, start);
      await expect(role).toContainText('Start');
      await tapMap(page, start);
      await expect(role).toContainText('Finish');
      await tapMap(page, start);
      await expect(role).toContainText('Start');
      // The middle of the task has no point.
      await tapMap(page, [10, 51.2]);
      await expect(taskSheet(page)).toBeVisible();
      await waitForCamera(page);
      await expectSameView(page, before);
      expect(await app.navigationCommands()).toEqual([]);
    });

    test('previews a tapped waypoint, shows it in another leg, and inserts it', async ({
      page,
      app,
    }) => {
      await openEditorForDrag(page, app, REGIONAL_TASK);
      let before = await camera(page);
      let sheet = previewSheet(page);
      let inserted = { ...BESIDE, id: 9 };
      let [start, first, finish] = REGIONAL_TASK;

      await tapMap(page, coordinates([BESIDE])[0]);
      await expect(sheet.getByRole('heading')).toHaveText('Point 3');
      await expect(sheet).toContainText('Between S and 2');
      await expect(message(page, 'Preview, drag to change')).toBeVisible();
      await expect
        .poll(() => mapRoute(page))
        .toEqual(coordinates([start, inserted, first, finish]));
      await expect
        .poll(() => previewLines(page))
        .toEqual([
          ['removed', coordinates([start, first])],
          ['added', coordinates([start, inserted])],
          ['added', coordinates([inserted, first])],
        ]);
      // The next tap must hit the place that the pilot sees.
      await waitForCamera(page);
      await expectSameView(page, before);

      await sheet.getByRole('button', { name: 'Other leg' }).click();
      await expect(sheet).toContainText('Between 1 and F');
      let points = [start, first, inserted, finish];
      await expect.poll(() => mapRoute(page)).toEqual(coordinates(points));
      expect(await app.navigationCommands()).toEqual([]);

      await sheet.getByRole('button', { name: 'Insert' }).click();
      await expect(message(page, 'Point inserted')).toBeVisible();
      await expect(taskSheet(page).getByRole('listitem')).toHaveCount(4);
      expect(await app.navigationCommands()).toEqual([edit(points)]);
      await expect.poll(() => previewLines(page)).toEqual([]);
      await expectInFreeMapArea(page, points);
    });

    test('ends the preview without a change of the task', async ({ page, app }) => {
      await openEditorForDrag(page, app, REGIONAL_TASK);
      let before = await camera(page);
      for (let end of [
        () => previewSheet(page).getByRole('button', { name: 'Cancel' }).click(),
        () => page.evaluate(() => history.back()),
        () => page.getByRole('button', { name: 'Undo' }).click(),
        () => tapMap(page, [9.2, 50.8]),
        // The legs have no dots during a preview.
        async () => {
          let [first, finish] = await screenPoints(page, coordinates(REGIONAL_TASK.slice(1)));
          let { x, y } = middle(first, finish);
          await page.mouse.click(x, y);
        },
      ]) {
        let height = (await taskSheet(page).boundingBox())!.height;
        await tapMap(page, coordinates([BESIDE])[0]);
        await expect(previewSheet(page)).toBeVisible();
        await end();
        await expect.poll(async () => (await taskSheet(page).boundingBox())?.height).toBe(height);
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(REGIONAL_TASK));
        await waitForCamera(page);
        await expectSameView(page, before);
        // A second tap at the same place has no effect for a moment.
        await passTapLock(page);
      }
      await expect(page.getByRole('button', { name: 'Undo' })).toBeHidden();
      expect(await app.navigationCommands()).toEqual([]);
    });

    test.describe('touch', () => {
      test.use({ hasTouch: true });

      test('shows the complete task after a tap that stops the camera', async ({ page, app }) => {
        await openEditor(page, app, LARGE_TASK);
        await waitForCamera(page);
        await page.evaluate(() => {
          window.__updraftApp!.mapState.map!.jumpTo({ center: [9, 51.2], zoom: 8 });
        });
        // The camera cannot reach its place before the tap.
        await withPausedClock(page, async () => {
          await emitTask(app, LARGE_TASK.slice(0, 2));
          await page.waitForFunction(() => window.__updraftApp!.mapState.map!.isMoving());
          let x = page.viewportSize()!.width - 60;
          await waitForClicks(page, 1, () => page.touchscreen.tap(x, 60));
        });
        await expectInFreeMapArea(page, LARGE_TASK.slice(0, 2));
      });

      test('shows the complete task after such a tap in the add mode', async ({ page, app }) => {
        await openEditor(page, app, LARGE_TASK);
        await page.getByRole('button', { name: 'Add points' }).click();
        await waitForCamera(page);
        await page.evaluate(() => {
          window.__updraftApp!.mapState.map!.jumpTo({ center: [9, 51.2], zoom: 8 });
        });
        // The camera cannot reach its place before the tap.
        await withPausedClock(page, async () => {
          await emitTask(app, LARGE_TASK.slice(0, 2));
          await page.waitForFunction(() => window.__updraftApp!.mapState.map!.isMoving());
          let x = page.viewportSize()!.width - 60;
          await waitForClicks(page, 1, () => page.touchscreen.tap(x, 60));
        });
        await expect(message(page, /^No waypoints/)).toBeVisible();
        await expectInFreeMapArea(page, LARGE_TASK.slice(0, 2));
      });

      test('adds points with fast taps and closes the task at its start', async ({ page, app }) => {
        await openAddMode(page, app);
        let before = await camera(page);
        let height = (await taskSheet(page).boundingBox())!.height;
        let taps = await screenPoints(page, coordinates(REGIONAL_TASK));

        for (let { x, y } of taps) await page.touchscreen.tap(x, y);
        await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
        await expect(message(page, 'Tap the next point, or tap S to close')).toBeVisible();
        await waitForCamera(page);
        expect(await camera(page)).toEqual(before);
        expect((await taskSheet(page).boundingBox())!.height).toBe(height);

        // The second tap must not hit the sheet, which is now higher.
        await fastDoubleTap(page, taps[0]);
        await expect(message(page, 'Task closed')).toBeVisible();
        await expect(taskSheet(page).getByRole('listitem')).toHaveCount(4);
        let points = coordinates(REGIONAL_TASK);
        await expect.poll(() => mapRoute(page)).toEqual([...points, points[0]]);
        await expectInFreeMapArea(page, REGIONAL_TASK);
        await expect(page.getByRole('button', { name: 'Add points' })).toBeVisible();
      });

      test('adds one point with a double tap and does not zoom', async ({ page, app }) => {
        await openAddMode(page, app);
        let { zoom } = await camera(page);
        let [, { x, y }] = await screenPoints(page, coordinates(REGIONAL_TASK));
        await fastDoubleTap(page, { x, y });
        await waitForCamera(page);
        await expect(taskSheet(page).getByRole('listitem')).toHaveCount(1);
        await expect(message(page, 'Tap the next point')).toBeVisible();
        expect((await camera(page)).zoom).toBe(zoom);

        await passTapLock(page);
        await page.touchscreen.tap(x, y);
        await expect(page.getByRole('button', { name: 'Add points' })).toBeVisible();
        await expect(taskSheet(page).getByRole('listitem')).toHaveCount(1);
      });

      test('changes the order with a drag of a handle', async ({ page, app }) => {
        await openEditor(page, app, LARGE_TASK);
        await waitForCamera(page);
        let before = await camera(page);
        let bounds = await taskSheet(page).boundingBox();
        // In landscape, the second row is near the lower edge, where a drag down scrolls the list.
        let start = await handle(page, 1);
        let end = await handle(page, 0);
        let touch = await touchscreen(page);
        let [first, second, third] = LARGE_TASK;

        await touch('touchStart', start);
        await touch('touchMove', { ...start, y: start.y - 10 });
        await touch('touchMove', end);
        await expect.poll(() => mapRoute(page)).toEqual(coordinates([second, first, third]));
        expect(await app.navigationCommands()).toEqual([]);
        await touch('touchEnd');
        await waitForCamera(page);
        expect(await app.navigationCommands()).toEqual([edit([second, first, third])]);
        expect(await taskSheet(page).boundingBox()).toEqual(bounds);
        // The camera shows the same points.
        await expectSameView(page, before);
      });

      test('cancels a drag with a second finger or a rotation', async ({ page, app }) => {
        await openEditor(page, app, LARGE_TASK);
        await waitForCamera(page);
        let bounds = await taskSheet(page).boundingBox();
        let start = await handle(page, 0);
        let end = await handle(page, 1);
        let secondFinger = { x: end.x - 150, y: end.y };
        let touch = await touchscreen(page);
        let changed = coordinates([LARGE_TASK[1], LARGE_TASK[0], LARGE_TASK[2]]);

        await touch('touchStart', start);
        await touch('touchMove', end);
        await expect.poll(() => mapRoute(page)).toEqual(changed);
        await touch('touchStart', end, secondFinger);
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(LARGE_TASK));
        // Neither finger moves the sheet after that.
        for (let offset of [20, 60, 100]) {
          let move = (finger: { x: number; y: number }) => ({ ...finger, y: finger.y - offset });
          await touch('touchMove', move(end), move(secondFinger));
        }
        await touch('touchEnd');
        await waitForCamera(page);
        expect(await taskSheet(page).boundingBox()).toEqual(bounds);

        await touch('touchStart', start);
        await touch('touchMove', end);
        await expect.poll(() => mapRoute(page)).toEqual(changed);
        await page.setViewportSize({ width: viewport.height, height: viewport.width });
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(LARGE_TASK));
        await touch('touchEnd');
        expect(await app.navigationCommands()).toEqual([]);
      });

      test('moves a point with a drag to a waypoint', async ({ page, app }) => {
        await openEditorForDrag(page, app, REGIONAL_TASK);
        let before = await camera(page);
        let [, from, , to] = await dragPlaces(page, [...REGIONAL_TASK, BESIDE]);
        let touch = await touchscreen(page);
        let moved = [REGIONAL_TASK[0], { ...BESIDE, id: 1 }, REGIONAL_TASK[2]];

        await touch('touchStart', from.circle);
        await touch('touchMove', { x: from.circle.x - 30, y: from.circle.y + 30 });
        await touch('touchMove', to.finger);
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(moved));
        await expect(dragBar(page)).toContainText('Point 3');
        await expect(page.getByRole('button', { name: 'Undo' })).toBeHidden();
        await expectSameView(page, before);
        expect(await app.navigationCommands()).toEqual([]);

        await touch('touchEnd');
        await expect(message(page, 'Point moved')).toBeVisible();
        await expect(dragBar(page)).toBeHidden();
        expect(await app.navigationCommands()).toEqual([edit(moved)]);
        await expectInFreeMapArea(page, moved);
        await page.getByRole('button', { name: 'Undo' }).click();
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(REGIONAL_TASK));
      });

      test('makes a free point with a drag beside all waypoints', async ({ page, app }) => {
        await openEditorForDrag(page, app, REGIONAL_TASK, []);
        let [, from, , to] = await dragPlaces(page, [...REGIONAL_TASK, BESIDE]);
        let touch = await touchscreen(page);

        await touch('touchStart', from.circle);
        await touch('touchMove', { x: from.circle.x - 30, y: from.circle.y + 30 });
        await touch('touchMove', to.finger);
        // The point is above the finger, and the leg follows it.
        await expect(async () => {
          let [, position] = await mapRoute(page);
          let [{ x, y }] = await screenPoints(page, [position as [number, number]]);
          expect(x).toBeCloseTo(to.circle.x, 3);
          expect(y).toBeCloseTo(to.circle.y, 3);
        }).toPass();
        await expect(dragBar(page)).toContainText(/Free point.*\skm · \d{3}° from Point 2/);
        expect(await app.navigationCommands()).toEqual([]);

        await touch('touchEnd');
        await expect(message(page, 'Point moved')).toBeVisible();
        let moved = [REGIONAL_TASK[0], freePoint(1, 51.1, 9.4), REGIONAL_TASK[2]];
        expect(await sentPoints(app)).toEqual([approximately(moved)]);
        await expectInFreeMapArea(page, moved);
        let row = taskSheet(page).getByRole('listitem').nth(1);
        await expect(row).toContainText(/Free point.*\skm · \d{3}° from Point 2/);
      });

      test('snaps to a free point of the task', async ({ page, app }) => {
        let free = freePoint(1, 51.5, 9.6);
        let points = [REGIONAL_TASK[0], free, REGIONAL_TASK[2], point(3, 50.9, 8.5)];
        await openEditorForDrag(page, app, points, []);
        let [, to, , from] = await dragPlaces(page, points);
        let touch = await touchscreen(page);
        await touch('touchStart', from.circle);
        await touch('touchMove', { x: from.circle.x + 40, y: from.circle.y });
        await touch('touchMove', { x: to.finger.x + 15, y: to.finger.y });
        let snapped = [...points.slice(0, 3), { ...free, id: 3 }];
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(snapped));
        await touch('touchEnd');
        expect(await sentPoints(app)).toEqual([snapped]);
      });

      test('cancels a drag of a point with a second finger, a rotation, or Back', async ({
        page,
        app,
      }) => {
        await openEditorForDrag(page, app, REGIONAL_TASK);
        let [, from, , to] = await dragPlaces(page, [...REGIONAL_TASK, BESIDE]);
        let touch = await touchscreen(page);
        let moved = coordinates([REGIONAL_TASK[0], BESIDE, REGIONAL_TASK[2]]);
        let drag = async () => {
          await touch('touchStart', from.circle);
          await touch('touchMove', { x: from.circle.x - 30, y: from.circle.y + 30 });
          await touch('touchMove', to.finger);
          await expect.poll(() => mapRoute(page)).toEqual(moved);
        };

        await drag();
        await page.evaluate(() => history.back());
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(REGIONAL_TASK));
        await expect(taskSheet(page)).toBeVisible();
        // The finger is still on the screen, but it does not start another drag.
        await touch('touchMove', { ...to.finger, x: to.finger.x + 10 });
        await touch('touchEnd');

        await drag();
        let { zoom } = await camera(page);
        let second = { x: to.finger.x + 60, y: to.finger.y };
        await touch('touchStart', to.finger, second);
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(REGIONAL_TASK));
        // Both fingers zoom the map at once.
        for (let offset of [20, 40, 60]) {
          await touch('touchMove', to.finger, { ...second, x: second.x + offset });
        }
        await touch('touchEnd');
        expect((await camera(page)).zoom).toBeGreaterThan(zoom + 0.3);
        await page.getByRole('button', { name: 'Show the whole task' }).click();
        await waitForCamera(page);

        await drag();
        await page.setViewportSize({ width: viewport.height, height: viewport.width });
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(REGIONAL_TASK));
        await touch('touchEnd');
        expect(await app.navigationCommands()).toEqual([]);
      });

      test('opens a closed task with a drag of its finish and closes it again', async ({
        page,
        app,
      }) => {
        let closed = [...REGIONAL_TASK, { ...REGIONAL_TASK[0], id: 4 }];
        await openEditorForDrag(page, app, closed);
        await page.getByRole('button', { name: 'Add points' }).click();
        await waitForCamera(page);
        let before = await camera(page);
        let [start, , , beside] = await dragPlaces(page, [...REGIONAL_TASK, BESIDE]);
        let touch = await touchscreen(page);
        let opened = [...REGIONAL_TASK, { ...BESIDE, id: 4 }];

        await touch('touchStart', start.circle);
        await touch('touchMove', { x: start.circle.x + 40, y: start.circle.y });
        await touch('touchMove', beside.finger);
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(opened));
        await touch('touchEnd');
        await expect(page.getByRole('button', { name: 'Close task' })).toBeVisible();
        await expect(page.getByRole('button', { name: 'Done' })).toBeVisible();
        await waitForCamera(page);
        await expectSameView(page, before);

        await touch('touchStart', beside.circle);
        await touch('touchMove', { x: beside.circle.x - 40, y: beside.circle.y });
        await touch('touchMove', { ...start.finger, x: start.finger.x + 14 });
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(closed));
        await touch('touchEnd');
        await expect(page.getByRole('button', { name: 'Closed' })).toBeVisible();
        await expect(page.getByRole('button', { name: 'Add points' })).toBeVisible();
      });

      test('moves the map while the finger is near an edge', async ({ page, app }) => {
        await openEditorForDrag(page, app, REGIONAL_TASK);
        let before = await camera(page);
        let [, from] = await dragPlaces(page, REGIONAL_TASK);
        let { right } = await freeMapArea(page);
        let touch = await touchscreen(page);
        await touch('touchStart', from.circle);
        await touch('touchMove', { x: from.circle.x - 40, y: from.circle.y + 40 });
        await touch('touchMove', { x: right - 2, y: from.circle.y + 40 });
        await expect
          .poll(async () => (await camera(page)).center[0])
          .toBeGreaterThan(before.center[0] + 1);
        await page.evaluate(() => history.back());
        await expect(dragBar(page)).toBeHidden();
        await touch('touchEnd');

        // The map stays where the pilot moved it.
        let after = await camera(page);
        await waitForCamera(page);
        await expectSameView(page, after);
        await page.getByRole('button', { name: 'Show the whole task' }).click();
        await waitForCamera(page);
        await expectSameView(page, before);
      });

      test('inserts a point with a drag of the dot on a leg', async ({ page, app }) => {
        await openEditorForDrag(page, app, REGIONAL_TASK);
        let before = await camera(page);
        let [start, first, , to] = await dragPlaces(page, [...REGIONAL_TASK, BESIDE]);
        let dot = middle(start.circle, first.circle);
        let touch = await touchscreen(page);
        let inserted = [REGIONAL_TASK[0], { ...BESIDE, id: 9 }, ...REGIONAL_TASK.slice(1)];

        await touch('touchStart', dot);
        await touch('touchMove', { x: dot.x + 40, y: dot.y });
        await touch('touchMove', to.finger);
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(inserted));
        await expect(dragBar(page)).toContainText('from S');
        await expect(dragBar(page)).toContainText('to 2');
        expect(await app.navigationCommands()).toEqual([]);
        await page.evaluate(() => history.back());
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(REGIONAL_TASK));
        await touch('touchEnd');
        await waitForCamera(page);
        await expectSameView(page, before);

        await touch('touchStart', dot);
        await touch('touchMove', { x: dot.x + 40, y: dot.y });
        await touch('touchMove', to.finger);
        await touch('touchEnd');
        await expect(message(page, 'Point inserted')).toBeVisible();
        await expect(taskSheet(page).getByRole('listitem')).toHaveCount(4);
        expect(await app.navigationCommands()).toEqual([edit(inserted)]);
      });

      test('inserts the waypoint below a dot with a tap', async ({ page, app }) => {
        // In this out-and-return task, both dots are at the same place.
        let points = [REGIONAL_TASK[0], REGIONAL_TASK[1], { ...REGIONAL_TASK[0], id: 4 }];
        await openEditorForDrag(page, app, points, [point(3, 51.5, 9.1)]);
        let [start, first] = await dragPlaces(page, points);
        let dot = middle(start.circle, first.circle);
        await fastDoubleTap(page, dot);
        await expect(message(page, 'Point inserted')).toBeVisible();
        await expect(taskSheet(page)).toBeVisible();
        let names = taskSheet(page).getByRole('listitem').locator('.name');
        await expect(names).toHaveText(['Point 0', 'Point 1', 'Point 3', 'Point 0']);
      });

      test('tells that a dot has no waypoint', async ({ page, app }) => {
        await openEditorForDrag(page, app, REGIONAL_TASK);
        let [start, first] = await dragPlaces(page, REGIONAL_TASK);
        let { x, y } = middle(start.circle, first.circle);
        await page.touchscreen.tap(x, y);
        await expect(message(page, 'No waypoint here, drag the dot')).toBeVisible();
        // In the add mode, there are no dots.
        await page.getByRole('button', { name: 'Add points' }).click();
        await waitForCamera(page);
        [start, first] = await dragPlaces(page, REGIONAL_TASK);
        let dot = middle(start.circle, first.circle);
        await page.touchscreen.tap(dot.x, dot.y);
        await expect(message(page, 'No waypoint here')).toBeVisible();
        expect(await app.navigationCommands()).toEqual([]);
      });

      test('does not zoom with a double tap that starts or ends a preview', async ({
        page,
        app,
      }) => {
        await openEditorForDrag(page, app, REGIONAL_TASK);
        let before = await camera(page);
        let [preview, empty] = await screenPoints(page, [coordinates([BESIDE])[0], [9.2, 50.8]]);
        await fastDoubleTap(page, preview);
        await expect(previewSheet(page)).toBeVisible();
        await waitForCamera(page);
        await expectSameView(page, before);

        await fastDoubleTap(page, empty);
        await expect(taskSheet(page)).toBeVisible();
        await waitForCamera(page);
        await expectSameView(page, before);
      });

      test.describe('late taps', () => {
        test.use({ fakeClock: false });

        test('does not zoom with a late second tap after a preview', async ({ page, app }) => {
          await openEditorForDrag(page, app, REGIONAL_TASK);
          let before = await camera(page);
          let [preview, empty] = await screenPoints(page, [coordinates([BESIDE])[0], [9.2, 50.8]]);
          await page.touchscreen.tap(preview.x, preview.y);
          await expect(previewSheet(page)).toBeVisible();
          await doubleTap(page, empty, { delay: 1500 });
          await expect(taskSheet(page)).toBeVisible();
          await waitForCamera(page);
          await expectSameView(page, before);
        });

        test('ignores a late second tap on a dot', async ({ page, app }) => {
          await openEditorForDrag(page, app, REGIONAL_TASK, [point(3, 51.43, 9)]);
          let [start, first] = await screenPoints(page, coordinates(REGIONAL_TASK));
          await doubleTap(page, middle(start, first), { delay: 1500 });
          await expect(page.getByRole('button', { name: 'Undo' })).toBeEnabled();
          await expect(taskSheet(page)).toBeVisible();
        });
      });

      test('drags the preview to another waypoint in its leg', async ({ page, app }) => {
        let other = point(4, 50.9, 8.9);
        await openEditorForDrag(page, app, REGIONAL_TASK, [BESIDE, other]);
        let before = await camera(page);
        let [from, to] = await dragPlaces(page, [BESIDE, other]);
        let touch = await touchscreen(page);
        let [start, first, finish] = REGIONAL_TASK;
        let route = (...points: TaskPoint[]) => coordinates([start, first, ...points, finish]);
        let drag = async ({ finger }: typeof to) => {
          await touch('touchStart', from.circle);
          await touch('touchMove', { x: from.circle.x - 30, y: from.circle.y + 30 });
          await touch('touchMove', finger);
        };

        await page.touchscreen.tap(from.circle.x, from.circle.y);
        await previewSheet(page).getByRole('button', { name: 'Other leg' }).click();
        await waitForCamera(page);
        await expect.poll(() => mapRoute(page)).toEqual(route(BESIDE));

        await drag(to);
        await expect.poll(() => mapRoute(page)).toEqual(route(other));
        await page.evaluate(() => history.back());
        await expect.poll(() => mapRoute(page)).toEqual(route(BESIDE));
        await touch('touchEnd');
        await expect(previewSheet(page).getByRole('heading')).toHaveText('Point 3');

        await drag(to);
        // This leg does not have the smallest detour for the new place.
        await expect(dragBar(page)).toContainText('from 1');
        await expect(dragBar(page)).toContainText('to F');
        await touch('touchEnd');
        await expect(dragBar(page)).toBeHidden();
        await expect(previewSheet(page).getByRole('heading')).toHaveText('Point 4');
        await expect(previewSheet(page)).toContainText('Between 1 and F');
        await waitForCamera(page);
        await expectSameView(page, before);
        expect(await app.navigationCommands()).toEqual([]);

        await previewSheet(page).getByRole('button', { name: 'Insert' }).click();
        let points = [start, first, { ...other, id: 9 }, finish];
        await expect.poll(() => app.navigationCommands()).toEqual([edit(points)]);
      });

      test('inserts a free point with a drag of a dot or of a preview', async ({ page, app }) => {
        await openEditorForDrag(page, app, REGIONAL_TASK);
        let free = freePoint(9, 51.6, 8.9);
        let [start, first, , from, to] = await dragPlaces(page, [...REGIONAL_TASK, BESIDE, free]);
        let inserted = [REGIONAL_TASK[0], free, ...REGIONAL_TASK.slice(1)];
        let touch = await touchscreen(page);
        let drag = async ({ x, y }: { x: number; y: number }) => {
          await touch('touchStart', { x, y });
          await touch('touchMove', { x: x + 40, y });
          await touch('touchMove', to.finger);
          await touch('touchEnd');
        };

        await page.touchscreen.tap(from.circle.x, from.circle.y);
        await expect(previewSheet(page)).toContainText('Between S and 2');
        await waitForCamera(page);
        await drag(from.circle);
        let header = previewSheet(page).locator('header');
        await expect(header).toContainText(/Free point.*\skm · \d{3}° from Point 3/);
        expect(await sentPoints(app)).toEqual([]);
        await previewSheet(page).getByRole('button', { name: 'Insert' }).click();
        await expect.poll(() => sentPoints(app)).toEqual([approximately(inserted)]);

        await page.getByRole('button', { name: 'Undo' }).click();
        await waitForCamera(page);
        await drag(middle(start.circle, first.circle));
        await expect(message(page, 'Point inserted')).toBeVisible();
        expect((await sentPoints(app)).at(-1)).toEqual(approximately(inserted));
      });

      test('ends the preview with the drag of a task point', async ({ page, app }) => {
        let other = point(4, 50.9, 8.9);
        await openEditorForDrag(page, app, REGIONAL_TASK, [BESIDE, other]);
        let [, from, , preview, to] = await dragPlaces(page, [...REGIONAL_TASK, BESIDE, other]);
        let touch = await touchscreen(page);
        await page.touchscreen.tap(preview.circle.x, preview.circle.y);
        await expect(previewSheet(page)).toBeVisible();
        await waitForCamera(page);
        let sheetTop = async () => (await taskSheet(page).boundingBox())!.y;
        let lowest = (await settledBox(previewSheet(page))).y;

        await touch('touchStart', from.circle);
        await touch('touchMove', { x: from.circle.x - 30, y: from.circle.y });
        await touch('touchMove', to.finger);
        let moved = [REGIONAL_TASK[0], { ...other, id: 1 }, REGIONAL_TASK[2]];
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(moved));
        await expect(dragBar(page)).toContainText('from S');
        // A higher sheet would cover the map below the finger.
        expect(Math.abs((await settledBox(taskSheet(page))).y - lowest)).toBeLessThan(10);

        await touch('touchEnd');
        await expect(message(page, 'Point moved')).toBeVisible();
        await expect.poll(sheetTop).toBe(name === 'portrait' ? 380 : lowest);
        await expectInFreeMapArea(page, moved);
        expect(await app.navigationCommands()).toEqual([edit(moved)]);
      });

      test('does not move a point after a tap that slips', async ({ page, app }) => {
        await openEditorForDrag(page, app, REGIONAL_TASK);
        let [, { circle }] = await dragPlaces(page, REGIONAL_TASK);
        let touch = await touchscreen(page);
        await waitForClicks(page, 1, async () => {
          await touch('touchStart', circle);
          await touch('touchMove', { x: circle.x, y: circle.y - 14 });
          await touch('touchEnd');
        });
        await expect(taskSheet(page)).toBeVisible();
        expect(await app.navigationCommands()).toEqual([]);
        await expect(message(page, /Point moved|No waypoint/)).toHaveCount(0);
      });

      test('makes no free point after a tap that slips', async ({ page, app }) => {
        let points = [REGIONAL_TASK[0], freePoint(1, 51.5, 9.6), REGIONAL_TASK[2]];
        await openEditorForDrag(page, app, points, []);
        let [start, free] = await dragPlaces(page, points);
        let touch = await touchscreen(page);
        let slip = async ({ x, y }: { x: number; y: number }, way: number) => {
          await touch('touchStart', { x, y });
          await touch('touchMove', { x: x + way, y });
          await touch('touchEnd');
        };

        // The browser sends a click after this short way, but it does not open the details.
        await waitForClicks(page, 1, () => slip(free.circle, 14));
        await expect(taskSheet(page)).toBeVisible();
        await slip(middle(start.circle, free.circle), 39);
        await expect(message(page, 'No waypoint here')).toBeVisible();
        await expect.poll(() => mapRoute(page)).toEqual(coordinates(points));
        expect(await app.navigationCommands()).toEqual([]);

        // With a longer way, the pilot can also move it by less than the snap distance.
        await touch('touchStart', free.circle);
        await touch('touchMove', { x: free.circle.x + 41, y: free.circle.y });
        await touch('touchMove', { x: free.finger.x + 10, y: free.finger.y });
        await touch('touchEnd');
        await expect(message(page, 'Point moved')).toBeVisible();
        expect(await sentPoints(app)).toHaveLength(1);
      });
    });

    test('adds a point by its name and returns to the list', async ({ page, app }) => {
      await openEditorWithWaypoints(page, app, LARGE_TASK);
      let bounds = await settledBox(taskSheet(page));
      await openSearch(page);
      let sheet = searchSheet(page);
      let search = sheet.getByRole('searchbox', { name: 'Find a waypoint' });
      await expect(search).toBeFocused();
      let sheetHeight = async () => (await sheet.boundingBox())!.height;
      await expect.poll(sheetHeight).toBe(viewport.height - sheetMargin);

      // The on-screen keyboard makes the page lower.
      await page.setViewportSize({ ...viewport, height: heightWithKeyboard });
      await expect.poll(sheetHeight).toBe(heightWithKeyboard - sheetMargin);
      await search.fill('1 point');
      await expect(search).toBeInViewport({ ratio: 1 });
      let result = sheet.getByRole('button', { name: 'Point 1' });
      await expect(result).toBeInViewport({ ratio: 1 });
      await result.click();
      await page.setViewportSize(viewport);

      let target = { ...point(1, 50.823, 6.191).target };
      expect(await app.navigationCommands()).toEqual([edit([...LARGE_TASK, { id: 9, target }])]);
      await expect(taskSheet(page).getByRole('listitem')).toHaveCount(4);
      await expect.poll(() => taskSheet(page).boundingBox()).toEqual(bounds);
      await expect(message(page, 'Point added')).toBeVisible();
    });

    test('opens another task from the list and shows it on the map', async ({ page, app }) => {
      await openEditor(page, app, REGIONAL_TASK);
      await removePoint(page, 1);
      let [first, , last] = REGIONAL_TASK;
      await emitTask(app, [first, last]);
      await emitOtherTasks(app, { other: LARGE_TASK });
      await passTapLock(page);
      await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
      let rows = taskListSheet(page).getByRole('listitem');
      await expect(rows).toHaveCount(2);
      await expect(rows.nth(0)).toContainText('Active');
      await passTapLock(page);
      await rows.nth(1).getByRole('button').first().click();
      expect((await app.navigationCommands()).at(-1)).toEqual(['openTask', 'other']);
      // The list stays until the core publishes the task.
      await expect(taskListSheet(page)).toBeVisible();

      await emitTask(app, LARGE_TASK, { id: 'other' });
      await emitOtherTasks(app, { [TASK_ID]: [first, last] });
      await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
      await expect.poll(() => mapRoute(page)).toEqual(coordinates(LARGE_TASK));
      await expectInFreeMapArea(page, LARGE_TASK);
      // The steps of the other task are gone.
      await expect(page.getByRole('button', { name: 'Undo' })).toHaveCount(0);
    });

    test('names a task of the list above the on-screen keyboard', async ({ page, app }) => {
      await openEditor(page, app, REGIONAL_TASK);
      await emitOtherTasks(app, { other: LARGE_TASK });
      await passTapLock(page);
      await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
      await passTapLock(page);
      let list = taskListSheet(page);
      await list.getByRole('listitem').nth(1).getByRole('button', { name: /^Edit/ }).click();
      // The error is above the field and takes space.
      await app.emit({ topic: 'taskSaveFailed', value: true });
      let sheet = page.getByRole('region', { name: 'Edit task', exact: true });
      let field = sheet.getByRole('textbox', { name: 'Name' });
      await field.click();
      await page.setViewportSize({ ...viewport, height: heightWithKeyboard });
      await expectFullHeight(sheet, heightWithKeyboard);
      await expect(field).toBeInViewport({ ratio: 1 });

      // The system Back closes only the page of the task, and the typed name is not lost.
      await field.fill('Task B');
      await page.goBack();
      expect(await app.navigationCommands()).toEqual([['renameTask', 'other', 'Task B']]);
      await expect(list.getByRole('listitem')).toHaveCount(2);
      await page.goBack();
      await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
    });

    test('removes the only task and brings it back', async ({ page, app }) => {
      await openEditor(page, app, REGIONAL_TASK);
      await removePoint(page, 1);
      let [first, , last] = REGIONAL_TASK;
      await emitTask(app, [first, last]);
      await passTapLock(page);
      await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
      let list = taskListSheet(page);
      await passTapLock(page);
      await list.getByRole('button', { name: /^Edit/ }).click();
      let sheet = page.getByRole('region', { name: 'Edit task', exact: true });
      await passTapLock(page);
      await sheet.getByRole('button', { name: 'Remove' }).click();
      await emitTask(app, [], { id: 'empty' });

      // The list stays open, because it has the undo button.
      let row = list.getByRole('listitem');
      await expect(row).toContainText('removed');
      // The undo for the points would be next to it in landscape.
      await expect(page.getByRole('button', { name: 'Undo', exact: true })).toHaveCount(0);
      await passTapLock(page);
      await list.getByRole('button', { name: /^Undo/ }).click();
      await emitOtherTasks(app, { [TASK_ID]: [first, last] });
      await expect(row.getByRole('button', { name: /^Edit/ })).toBeVisible();
      await expect(row).not.toContainText('Active');
      let commands = (await app.navigationCommands()).slice(1);
      expect(commands).toEqual([
        ['removeTask', TASK_ID],
        ['undoTaskRemoval', TASK_ID],
      ]);

      // The empty task is still open.
      await list.getByRole('button', { name: 'Back', exact: true }).click();
      await expect(taskSheet(page).getByRole('button', { name: 'Tasks' })).toBeVisible();
      await expect(taskSheet(page).getByRole('listitem')).toHaveCount(0);
    });

    test('starts a new task with the next taps on the map', async ({ page, app }) => {
      await openEditorForDrag(page, app, REGIONAL_TASK);
      await passTapLock(page);
      await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
      await passTapLock(page);
      await taskListSheet(page).getByRole('button', { name: 'New task' }).click();
      await emitTask(app, [], { id: 'new' });
      await emitOtherTasks(app, { [TASK_ID]: REGIONAL_TASK });

      await expect(message(page, 'Tap where you start')).toBeVisible();
      await expect(taskSheet(page).getByRole('button', { name: 'Tasks' })).toBeVisible();
      await page.evaluate(() => {
        window.__updraftApp!.mapState.map!.jumpTo({ center: [9, 51.2], zoom: 6.1 });
      });
      await waitForWaypoints(page);
      await tapMap(page, coordinates(REGIONAL_TASK)[0]);
      await expect(message(page, 'Tap the next point')).toBeVisible();
      let commands = await app.navigationCommands();
      expect(commands.map(([name]) => name)).toEqual(['openNewTask', 'changeTask']);
      expect(commands[1][1]).toBe('new');
    });

    test('changes the rules beside the map and shows the new zones', async ({ page, app }) => {
      await openEditor(page, app, LARGE_TASK);
      await waitForCamera(page);
      let before = await camera(page);
      await expect(rulesRow(page)).toHaveText('Rules Racing · DAeC SWO');
      await rulesRow(page).click();
      let sheet = rulesSheet(page);
      let bounds = await settledBox(sheet);
      expect(bounds.height).toBeLessThan(viewport.height);
      await waitForCamera(page);
      await expectSameView(page, before);

      // A drag must not move a point while the pilot looks at the zones.
      let hasDots = () => page.evaluate(() => window.__updraftApp!.mapState.showLegDots);
      expect(await hasDots()).toBe(false);
      let [{ x, y }] = await screenPoints(page, coordinates(LARGE_TASK));
      await page.mouse.move(x, y);
      await page.mouse.down();
      await page.mouse.move(x + 60, y + 20, { steps: 5 });
      await page.mouse.up();
      expect(await app.navigationCommands()).toEqual([]);

      await sheet.getByText('AAT', { exact: true }).click();
      await expect.poll(() => app.navigationCommands()).toEqual([edit(LARGE_TASK, AAT_RULES)]);
      await emitTask(app, LARGE_TASK, { rules: AAT_RULES, zones: AAT_ZONES });
      await expect(message(page, 'Rules changed')).toBeVisible();
      await sheet.getByRole('button', { name: 'Back', exact: true }).click();
      await expect(rulesRow(page)).toHaveText('Rules AAT · 3:00 h');
      let turnpoint = taskSheet(page).getByRole('listitem').nth(1);
      await expect(turnpoint).toContainText('Cylinder 20 km');

      await page.getByRole('button', { name: 'Undo' }).click();
      await expect(rulesRow(page)).toHaveText('Rules Racing · DAeC SWO');
      await expect(message(page, 'Undone: Rules changed')).toBeVisible();
    });

    test('keeps the typed minimum time above the on-screen keyboard', async ({ page, app }) => {
      await openEditor(page, app, []);
      await emitTask(app, LARGE_TASK, { rules: AAT_RULES, zones: AAT_ZONES });
      await rulesRow(page).click();
      // The error is above the time and takes space.
      await app.emit({ topic: 'taskSaveFailed', value: true });
      let time = rulesSheet(page).getByRole('textbox', { name: 'Minimum time' });
      await time.click();
      await page.setViewportSize({ ...viewport, height: heightWithKeyboard });
      await expectFullHeight(rulesSheet(page), heightWithKeyboard);
      await expect(time).toBeInViewport({ ratio: 1 });

      await time.fill('230');
      await page.keyboard.press('Enter');
      await expect(time).toHaveValue('2:30');
      let rules = { ...AAT_RULES, minimumMinutes: 150 };
      expect(await app.navigationCommands()).toEqual([edit(LARGE_TASK, rules)]);
    });

    test('keeps the typed minimum finish height above the on-screen keyboard', async ({
      page,
      app,
    }) => {
      await openEditor(page, app, LARGE_TASK);
      await rulesRow(page).click();
      let height = rulesSheet(page).getByRole('textbox', { name: 'Min. finish height' });
      await height.click();
      // The keyboard opens after the sheet has its full height.
      await expectFullHeight(rulesSheet(page), viewport.height);
      await page.setViewportSize({ ...viewport, height: heightWithKeyboard });
      await expectFullHeight(rulesSheet(page), heightWithKeyboard);
      await expect(height).toBeInViewport({ ratio: 1 });

      await height.fill('550');
      await page.keyboard.press('Enter');
      let rules = { ...RACING_RULES, minimumFinishHeightMeters: 550 };
      await expect.poll(() => app.navigationCommands()).toEqual([edit(LARGE_TASK, rules)]);
      await emitTask(app, LARGE_TASK, { rules });
      await expect(height).toHaveValue('550');
    });

    test('changes the zone of a point and shows it on the map', async ({ page, app }) => {
      await openEditor(page, app, LARGE_TASK);
      await waitForCamera(page);
      let before = await camera(page);
      let [start, turnpoint, finish] = LARGE_TASK;
      let withZone = (zone: Zone) => edit([start, { ...turnpoint, zone }, finish]);
      let [, position] = coordinates(LARGE_TASK);
      let zoom = async () => (await camera(page)).zoom;

      await openZone(page, 1);
      let sheet = zoneSheet(page);
      expect((await settledBox(sheet)).height).toBeLessThan(viewport.height);
      await expectInMiddleOfFreeMapArea(page, position, sheet);
      await waitForCamera(page);
      let zoneZoom = await zoom();
      expect(zoneZoom).toBeGreaterThan(before.zoom + 2);

      // The map keeps its zoom up to twice the radius, so that the pilot sees the change.
      await sheet.getByRole('button', { name: 'Increase Radius' }).click();
      await sheet.getByRole('button', { name: 'Increase Radius' }).click();
      await expect(message(page, 'Zone changed')).toBeVisible();
      await waitForCamera(page);
      expect(await zoom()).toBeCloseTo(zoneZoom, 6);
      await sheet.getByText('Cylinder', { exact: true }).click();
      await waitForCamera(page);
      expect(await zoom()).toBeGreaterThan(zoneZoom + 1);
      await expectInMiddleOfFreeMapArea(page, position, sheet);
      let [larger, largest] = [15_000, 20_000].map((r1Meters) => ({ ...DAEC_KEYHOLE, r1Meters }));
      for (let zone of [larger, largest]) {
        await emitTask(app, [start, { ...turnpoint, zone }, finish]);
      }
      await expect
        .poll(() => app.navigationCommands())
        .toEqual([larger, largest, zoneFixture()].map(withZone));

      await page.getByRole('button', { name: 'Undo' }).click();
      await expect(message(page, 'Undone: Zone changed')).toBeVisible();
      await expect(sheet.getByText('Custom Keyhole')).toBeVisible();
      await sheet.getByRole('button', { name: 'Back', exact: true }).click();
      await expect(pointSheet(page)).toContainText('Custom Keyhole');
      await waitForCamera(page);
      await expectSameView(page, before);
    });

    test('keeps the typed radius above the on-screen keyboard', async ({ page, app }) => {
      await openEditor(page, app, LARGE_TASK);
      await openZone(page, 1);
      let radius = zoneSheet(page).getByRole('textbox', { name: 'Inner cylinder' });
      await radius.click();
      await page.setViewportSize({ ...viewport, height: heightWithKeyboard });
      await expectFullHeight(zoneSheet(page), heightWithKeyboard);
      await expect(radius).toBeInViewport({ ratio: 1 });

      await radius.fill('0.75');
      await page.keyboard.press('Enter');
      await expect(radius).toHaveValue('0.75');
    });
  });
}

test('opens a task from an empty one and ends the add mode', async ({ page, app }) => {
  await openAddMode(page, app);
  await expect(taskSheet(page).getByRole('button', { name: 'Tasks' })).toHaveCount(0);
  await emitOtherTasks(app, { other: REGIONAL_TASK });
  await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
  await taskListSheet(page).getByRole('listitem').getByRole('button').first().click();
  await emitTask(app, REGIONAL_TASK, { id: 'other' });

  await expect(taskSheet(page).getByRole('button', { name: 'Add points' })).toBeVisible();
  await expect(page.getByText('Tap where you start')).toHaveCount(0);
  // The sheet has the height from before the add mode.
  await expect(taskSheet(page).getByRole('button', { name: 'Rules' })).toBeInViewport();
});

test('opens the task at takeoff from an empty one without other tasks', async ({ page, app }) => {
  await openAddMode(page, app);
  let common = { rules: RACING_RULES, zones: RACING_ZONES, nextId: 9 };
  let atTakeoff = { id: TASK_ID, points: REGIONAL_TASK, ...common };
  await emitTask(app, [], { atTakeoff });
  await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
  await taskListSheet(page)
    .getByRole('button', { name: /^Task at takeoff/ })
    .click();
  expect(await app.navigationCommands()).toEqual([['copyTaskAtTakeoff']]);

  await emitTask(app, REGIONAL_TASK, { id: 'copy', atTakeoff });
  await expect(taskListSheet(page)).toHaveCount(0);
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
  await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
  await expect(taskListSheet(page).getByRole('listitem')).toHaveCount(1);
  await expect(taskListSheet(page).getByText('Task at takeoff')).toHaveCount(0);
});

test('names and copies the open task, and shows the points of the copy', async ({ page, app }) => {
  await openEditor(page, app, REGIONAL_TASK);
  await passTapLock(page);
  await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
  await passTapLock(page);
  await taskListSheet(page).getByRole('button', { name: /^Edit/ }).click();
  let sheet = page.getByRole('region', { name: 'Edit task', exact: true });
  await sheet.getByRole('textbox', { name: 'Name' }).fill('Task A');
  await sheet.getByRole('button', { name: 'Copy' }).click();
  await expect
    .poll(() => app.navigationCommands())
    .toEqual([
      ['renameTask', TASK_ID, 'Task A'],
      ['copyTask', TASK_ID],
    ]);
  // The page stays until the core publishes the copy.
  await expect(sheet).toBeVisible();

  await emitTask(app, REGIONAL_TASK, { id: 'copy', name: 'Task A (2)' });
  await emitOtherTasks(app, { [TASK_ID]: REGIONAL_TASK });
  let heading = taskSheet(page).getByRole('heading', { level: 1 });
  await expect(heading).toHaveText(/^Task A \(2\)/);
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
});

test('opens a new task instead of a named task that lost its points', async ({ page, app }) => {
  await openAddMode(page, app);
  await emitTask(app, [], { name: 'Task A' });
  await emitOtherTasks(app, { other: REGIONAL_TASK });
  let heading = taskSheet(page).getByRole('heading', { level: 1 });
  await expect(heading).toHaveText('Task A');
  await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
  await passTapLock(page);
  await taskListSheet(page).getByRole('button', { name: 'New task' }).click();
  expect(await app.navigationCommands()).toEqual([['openNewTask']]);
});

test('keeps the end of the list of tasks after a return from the page of a task', async ({
  page,
  app,
}) => {
  await openEditor(page, app, REGIONAL_TASK);
  let ids = Array.from({ length: 12 }, (_, index) => `other ${index}`);
  await emitOtherTasks(app, Object.fromEntries(ids.map((id) => [id, LARGE_TASK])));
  await passTapLock(page);
  await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
  let last = taskListSheet(page).getByRole('listitem').last();
  await last.evaluate((row) => row.scrollIntoView({ block: 'end' }));
  // The sheet gets the new scroll position with the next frame, and its header is then lower.
  await expect(taskListSheet(page)).toHaveClass(/compact/);
  await passTapLock(page);
  let before = await settledBox(last);
  await last.getByRole('button', { name: /^Edit/ }).click();
  await passTapLock(page);
  await page.getByRole('button', { name: 'Back', exact: true }).click();
  await expect.poll(() => settledBox(last)).toEqual(before);
});

test('keeps the undo of a removal until the pilot leaves the list', async ({ page, app }) => {
  await openEditor(page, app, REGIONAL_TASK);
  await emitOtherTasks(app, { first: LARGE_TASK, second: LARGE_TASK });
  await passTapLock(page);
  let list = taskListSheet(page);
  let openList = () => taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
  await openList();
  let rows = list.getByRole('listitem');
  let sheet = page.getByRole('region', { name: 'Edit task', exact: true });
  await rows.nth(1).getByRole('button', { name: /^Edit/ }).click();
  let remove = sheet.getByRole('button', { name: 'Remove' });
  let { x, y, width, height } = await settledBox(remove);
  let place = [x + width / 2, y + height / 2] as const;
  // The second tap would open the task below the button.
  await withPausedClock(page, async () => {
    await page.mouse.click(...place);
    await page.mouse.click(...place);
    await emitOtherTasks(app, { second: LARGE_TASK });
    await page.mouse.click(...place);
  });
  await expect(rows).toHaveCount(3);
  expect(await app.navigationCommands()).toEqual([['removeTask', 'first']]);

  let undo = list.getByRole('button', { name: /^Undo/ });
  await passTapLock(page);
  await rows.getByRole('button', { name: /^Edit/ }).first().click();
  await sheet.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(undo).toHaveCount(1);
  await passTapLock(page);
  await list.getByRole('button', { name: 'Back', exact: true }).click();
  await passTapLock(page);
  await openList();
  await expect(rows).toHaveCount(2);
  await expect(undo).toHaveCount(0);
});

test('ignores the second tap of a double tap that opens a task', async ({ page, app }) => {
  await openEditor(page, app, REGIONAL_TASK);
  await emitOtherTasks(app, { other: LARGE_TASK });
  await passTapLock(page);
  await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
  let row = taskListSheet(page).getByRole('listitem').nth(1);
  let { x, y, width, height } = await settledBox(row);
  let place = [x + width / 2, y + height / 2] as const;
  await withPausedClock(page, async () => {
    await page.mouse.click(...place);
    await page.mouse.click(...place);
    await emitTask(app, LARGE_TASK, { id: 'other' });
    await page.mouse.click(...place);
  });

  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
  await expect(pointSheet(page)).toHaveCount(0);
  expect(await app.navigationCommands()).toEqual([['openTask', 'other']]);
});

test('Back closes the list of tasks first, and a tap on the open task too', async ({
  page,
  app,
}) => {
  await openEditor(page, app, REGIONAL_TASK);
  await openPoint(page, 1);
  await page.goBack();
  await expect(taskSheet(page)).toBeVisible();
  await passTapLock(page);
  await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
  await expect(taskListSheet(page)).toBeVisible();
  await page.goBack();
  await expect(taskSheet(page)).toBeVisible();

  await passTapLock(page);
  await taskSheet(page).getByRole('button', { name: 'Tasks' }).click();
  await passTapLock(page);
  await taskListSheet(page).getByRole('button', { name: 'Active' }).click();
  await expect(taskSheet(page)).toBeVisible();
  expect(await app.navigationCommands()).toEqual([]);
});

test('lowers the sheet for a new task also when the add mode was active before', async ({
  page,
  app,
}) => {
  await openEditor(page, app, REGIONAL_TASK);
  await page.getByRole('button', { name: 'Add points' }).click();
  let lowest = (await settledBox(taskSheet(page))).height;
  let resize = page.getByRole('button', { name: 'Resize panel' });
  await resize.click();
  await resize.click();
  await taskSheet(page).getByRole('button', { name: 'New task' }).click();
  await emitTask(app, [], { id: 'new' });

  await expect(message(page, 'Tap where you start')).toBeVisible();
  await expect.poll(async () => (await taskSheet(page).boundingBox())?.height).toBe(lowest);
});

test('ignores the second tap of a double tap that opens the rules', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  // The page has the choice of the type at the place of the row.
  let { x, y, width, height } = await settledBox(rulesRow(page));
  for (let part of [0.25, 0.75]) {
    await fastDoubleTap(page, { x: x + width * part, y: y + height / 2 });
    await expect(rulesSheet(page)).toBeVisible();
    await passTapLock(page);
    await rulesSheet(page).getByRole('button', { name: 'Back', exact: true }).click();
    await expect(taskSheet(page)).toBeVisible();
  }
  expect(await app.navigationCommands()).toEqual([]);
});

test('ignores the second tap of a double tap that opens or resets the zone', async ({
  page,
  app,
}) => {
  await openEditor(page, app, LARGE_TASK);
  await openPoint(page, 1);
  let center = async (button: Locator) => {
    let { x, y, width, height } = await settledBox(button);
    return { x: x + width / 2, y: y + height / 2 };
  };
  await fastDoubleTap(page, await center(pointSheet(page).getByRole('button', { name: 'Zone' })));
  await expect(zoneSheet(page)).toBeVisible();
  await passTapLock(page);
  expect(await app.navigationCommands()).toEqual([]);

  // After the reset, the buttons for the radius of the keyhole are at the place of this button.
  await zoneSheet(page).getByText('Cylinder', { exact: true }).click();
  let more = await center(zoneSheet(page).getByRole('button', { name: 'Increase Radius' }));
  let reset = await center(page.getByRole('button', { name: 'Use zone of the rules' }));
  await fastDoubleTap(page, { x: more.x, y: reset.y });
  await expect(zoneSheet(page)).toContainText('10 km Keyhole');
});

test('ignores the second tap of a double tap on a field that raises the page', async ({
  page,
  app,
}) => {
  await page.setViewportSize({ width: 360, height: 780 });
  await openEditor(page, app, LARGE_TASK);
  await openZone(page, 1);
  let sheet = zoneSheet(page);
  await sheet.getByText('Custom', { exact: true }).click();
  await sheet.getByRole('button', { name: 'Increase Outer radius' }).click();
  await expect(sheet).toContainText('Custom Keyhole');

  let field = sheet.getByRole('textbox', { name: 'Outer radius' });
  let { x, y, width, height } = await settledBox(field);
  let place = { x: x + width / 2, y: y + height / 2 };
  await withPausedClock(page, async () => {
    await waitForClicks(page, 1, () => tap(page, place));
    // The editor starts to ignore taps with a timer.
    await page.clock.runFor(300);
    // At full height, "Use zone of the rules" is at the place of the field.
    await expect.poll(async () => (await settledBox(sheet)).height).toBe(780 - 24);
    await waitForClicks(page, 1, () => tap(page, place));
  });
  await expect(sheet).toContainText('Custom Keyhole');
  await expect(sheet.getByRole('radio', { name: 'Fixed' })).not.toBeChecked();
});

test('keeps the map that the pilot moved while the page for the zone is open', async ({
  page,
  app,
}) => {
  await openEditor(page, app, LARGE_TASK);
  await openZone(page, 1);
  await waitForCamera(page);
  let { width } = page.viewportSize()!;
  await page.mouse.move(width / 2, 60);
  await page.mouse.down();
  await page.mouse.move(width / 2 + 80, 120, { steps: 5 });
  await page.mouse.up();
  await waitForCamera(page);
  let moved = await camera(page);
  let showAll = page.getByRole('button', { name: 'Show the whole task' });
  await expect(showAll).toBeHidden();

  await zoneSheet(page).getByText('Cylinder', { exact: true }).click();
  await waitForCamera(page);
  await expectSameView(page, moved);
  await zoneSheet(page).getByRole('button', { name: 'Back', exact: true }).click();
  await waitForCamera(page);
  await expectSameView(page, moved);
  await showAll.click();
  await expectInFreeMapArea(page, [LARGE_TASK[0]], pointSheet(page));
});

test('Back closes the page for the zone first, and a removed point closes it too', async ({
  page,
  app,
}) => {
  await openEditor(page, app, LARGE_TASK);
  await openZone(page, 1);
  await page.goBack();
  await expect(pointSheet(page)).toBeVisible();

  await passTapLock(page);
  await pointSheet(page).getByRole('button', { name: 'Zone' }).click();
  await expect(zoneSheet(page)).toBeVisible();
  await emitTask(app, [LARGE_TASK[0], LARGE_TASK[2]]);
  await expect(taskSheet(page)).toBeVisible();
});

test('closes the rules with Back and with a tap on the map', async ({ page, app }) => {
  await openAddMode(page, app);
  let resize = page.getByRole('button', { name: 'Resize panel' });
  await resize.click();
  await resize.click();
  await rulesRow(page).click();
  await rulesSheet(page).getByText('AAT', { exact: true }).click();
  await page.goBack();
  await expect(taskSheet(page)).toBeVisible();
  await expect(rulesRow(page)).toHaveText('Rules AAT · 3:00 h');

  await passTapLock(page);
  await rulesRow(page).click();
  await expect(rulesSheet(page)).toBeVisible();
  await waitForCamera(page);
  let [start] = coordinates(REGIONAL_TASK);
  await page.evaluate((center) => window.__updraftApp!.mapState.map!.jumpTo({ center }), start);
  await tapMap(page, start);
  await expect(taskSheet(page)).toBeVisible();
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(1);
  await expect(rulesRow(page)).toHaveText('Rules AAT · 3:00 h');
});

test('follows the glider again after the editor closes', async ({ page, app }) => {
  let before = await openEditor(page, app, LARGE_TASK);
  await waitForCamera(page);
  let hasLabels = () =>
    page.evaluate(() => {
      let map = window.__updraftApp!.mapState.map!;
      return map.getLayersOrder().includes('task-point-circles');
    });
  expect(await hasLabels()).toBe(true);
  let fitted = await camera(page);
  await app.emitInstruments(MOVED_OWNSHIP);
  // The ownship moves the map only with a later frame.
  await page.clock.runFor(100);
  await waitForCamera(page);
  expect(await camera(page)).toEqual(fitted);

  await dragMap(page);
  await page.goBack();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect.poll(() => camera(page)).toEqual({ ...before, center: [6.22, 50.84] });
  expect(await hasLabels()).toBe(false);
});

test('restores a map that did not follow the glider', async ({ page, app }) => {
  await app.open('/');
  await app.emitInstruments(OWNSHIP);
  await emitTask(app, LARGE_TASK);
  await app.emit({ topic: 'taskSaveFailed', value: true });
  await expect.poll(async () => (await camera(page)).center).toEqual([6.2, 50.83]);
  await page.mouse.move(100, 200);
  await page.mouse.down();
  await page.mouse.move(150, 260, { steps: 5 });
  await page.mouse.up();
  await waitForCamera(page);
  await page.evaluate(() => window.__updraftApp!.mapState.map!.setPitch(50));
  let before = await camera(page);
  expect(before).toMatchObject({ followMode: false, pitch: 50 });

  await page.getByRole('link', { name: 'The task change failed or was not saved.' }).click();
  await expectInFreeMapArea(page, LARGE_TASK);
  // A tilted map would show the places of the taps at other distances.
  expect(await camera(page)).toMatchObject({ pitch: 0, maxPitch: 0 });
  await page.goBack();
  await expect.poll(() => camera(page)).toEqual(before);
});

test('keeps the middle of the map after a rotation when the pilot moved it', async ({
  page,
  app,
}) => {
  await openEditor(page, app, LARGE_TASK);
  await dragMap(page);
  let { center } = await camera(page);
  await page.setViewportSize(LANDSCAPE);
  await expectInMiddleOfFreeMapArea(page, center as [number, number]);
  await page.setViewportSize(PORTRAIT);
  await expectInMiddleOfFreeMapArea(page, center as [number, number]);
});

test('centers the glider when its first position arrives in the editor', async ({ page, app }) => {
  await app.open('/task');
  await waitForCamera(page);
  await app.emitInstruments(MOVED_OWNSHIP);
  await expectInMiddleOfFreeMapArea(page, [6.22, 50.84]);

  await waitForCamera(page);
  let before = await camera(page);
  await app.emitInstruments(OWNSHIP);
  // The ownship moves the map only with a later frame.
  await page.clock.runFor(100);
  await waitForCamera(page);
  expect(await camera(page)).toEqual(before);
});

test('shows the complete task after an edit until the pilot moves the map', async ({
  page,
  app,
}) => {
  await openEditor(page, app, LARGE_TASK.slice(0, 2));
  await expectInFreeMapArea(page, LARGE_TASK.slice(0, 2));
  await emitTask(app, LARGE_TASK);
  await expectInFreeMapArea(page, LARGE_TASK);

  await dragMap(page);
  let moved = await camera(page);
  await removePoint(page, 0);
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(2);
  await waitForCamera(page);
  expect(await camera(page)).toEqual(moved);

  await page.getByRole('button', { name: 'Show the whole task' }).click();
  await expectInFreeMapArea(page, LARGE_TASK.slice(1));
  await expect(page.getByRole('button', { name: 'Show the whole task' })).toBeHidden();
});

test('shows an edit on the map before the core publishes it', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  await removePoint(page, 0);
  await expect.poll(() => mapRoute(page)).toEqual(coordinates(LARGE_TASK.slice(1)));
});

test('changes the order with the mouse and keeps the sheet height', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  await waitForCamera(page);
  let bounds = await taskSheet(page).boundingBox();
  let start = await handle(page, 1);
  let end = await handle(page, 0);
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move(end.x, end.y, { steps: 5 });
  let [first, second, third] = LARGE_TASK;
  await expect.poll(() => mapRoute(page)).toEqual(coordinates([second, first, third]));
  expect(await taskSheet(page).boundingBox()).toEqual(bounds);

  // Back closes the editor and must not change the task.
  await page.goBack();
  await expect(taskSheet(page)).toBeHidden();
  await page.mouse.up();
  expect(await app.navigationCommands()).toEqual([]);
  await expect.poll(() => mapRoute(page)).toEqual(coordinates(LARGE_TASK));
});

test('moves the last point of a shared circle, or the one with open details', async ({
  page,
  app,
}) => {
  let closed = [...REGIONAL_TASK, { ...REGIONAL_TASK[0], id: 4 }];
  await openEditorForDrag(page, app, closed);
  let drag = async () => {
    await waitForCamera(page);
    let [{ circle }, , , { finger }] = await dragPlaces(page, [...REGIONAL_TASK, BESIDE]);
    await page.mouse.move(circle.x, circle.y);
    await page.mouse.down();
    await page.mouse.move(circle.x + 40, circle.y);
    await page.mouse.move(finger.x, finger.y);
    await page.mouse.up();
  };

  await openPoint(page, 1);
  await drag();
  let opened = [...REGIONAL_TASK, { ...BESIDE, id: 4 }];
  await expect.poll(() => mapRoute(page)).toEqual(coordinates(opened));
  // The drag changed another point than the one with the details.
  await expect(taskSheet(page)).toBeVisible();
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect.poll(() => mapRoute(page)).toEqual(coordinates(closed));

  await openPoint(page, 0);
  await drag();
  opened = [{ ...BESIDE, id: 0 }, ...closed.slice(1)];
  await expect.poll(() => mapRoute(page)).toEqual(coordinates(opened));
  await expect(pointSheet(page).locator('.identity')).toContainText('Point 3');
});

test('previews another waypoint or opens a point with the next tap', async ({ page, app }) => {
  let other = point(4, 51.2, 10.3);
  await openEditorForDrag(page, app, REGIONAL_TASK, [BESIDE, other]);
  let places = coordinates([BESIDE, other, REGIONAL_TASK[1]]);
  let heading = previewSheet(page).getByRole('heading');

  await tapMap(page, places[0]);
  await expect(heading).toHaveText('Point 3');
  await previewSheet(page).getByRole('button', { name: 'Other leg' }).click();
  await tapMap(page, places[1]);
  await expect(heading).toHaveText('Point 4');
  await expect(previewSheet(page)).toContainText('Between 1 and F');

  // A tap on the preview has no effect.
  await passTapLock(page);
  await tapMap(page, places[1]);
  await expect(heading).toHaveText('Point 4');

  await tapMap(page, places[2]);
  await expect(pointSheet(page).locator('.identity')).toContainText('Turnpoint 1');
  await expect(pointSheet(page).locator('.identity')).toContainText('Point 1');
  await expect.poll(() => mapRoute(page)).toEqual(coordinates(REGIONAL_TASK));

  // The preview replaces the details, and the list comes back after it.
  await tapMap(page, places[0]);
  await expect(heading).toHaveText('Point 3');
  await page.goBack();
  await expect(taskSheet(page)).toBeVisible();
  await expect(page).toHaveURL((url) => url.pathname === '/task');
  expect(await app.navigationCommands()).toEqual([]);
});

test('shows the list with the new point in a higher sheet', async ({ page, app }) => {
  await openEditorForDrag(page, app, REGIONAL_TASK);
  let height = async (sheet: Locator) => (await sheet.boundingBox())!.height;
  await expect.poll(() => height(taskSheet(page))).toBe(464);
  await tapMap(page, coordinates([BESIDE])[0]);
  await expect.poll(() => height(previewSheet(page))).toBeLessThan(250);

  // The list has the new point, and a tap on another row opens its details.
  await previewSheet(page).getByRole('button', { name: 'Resize panel' }).click();
  await expect.poll(() => height(previewSheet(page))).toBe(464);
  await expect(async () => {
    let [{ y }] = await screenPoints(page, coordinates(REGIONAL_TASK.slice(2)));
    expect(y).toBeLessThan(PORTRAIT.height - 464);
  }).toPass();
  let rows = previewSheet(page).getByRole('listitem');
  await expect(rows.locator('.name')).toHaveText(['Point 0', 'Point 3', 'Point 1', 'Point 2']);
  await rows.nth(1).getByRole('button').click();
  await expect(previewSheet(page)).toBeVisible();
  await rows.nth(2).getByRole('button').click();
  await expect(pointSheet(page).locator('.identity')).toContainText('Turnpoint 1');
  await expect.poll(() => height(pointSheet(page))).toBe(464);
});

test('opens the details at half height when the preview started at the lowest height', async ({
  page,
  app,
}) => {
  await openEditorForDrag(page, app, REGIONAL_TASK);
  let resize = taskSheet(page).getByRole('button', { name: 'Resize panel' });
  await resize.click();
  await resize.click();
  await waitForCamera(page);
  await expect.poll(async () => (await taskSheet(page).boundingBox())!.height).toBeLessThan(250);
  let [preview, first] = coordinates([BESIDE, REGIONAL_TASK[1]]);
  await tapMap(page, preview);
  await expect(previewSheet(page)).toBeVisible();
  await tapMap(page, first);
  await expect.poll(async () => (await pointSheet(page).boundingBox())!.height).toBe(464);
});

test('hides the hint when it would cover the new point', async ({ page, app }) => {
  await openEditorForDrag(page, app, REGIONAL_TASK);
  await tapMap(page, coordinates([BESIDE])[0]);
  let hint = page.getByText('Preview, drag to change');
  await expect(hint).toBeVisible();
  let { height } = await settledBox(previewSheet(page));
  let move = (distance: number) =>
    page.evaluate(
      ([position, y]) => {
        let { map } = window.__updraftApp!.mapState;
        map!.panBy([0, map!.project(position).y - y], { animate: false });
      },
      [coordinates([BESIDE])[0], PORTRAIT.height - height - distance] as const,
    );
  await move(80);
  await expect(hint).toBeHidden();
  // The text can have two lines.
  await move(100);
  await expect(hint).toBeHidden();
  await move(120);
  await expect(hint).toBeVisible();
});

test('ignores the second tap of a double tap on a waypoint and on "Insert"', async ({
  page,
  app,
}) => {
  await openEditorForDrag(page, app, REGIONAL_TASK);
  let { zoom } = await camera(page);
  let [{ x, y }] = await screenPoints(page, coordinates([BESIDE]));
  await withPausedClock(page, () => page.mouse.dblclick(x, y));
  await expect(previewSheet(page)).toBeVisible();
  await waitForCamera(page);
  expect((await camera(page)).zoom).toBe(zoom);

  let insert = previewSheet(page).getByRole('button', { name: 'Insert' });
  await withPausedClock(page, () => insert.dblclick());
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(4);
  await expect(taskSheet(page)).toBeVisible();
  expect(await app.navigationCommands()).toHaveLength(1);
});

test('adds the second point with a tap outside of the add mode', async ({ page, app }) => {
  await openEditorForDrag(page, app, REGIONAL_TASK.slice(0, 1));
  await page.getByRole('button', { name: 'Done' }).click();
  await waitForCamera(page);
  await page.evaluate(() => {
    window.__updraftApp!.mapState.map!.jumpTo({ center: [9, 51.2], zoom: 6.1 });
  });
  await tapMap(page, coordinates([BESIDE])[0]);
  await expect(message(page, 'Point added')).toBeVisible();
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(2);
  await expect(page.getByRole('button', { name: 'Add points' })).toBeVisible();
  await expectInFreeMapArea(page, [REGIONAL_TASK[0], BESIDE]);
  expect(await app.navigationCommands()).toHaveLength(1);
});

test('keeps the camera during a preview when the keyboard of the search closes', async ({
  page,
  app,
}) => {
  await page.setViewportSize(LANDSCAPE);
  await openEditorForDrag(page, app, REGIONAL_TASK);
  await taskSheet(page).getByRole('button', { name: 'Add by name' }).click();
  await expect(searchSheet(page)).toBeVisible();
  await page.setViewportSize({ ...LANDSCAPE, height: 300 });
  await waitForCamera(page);
  let before = await camera(page);
  await tapMap(page, coordinates([BESIDE])[0]);
  await expect(previewSheet(page)).toBeVisible();
  await page.setViewportSize(LANDSCAPE);
  await waitForCamera(page);
  expect((await camera(page)).zoom).toBe(before.zoom);
});

test('drops the preview when the editor closes', async ({ page, app }) => {
  await openEditorForDrag(page, app, REGIONAL_TASK);
  await tapMap(page, coordinates([BESIDE])[0]);
  await expect.poll(async () => (await mapRoute(page)).length).toBe(4);
  await page.evaluate(() => {
    let link = document.createElement('a');
    link.href = '/';
    document.body.append(link);
    link.click();
  });
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect.poll(() => mapRoute(page)).toEqual(coordinates(REGIONAL_TASK));
});

test('drags a point across the antimeridian', async ({ page, app }) => {
  let points = [point(0, 51, 179.5), point(1, 51.8, -178.5), point(2, 50.7, -179)];
  await openEditorForDrag(page, app, points);
  // The camera has the longitude of the circle that the pilot sees.
  let [first] = await screenPoints(page, [[181.5, 51.8]]);
  let { width } = page.viewportSize()!;
  let [copy] = await screenPoints(page, [[-178.5, 51.8]]);
  let { x, y } = first.x > 0 && first.x < width ? first : copy;
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x, y + 12);
  await expect(dragBar(page)).toContainText('Point 1');
  await page.mouse.up();
  expect(await app.navigationCommands()).toEqual([]);

  // The camera is west of the antimeridian, so the map shows this point at -180.5 degrees. The core
  // accepts only longitudes within 180 degrees.
  expect((await camera(page)).center[0]).toBeLessThan(0);
  let [start] = await screenPoints(page, [[-180.5, 51]]);
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move(start.x, start.y - 50);
  await page.mouse.move(start.x, start.y - 40 + LIFT);
  await page.mouse.up();
  await expect(message(page, 'Point moved')).toBeVisible();
  let [[{ target }]] = await sentPoints(app);
  expect(target).toMatchObject({
    type: 'mapPosition',
    longitudeDegrees: expect.closeTo(179.5, 6),
  });
});

test('makes a free point at a zoom without waypoints', async ({ page, app }) => {
  await openEditorForDrag(page, app, LARGE_TASK, []);
  expect((await camera(page)).zoom).toBeLessThan(6);
  // This place is also the place of a waypoint, but the map does not show it.
  let free = freePoint(1, 51.03, 7.78);
  let [, from, , to] = await dragPlaces(page, [...LARGE_TASK, free]);
  await page.mouse.move(from.circle.x, from.circle.y);
  await page.mouse.down();
  await page.mouse.move(from.circle.x - 40, from.circle.y);
  await page.mouse.move(to.finger.x, to.finger.y);
  await page.mouse.up();
  await expect(message(page, 'Point moved')).toBeVisible();
  expect(await sentPoints(app)).toEqual([approximately([LARGE_TASK[0], free, LARGE_TASK[2]])]);
});

test('finds the old place of a waypoint again at a zoom without waypoints', async ({
  page,
  app,
}) => {
  await openEditorForDrag(page, app, LARGE_TASK, []);
  let [, from] = await dragPlaces(page, LARGE_TASK);
  await page.mouse.move(from.circle.x, from.circle.y);
  await page.mouse.down();
  await page.mouse.move(from.circle.x - 80, from.circle.y);
  await expect(dragBar(page)).toContainText('Free point');
  await page.mouse.move(from.finger.x + 10, from.finger.y);
  await expect(dragBar(page)).toContainText('Point 1');
  await page.mouse.up();
  await expect(dragBar(page)).toBeHidden();
  expect(await app.navigationCommands()).toEqual([]);
});

test('makes a free point with a short way of the finger at an edge', async ({ page, app }) => {
  await openEditorForDrag(page, app, REGIONAL_TASK);
  let { width } = page.viewportSize()!;
  // The circle of the second point is 20 px from the right edge.
  await page.evaluate((x) => {
    let map = window.__updraftApp!.mapState.map!;
    map.panBy([map.project([10.23, 51.83]).x - x, 0], { animate: false });
  }, width - 20);
  let [, { circle }] = await dragPlaces(page, REGIONAL_TASK);
  await page.mouse.move(circle.x, circle.y);
  await page.mouse.down();
  await page.mouse.move(width - 2, circle.y);
  // The map moves while the finger is at the edge.
  await page.clock.runFor(1500);
  await page.mouse.up();
  await expect(message(page, 'Point moved')).toBeVisible();
});

test('cancels an insertion when the core rejects an earlier change', async ({ page, app }) => {
  await openEditorForDrag(page, app, REGIONAL_TASK);
  await page.evaluate(() => {
    window.__updraftFake!.changeTask = () =>
      new Promise((_, reject) => {
        window.addEventListener('reject-task', () => reject(new Error('Rejected')));
      });
  });
  await taskSheet(page).getByRole('button', { name: 'Reverse' }).click();
  let [start, first, , to] = await dragPlaces(page, [...REGIONAL_TASK, BESIDE]);
  let dot = middle(start.circle, first.circle);
  await page.mouse.move(dot.x, dot.y);
  await page.mouse.down();
  await page.mouse.move(dot.x + 40, dot.y);
  await page.mouse.move(to.finger.x, to.finger.y);
  await expect.poll(async () => (await mapRoute(page)).length).toBe(4);

  await page.evaluate(() => window.dispatchEvent(new Event('reject-task')));
  await expect.poll(() => mapRoute(page)).toEqual(coordinates(REGIONAL_TASK));
  await page.mouse.up();
  await expect(taskSheet(page)).toContainText('The task change failed or was not saved.');
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
});

test('resizes the sheet with a drag on the rest of a row', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  await waitForCamera(page);
  let { x, y } = await handle(page, 1);
  await page.mouse.move(x - 150, y);
  await page.mouse.down();
  await page.mouse.move(x - 150, y - 200, { steps: 5 });
  await page.mouse.up();
  await expect.poll(async () => (await taskSheet(page).boundingBox())!.height).toBe(820);
  expect(await app.navigationCommands()).toEqual([]);
  await expect(taskSheet(page)).toBeVisible();
});

test('shows the distances of an edit before the core publishes it', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  await expect(taskSheet(page).getByText('728 km', { exact: true })).toBeVisible();
  await removePoint(page, 0);
  await expect(taskSheet(page).getByText('290 km', { exact: true })).toBeVisible();
});

test('keeps the scroll position of the list behind the details', async ({ page, app }) => {
  let points = Array.from({ length: 20 }, (_, id) => point(id, 50 + id / 10, 6 + (id % 2)));
  await openEditor(page, app, points);
  await page.getByRole('button', { name: 'Resize panel' }).click();
  let sheetHeight = async () => (await taskSheet(page).boundingBox())!.height;
  await expect.poll(sheetHeight).toBe(PORTRAIT.height - 24);
  let row = taskSheet(page).getByRole('listitem').nth(15).getByRole('button');
  await row.scrollIntoViewIfNeeded();
  await openPoint(page, 15);
  await page.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(row).toBeInViewport({ ratio: 1 });
});

test('ignores the second tap of a double tap that opens or closes the search', async ({
  page,
  app,
}) => {
  await openEditorWithWaypoints(page, app, LARGE_TASK);
  await page.getByRole('button', { name: 'Resize panel' }).click();
  await expect.poll(async () => (await taskSheet(page).boundingBox())!.height).toBe(820);
  let position = { x: 100, y: 20 };
  let add = taskSheet(page).getByRole('button', { name: 'Add by name' });
  await withPausedClock(page, () => add.dblclick({ position }));
  await expect(searchSheet(page)).toBeVisible();
  expect(await app.navigationCommands()).toEqual([]);

  let result = searchSheet(page).getByRole('button', { name: 'Point 0' });
  await withPausedClock(page, () => result.dblclick({ position }));
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(4);
  expect(await app.navigationCommands()).toHaveLength(1);
});

test('ignores the second tap of a double tap on the back button of the search', async ({
  page,
  app,
}) => {
  await page.setViewportSize(LANDSCAPE);
  await openEditorWithWaypoints(page, app, LARGE_TASK);
  await openPoint(page, 1);
  await pointSheet(page).getByRole('button', { name: 'Replace' }).click();
  let back = page.getByRole('button', { name: 'Back', exact: true });
  await withPausedClock(page, () => back.dblclick());
  await expect(pointSheet(page)).toBeVisible();
});

test('Back closes the search first, and Close also closes the editor', async ({ page, app }) => {
  await openEditorWithWaypoints(page, app, LARGE_TASK);
  await openSearch(page);
  await page.goBack();
  await expect(taskSheet(page)).toBeVisible();
  await expect(page).toHaveURL((url) => url.pathname === '/task');

  // A second tap at the same place has no effect for a moment.
  await passTapLock(page);
  await openSearch(page);
  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  expect(await app.navigationCommands()).toEqual([]);
});

test('replaces a point and returns to its details', async ({ page, app }) => {
  await openEditorWithWaypoints(page, app, LARGE_TASK);
  let bounds = await settledBox(taskSheet(page));
  await openPoint(page, 1);
  let replace = pointSheet(page).getByRole('button', { name: 'Replace' });
  let search = page.getByRole('region', { name: 'Replace Point 1' });
  await replace.click();
  await expect(search).toBeVisible();
  await page.goBack();
  await expect(pointSheet(page)).toBeVisible();

  // The details ignore taps for a moment.
  await passTapLock(page);
  await replace.click();
  await search.getByRole('button', { name: 'Point 2' }).click();
  await expect(pointSheet(page).getByRole('heading', { name: 'Point 2' })).toBeVisible();
  await expect(page.getByText('Point replaced', { exact: true })).toBeVisible();
  await expect.poll(() => pointSheet(page).boundingBox()).toEqual(bounds);
  let points = [LARGE_TASK[0], { id: 1, target: point(2, 50.823, 6.196).target }, LARGE_TASK[2]];
  expect(await app.navigationCommands()).toEqual([edit(points)]);
  await emitTask(app, points);
  await expect.poll(() => mapRoute(page)).toEqual(coordinates(points));

  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(pointSheet(page).getByRole('heading', { name: 'Point 1' })).toBeVisible();
});

test('returns to the list when the task no longer has the point to replace', async ({
  page,
  app,
}) => {
  await openEditorWithWaypoints(page, app, LARGE_TASK);
  await openPoint(page, 2);
  await pointSheet(page).getByRole('button', { name: 'Replace' }).click();
  await expect(page.getByRole('region', { name: 'Replace Point 2' })).toBeVisible();
  await emitTask(app, LARGE_TASK.slice(0, 2));
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(2);
});

test('keeps the camera while the search covers the map', async ({ page, app }) => {
  let warnings: string[] = [];
  page.on('console', (message) => {
    if (message.text().includes('Map cannot fit')) warnings.push(message.text());
  });
  await openEditorWithWaypoints(page, app, LARGE_TASK);
  await openSearch(page);
  await waitForCamera(page);
  let { center, zoom } = await camera(page);
  await page.setViewportSize({ ...PORTRAIT, height: 500 });
  await waitForCamera(page);
  let withKeyboard = await camera(page);
  expect(withKeyboard.center).toEqual(center);
  expect(withKeyboard.zoom).toBe(zoom);

  await searchSheet(page).getByRole('button', { name: 'Point 0' }).click();
  await page.setViewportSize(PORTRAIT);
  await expectInFreeMapArea(page, LARGE_TASK);
  expect(warnings).toEqual([]);
});

test('starts the first point of a task with a fixed button', async ({ page, app }) => {
  await openEditorWithWaypoints(page, app, []);
  let add = taskSheet(page).getByRole('button', { name: 'Add by name' });
  await add.click();
  await expect(searchSheet(page).getByText('Distances from your position')).toBeVisible();
  await searchSheet(page).getByRole('button', { name: 'Point 2' }).click();
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(1);
  await expect(add).toHaveCount(1);
  await expect(taskSheet(page).getByRole('button', { name: 'New task' })).toBeVisible();
});

test('undoes a change in the details of a point', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  await openPoint(page, 1);
  await pointSheet(page).getByRole('button', { name: 'Move later' }).click();
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(pointSheet(page).getByText('After S')).toBeVisible();
  await pointSheet(page).getByRole('button', { name: 'Resize panel' }).click();
  await pointSheet(page).getByRole('button', { name: 'Redo' }).click();
  await expect(pointSheet(page).getByText('After 1')).toBeVisible();
});

test('keeps the buttons on the map in place when the second point changes', async ({
  page,
  app,
}) => {
  // The German texts need more space.
  await page.setViewportSize({ width: 360, height: 800 });
  await openEditor(page, app, LARGE_TASK.slice(0, 2));
  await app.emitSettings({ locale: 'de' });
  let sheet = page.getByRole('region', { name: 'Aufgabe', exact: true });
  let sheetHeight = async () => (await sheet.boundingBox())!.height;
  await sheet.getByRole('listitem').nth(0).getByRole('button').click();
  await passTapLock(page);
  await page.getByRole('button', { name: 'Entfernen' }).click();
  // The lowest height follows the full height.
  await sheet.locator('.grabber').click();
  await sheet.locator('.grabber').click();
  await expect.poll(sheetHeight).toBeLessThan(250);
  await waitForCamera(page);
  let { height } = await settledBox(sheet);

  await page.getByRole('button', { name: 'Rückgängig' }).click();
  await expect(sheet.getByRole('listitem')).toHaveCount(2);
  await waitForCamera(page);
  expect((await settledBox(sheet)).height).toBe(height);
});

test('closes the task with its start and opens it again', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  let closed = [...LARGE_TASK, { ...LARGE_TASK[0], id: 9 }];
  // The second tap must not open the task again.
  let close = page.getByRole('button', { name: 'Close task' });
  await withPausedClock(page, () => close.dblclick());
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(4);
  await expect(message(page, 'Task closed')).toBeVisible();
  await expect.poll(() => mapRoute(page)).toEqual(coordinates(closed));

  await passTapLock(page);
  await page.getByRole('button', { name: 'Closed', exact: true }).click();
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
  await expect(message(page, 'Task opened')).toBeVisible();
  await emitTask(app, closed);
  await expect.poll(() => app.navigationCommands()).toEqual([edit(closed), edit(LARGE_TASK)]);
});

test('ignores the second tap of a double tap on "Remove"', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  await openPoint(page, 0);
  let remove = pointSheet(page).getByRole('button', { name: 'Remove' });
  await withPausedClock(page, () => remove.dblclick());
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(2);
  await expect(page.getByRole('alertdialog')).toBeHidden();
});

test('marks the zone of the point with open details', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  expect(await selectedZones(page)).toEqual([false, false, false]);

  await openPoint(page, 1);
  await expect.poll(() => selectedZones(page)).toEqual([false, true, false]);

  await pointSheet(page).getByRole('button', { name: 'Back', exact: true }).click();
  await expect.poll(() => selectedZones(page)).toEqual([false, false, false]);
});

test('closes the details when the task no longer has the point', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  await openPoint(page, 2);
  await emitTask(app, LARGE_TASK.slice(0, 2));
  await expect(taskSheet(page)).toBeVisible();
  await emitTask(app, LARGE_TASK);
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
});

test('starts and ends the add mode with a button', async ({ page, app }) => {
  await openEditorWithWaypoints(
    page,
    app,
    LARGE_TASK,
    waypointsAt([...LARGE_TASK, point(3, 51, 7)]),
  );
  await waitForWaypoints(page);
  let sheetHeight = async () => (await taskSheet(page).boundingBox())!.height;
  await expect.poll(sheetHeight).toBe(464);
  // The second tap must not end the mode.
  let add = page.getByRole('button', { name: 'Add points' });
  await withPausedClock(page, () => add.dblclick());
  await expect.poll(sheetHeight).toBeLessThan(250);
  await waitForCamera(page);

  // The map shows the complete task, and thus no waypoints.
  await tapMap(page, [7, 51]);
  await expect(message(page, 'Zoom in to see waypoints')).toBeVisible();
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
  await page.evaluate(() => {
    window.__updraftApp!.mapState.map!.jumpTo({ center: [7.2, 51], zoom: 8 });
  });
  await tapMap(page, [7, 51]);
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(4);
  await tapMap(page, [7.4, 51]);
  await expect(message(page, 'No waypoint here')).toBeVisible();
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(4);

  await page.getByRole('button', { name: 'Done' }).click();
  await expect.poll(sheetHeight).toBe(464);
  await expect(message(page, /^Tap/)).toHaveCount(0);
});

test('returns to the height from before the add mode unless the pilot changes it', async ({
  page,
  app,
}) => {
  await openEditor(page, app, LARGE_TASK);
  let resize = taskSheet(page).getByRole('button', { name: 'Resize panel' });
  let sheetHeight = async () => (await taskSheet(page).boundingBox())!.height;
  await resize.click();
  await expect.poll(sheetHeight).toBe(820);
  await page.getByRole('button', { name: 'Add points' }).click();
  await expect.poll(sheetHeight).toBeLessThan(250);
  await passTapLock(page);
  await page.getByRole('button', { name: 'Done' }).click();
  await expect.poll(sheetHeight).toBe(820);

  await passTapLock(page);
  await page.getByRole('button', { name: 'Add points' }).click();
  await expect.poll(sheetHeight).toBeLessThan(250);
  await resize.click();
  await expect.poll(sheetHeight).toBe(464);
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.getByRole('button', { name: 'Add points' })).toBeVisible();
  expect((await settledBox(taskSheet(page))).height).toBe(464);
});

test('tells that a tap on the start of a closed task ends the mode', async ({ page, app }) => {
  await openEditor(page, app, [...LARGE_TASK, { ...LARGE_TASK[0], id: 3 }]);
  await page.getByRole('button', { name: 'Add points' }).click();
  await expect(message(page, 'Tap the next point, or tap S/F to end')).toBeVisible();
  await waitForCamera(page);
  await tapMap(page, coordinates(LARGE_TASK)[0]);
  await expect(page.getByRole('button', { name: 'Add points' })).toBeVisible();
  expect(await app.navigationCommands()).toEqual([]);
});

test('closes the search for another waypoint when an undo starts the add mode', async ({
  page,
  app,
}) => {
  await page.setViewportSize(LANDSCAPE);
  await openAddMode(page, app);
  let places = coordinates(REGIONAL_TASK);
  for (let place of [places[0], places[1], places[0]]) await tapMap(page, place);
  await waitForCamera(page);
  await openPoint(page, 1);
  await pointSheet(page).getByRole('button', { name: 'Replace' }).click();
  await expect(page.getByRole('region', { name: 'Replace Point 1' })).toBeVisible();

  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(2);
  await expect(taskSheet(page).getByRole('button', { name: 'Done' })).toBeVisible();
});

test('opens the lowest sheet at half when a change is not saved', async ({ page, app }) => {
  await openAddMode(page, app);
  let retry = taskSheet(page).getByRole('button', { name: 'Retry' });
  await app.emit({ topic: 'taskSaveFailed', value: true });
  await expect(retry).toBeInViewport();

  // The warning in the Flight View opens the editor.
  await page.goBack();
  await page.getByRole('link', { name: 'The task change failed or was not saved.' }).click();
  await expect(retry).toBeInViewport();
});

test('opens the lowest page of the rules at half when a change is not saved', async ({
  page,
  app,
}) => {
  await openEditor(page, app, LARGE_TASK);
  await rulesRow(page).click();
  await passTapLock(page);
  let grabber = page.getByRole('button', { name: 'Resize panel' });
  let height = async () => (await rulesSheet(page).boundingBox())!.height;
  let { height: half } = await settledBox(rulesSheet(page));
  await grabber.click();
  await expect.poll(height).toBeGreaterThan(half);
  await grabber.click();
  await expect.poll(height).toBeLessThan(half);

  await app.emit({ topic: 'taskSaveFailed', value: true });
  await expect.poll(height).toBe(half);
  await expect(rulesSheet(page).getByRole('button', { name: 'Retry' })).toBeInViewport();
});

test('starts the add mode again with the undo of the close that ended it', async ({
  page,
  app,
}) => {
  await openAddMode(page, app);
  let places = coordinates(REGIONAL_TASK);
  for (let place of [places[0], places[1], places[0]]) await tapMap(page, place);
  await expect(page.getByRole('button', { name: 'Closed', exact: true })).toBeVisible();
  await waitForCamera(page);

  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(message(page, 'Undone: Task closed')).toBeVisible();
  await waitForCamera(page);
  await tapMap(page, places[2]);
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(3);
  await expect(message(page, 'Tap the next point, or tap S to close')).toBeVisible();
});

test('does not lose two fast taps near each other at the start of the mode', async ({
  page,
  app,
}) => {
  // The height of the panel does not change, so the camera stays.
  await page.setViewportSize(LANDSCAPE);
  // At zoom 9, the last two waypoints are 28 pixels apart.
  let places = [point(0, 50.8, 6.2), point(1, 50.8, 6.6), point(2, 51, 6.4), point(3, 51, 6.477)];
  await openEditorWithWaypoints(page, app, places.slice(0, 2), waypointsAt(places));
  await waitForCamera(page);
  await page.evaluate(() => {
    window.__updraftApp!.mapState.map!.jumpTo({ center: [6.4, 50.9], zoom: 9 });
  });
  await waitForWaypoints(page);
  let [, , first, second] = await screenPoints(page, coordinates(places));
  let add = page.getByRole('button', { name: 'Add points' });
  await withPausedClock(page, async () => {
    await add.click();
    await page.mouse.click(first.x, first.y);
    await page.mouse.click(second.x, second.y);
  });
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(4);
});

test('shows a new point from the search in the add mode', async ({ page, app }) => {
  await openEditorWithWaypoints(page, app, [], waypointsAt(LARGE_TASK));
  await waitForWaypoints(page);
  for (let name of ['Point 0', 'Point 1']) {
    await taskSheet(page).getByRole('button', { name: 'Add by name' }).click();
    await searchSheet(page).getByRole('button', { name }).click();
    await passTapLock(page);
  }
  await expect(message(page, 'Tap the next point, or tap S to close')).toBeVisible();
  await expectInFreeMapArea(page, LARGE_TASK.slice(0, 2));
});

test('shows a new point from the search also after a tap on the map', async ({ page, app }) => {
  // The search does not cover the map, so only the new point moves the camera.
  await page.setViewportSize(LANDSCAPE);
  await openEditorWithWaypoints(page, app, [], waypointsAt(LARGE_TASK));
  await waitForWaypoints(page);
  await waitForCamera(page);
  await tapMap(page, coordinates(LARGE_TASK)[0]);
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(1);
  await taskSheet(page).getByRole('button', { name: 'Add by name' }).click();
  await searchSheet(page).getByRole('button', { name: 'Point 1' }).click();
  await expectInFreeMapArea(page, LARGE_TASK.slice(0, 2));
});

test('offers a retry when the pilot taps a map without its waypoints', async ({ page, app }) => {
  await openAddMode(page, app);
  await page.evaluate(() => (window.__updraftApp!.mapState.waypointSourceStatus = 'failed'));
  await tapMap(page, coordinates(REGIONAL_TASK)[0]);
  await expect(message(page, 'Could not load waypoints.')).toBeVisible();
  await expect(taskSheet(page).getByRole('button', { name: 'Retry' })).toBeInViewport();
  await expect(taskSheet(page).getByRole('listitem')).toHaveCount(0);
});

test('tells that there is no waypoint file after a tap in the add mode', async ({ page, app }) => {
  await openEditor(page, app, []);
  await waitForCamera(page);
  await tapMap(page, [6.2, 50.84]);
  await expect(message(page, /^No waypoints. Import or enable/)).toBeVisible();
});

test('Back ends the add mode first', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  await page.getByRole('button', { name: 'Add points' }).click();
  await page.goBack();
  await expect(page.getByRole('button', { name: 'Add points' })).toBeVisible();
  await page.goBack();
  await expect(page).toHaveURL((url) => url.pathname === '/');
});

test('Back closes the editor in the add mode of a task with one point', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK.slice(0, 1));
  await page.goBack();
  await expect(page).toHaveURL((url) => url.pathname === '/');
});

test('Back closes the details before it ends the add mode', async ({ page, app }) => {
  // The panel keeps its height in the mode, so the rows stay visible.
  await page.setViewportSize(LANDSCAPE);
  await openEditor(page, app, LARGE_TASK.slice(0, 2));
  await page.getByRole('button', { name: 'Add points' }).click();
  await openPoint(page, 1);
  await pointSheet(page).getByRole('button', { name: 'Remove' }).click();
  await expect(taskSheet(page)).toBeVisible();
  await passTapLock(page);
  await openPoint(page, 0);
  // The second point comes back after the details opened.
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(page.getByText('Undone: Point removed')).toBeVisible();
  await page.goBack();
  await expect(taskSheet(page)).toBeVisible();
  await expect(page.getByRole('button', { name: 'Done' })).toBeVisible();
});

test('opens the details at half height after a tap at the lowest height', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  let sheetHeight = async () => (await taskSheet(page).boundingBox())!.height;
  await taskSheet(page).locator('.grabber').click();
  await taskSheet(page).locator('.grabber').click();
  await expect.poll(sheetHeight).toBeLessThan(250);
  await waitForCamera(page);
  await tapMap(page, coordinates(LARGE_TASK)[2]);
  await expect(pointSheet(page).getByRole('heading', { name: 'Point 2' })).toBeVisible();
  await expect.poll(async () => (await pointSheet(page).boundingBox())!.height).toBe(464);
});

test('closes the search with a tap on the map', async ({ page, app }) => {
  await page.setViewportSize(LANDSCAPE);
  await openEditorWithWaypoints(page, app, LARGE_TASK);
  await waitForCamera(page);
  await openSearch(page);
  await tapMap(page, coordinates(LARGE_TASK)[1]);
  await expect(pointSheet(page).getByRole('heading', { name: 'Point 1' })).toBeVisible();

  await passTapLock(page);
  await pointSheet(page).getByRole('button', { name: 'Replace' }).click();
  await expect(page.getByRole('region', { name: 'Replace Point 1' })).toBeVisible();
  await tapMap(page, [10, 51.2]);
  await expect(taskSheet(page)).toBeVisible();
  expect(await app.navigationCommands()).toEqual([]);
});

test('ignores a tap on the map', async ({ page, app }) => {
  await openEditor(page, app, LARGE_TASK);
  await waitForCamera(page);
  await page.mouse.click(200, 100);
  await waitForCamera(page);
  await expect(page).toHaveURL((url) => url.pathname === '/task');
  await expect(taskSheet(page)).toBeVisible();
});

test.describe('history', () => {
  for (let [way, leave] of [
    ['Close', (page: Page) => page.getByRole('button', { name: 'Back to map' }).click()],
    ['Back', (page: Page) => page.goBack()],
  ] as const) {
    test(`${way} returns to the Flight View without a new entry`, async ({ page, app }) => {
      await openEditor(page, app, LARGE_TASK);
      await leave(page);
      await expect(page).toHaveURL((url) => url.pathname === '/');
      await page.goBack();
      await expect(page).toHaveURL('about:blank');
    });
  }

  test('opens from the Main Menu and returns to the Flight View', async ({ page, app }) => {
    await app.open('/');
    await page.getByRole('link', { name: 'Main menu' }).click();
    await page.getByRole('link', { name: 'Task', exact: true }).click();
    await expect(taskSheet(page)).toBeVisible();
    await page.goBack();
    await expect(page).toHaveURL((url) => url.pathname === '/');
    await page.goBack();
    await expect(page).toHaveURL('about:blank');
  });

  test('returns to the map inspection that was open before', async ({ page, app }) => {
    await app.open('/');
    await app.emitInstruments(OWNSHIP);
    await emitTask(app, LARGE_TASK);
    await expect.poll(async () => (await camera(page)).center).toEqual([6.2, 50.83]);
    await page.mouse.click(100, 200);
    await expect(page.getByRole('region', { name: 'Nearby' })).toBeVisible();
    let inspection = page.url();
    await waitForCamera(page);
    let before = await camera(page);
    await page.getByRole('link', { name: 'Main menu' }).click();
    await page.getByRole('link', { name: 'Task', exact: true }).click();
    await page.getByRole('button', { name: 'Edit task' }).click();
    await expectInFreeMapArea(page, LARGE_TASK);

    await page.getByRole('button', { name: 'Back to map' }).click();
    await expect(page).toHaveURL(inspection);
    await waitForCamera(page);
    let { center, ...after } = await camera(page);
    expect(after).toEqual({ ...before, center: undefined });
    expect(center).toEqual(before.center.map((degrees) => expect.closeTo(degrees, 6)));

    await page.goBack();
    await expect(page).toHaveURL((url) => url.pathname === '/');
    await expect.poll(async () => (await camera(page)).center).toEqual([6.2, 50.83]);
  });

  test('returns to the Navigation page with Back and to the map with Close', async ({
    page,
    app,
  }) => {
    await app.open('/navigation');
    let link = page.getByRole('link', { name: 'Task', exact: true });
    await link.click();
    await expect(taskSheet(page)).toBeVisible();
    await page.goBack();
    await expect(page).toHaveURL((url) => url.pathname === '/navigation');

    await link.click();
    await page.getByRole('button', { name: 'Back to map' }).click();
    await expect(page).toHaveURL((url) => url.pathname === '/');
    await page.goBack();
    await expect(page).toHaveURL((url) => url.pathname === '/navigation');
  });

  test('Back closes the details first, and Close also closes the editor', async ({ page, app }) => {
    await openEditor(page, app, LARGE_TASK);
    await openPoint(page, 1);
    await page.goBack();
    await expect(taskSheet(page)).toBeVisible();
    await expect(page).toHaveURL((url) => url.pathname === '/task');

    await openPoint(page, 1);
    await page.getByRole('button', { name: 'Back to map' }).click();
    await expect(page).toHaveURL((url) => url.pathname === '/');
    await page.goBack();
    await expect(page).toHaveURL('about:blank');
  });
});
