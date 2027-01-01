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
import { test } from './app';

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

/** Opens the results at a place in the first area, and then its details. */
async function openFirstArea(page: Page, app: TestApp) {
  await app.open('/nearby/51.15/6.2');
  await app.emitNavigation({ type: 'task' });
  await emitTask(app);
  await list(page).getByRole('link', { name: 'Bravo' }).click();
  await expect(area(page, 1)).toBeVisible();
  await waitForCamera(page);
  // The buttons and the map ignore a tap directly after the details open.
  await page.waitForTimeout(600);
}

function list(page: Page) {
  return page.getByRole('region', { name: 'Nearby' });
}

function area(page: Page, number: number) {
  return page.getByRole('region', { name: `Area ${number}`, exact: true });
}

async function waitForCamera(page: Page) {
  await page.waitForFunction(() => window.__updraftApp?.mapState.map?.isMoving() === false);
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

test.beforeEach(({ page }) => page.setViewportSize({ width: 390, height: 780 }));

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

  await page.waitForTimeout(600);
  await area(page, 1).getByRole('button', { name: 'Next area' }).click();
  await expect(area(page, 2)).toContainText('Charlie');
  await expectAreaInView(page, 2);
  await expect.poll(() => targetMarks(page)).toEqual([[6.1, 'selected']]);
  await expect(area(page, 2).getByRole('button', { name: 'Next area' })).toBeDisabled();
  await page.waitForTimeout(600);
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
  await page.waitForTimeout(600);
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
  let row = list(page).getByRole('link', { name: 'Bravo' });
  await row.click();
  await page.waitForFunction(() => window.__updraftApp!.mapState.map!.isMoving());
  // The buttons and the map also ignore taps directly after the details open.
  await page.mouse.click(195, 200);
  await expectAreaInView(page, 1);

  // The same applies after the buttons accept taps again.
  await page.waitForTimeout(600);
  await area(page, 1).getByRole('button', { name: 'Next area' }).click();
  await page.waitForTimeout(600);
  await page.evaluate(() => {
    window.__updraftApp!.mapState.map!.easeTo({ zoom: 9, duration: 5_000 });
  });
  await page.mouse.click(195, 300);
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

/** Opens the details of the next area from the target bar and the task panel. */
async function openFromPanel(page: Page) {
  await page.getByRole('link', { name: 'Target details' }).click();
  await page.getByRole('button', { name: 'Move target' }).click();
  await expect(area(page, 1)).toBeVisible();
  await waitForCamera(page);
  await page.waitForTimeout(600);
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
