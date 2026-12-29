import type { Page } from '@playwright/test';
import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus';
import type { Topic } from '#lib/protocol/generated/Topic';
import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun';

import { expect } from '@playwright/test';

import { engineRunFixture } from '../../frontend/src/lib/engine-run.fixture';
import { RECORDING_START, test, trailSample } from './app';

/** The last sample, which is the reference of the wind drift, in seconds after the start. */
const NEWEST = 100;
/** The zoom of the map at the start. */
const ZOOM = 11;
const REPLAY: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: RECORDING_START + NEWEST * 1_000,
  seek: null,
  playback: 'paused',
  speed: 1,
};

const RUN = engineRunFixture(RECORDING_START + 20_000, RECORDING_START + 60_000, {
  startAltitudeMslMeters: 700,
  stopAltitudeMslMeters: 800,
});

test('opens an engine run from the place of its marker in the wind drift', async ({
  page,
  app,
}) => {
  await page.setViewportSize({ width: 360, height: 780 });
  await app.open('/');
  await app.setFlightRecording(
    Array.from({ length: NEWEST + 1 }, (_, index) => trailSample(index)),
  );
  await app.emitSettings({ trailDriftCompensation: true });
  await app.emitWind({ directionDegrees: 270, speedMetersPerSecond: 20, stale: false });
  for (let topic of trailTopics([RUN])) await app.emit(topic);
  await waitForTrail(page);

  // Without the drift, the marker of the start would be here.
  let { position } = trailSample(20);
  await tapMap(page, position.latitudeDegrees, position.longitudeDegrees);
  let list = page.getByRole('region', { name: 'Nearby' });
  await expect(list.getByText('Nothing at this point')).toBeVisible();

  // The wind blew for 80 s since the start of the run, which is 1600 m.
  await tapMap(page, position.latitudeDegrees, position.longitudeDegrees + 1600 / 70_210);
  await expect(list.getByRole('heading', { name: 'Engine runs' })).toBeVisible();
  let before = await readCamera(page);
  await list.getByRole('link', { name: 'Engine run' }).click();

  let details = page.getByRole('region', { name: 'Engine run' });
  await expect(details.getByText('0:40 min')).toBeVisible();
  await expect(details.getByText('+100 m')).toBeVisible();
  // The sheet shows the complete run, whose middle is at 40 s.
  let middle = trailSample(40).position;
  await expect
    .poll(() => readCamera(page))
    .toEqual({
      latitude: expect.closeTo(middle.latitudeDegrees, 3),
      longitude: expect.closeTo(middle.longitudeDegrees + 1200 / 70_210, 3),
      zoom: expect.not.closeTo(ZOOM, 1),
    });

  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(list.getByRole('link', { name: 'Engine run' })).toBeVisible();
  await expect
    .poll(() => readCamera(page))
    .toEqual({
      latitude: expect.closeTo(before.latitude, 5),
      longitude: expect.closeTo(before.longitude, 5),
      zoom: expect.closeTo(ZOOM, 5),
    });
});

test('removes an engine run and undoes this while the details are open', async ({ page, app }) => {
  await app.open('/');
  await app.setFlightRecording(
    Array.from({ length: NEWEST + 1 }, (_, index) => trailSample(index)),
  );
  for (let topic of trailTopics([RUN])) await app.emit(topic);
  await waitForTrail(page);
  let { latitudeDegrees, longitudeDegrees } = trailSample(20).position;
  await tapMap(page, latitudeDegrees, longitudeDegrees);
  await page.getByRole('link', { name: 'Engine run' }).click();
  let details = page.getByRole('region', { name: 'Engine run' });
  let remove = details.getByRole('button', { name: 'Remove' });
  await expect(remove).toBeVisible();
  let camera = await readCamera(page);

  // The bar ignores a tap directly after it opens.
  await page.waitForTimeout(600);
  await remove.click();
  await app.emit({ topic: 'removedEngineRuns', value: [RUN.start] });
  await expect(details.getByRole('status')).toHaveText('Engine run removed');
  await expect(details.getByText('0:40 min')).toBeVisible();
  expect(await engineSegments(page)).toBe(0);
  expect(await readCamera(page)).toEqual(camera);

  await page.waitForTimeout(600);
  await details.getByRole('button', { name: 'Undo' }).click();
  await app.emit({ topic: 'removedEngineRuns', value: [] });
  await expect(remove).toBeVisible();
  expect(await engineSegments(page)).toBe(40);
  expect(await app.flightCommands()).toEqual([
    ['setEngineRunRemoved', RUN.start, true],
    ['setEngineRunRemoved', RUN.start, false],
  ]);

  await app.emit({ topic: 'removedEngineRuns', value: [RUN.start] });
  await details.getByRole('button', { name: 'Back', exact: true }).click();
  let list = page.getByRole('region', { name: 'Nearby' });
  await expect(list.getByText('Nothing at this point')).toBeVisible();
});

test('offers no removal of a self-launch', async ({ page, app }) => {
  await app.open(`/engine-runs/${RUN.start}`);
  for (let topic of trailTopics([{ ...RUN, isSelfLaunch: true }])) await app.emit(topic);
  let details = page.getByRole('region', { name: 'Engine run' });
  await expect(details.getByText('0:40 min')).toBeVisible();
  await expect(details.getByRole('button', { name: 'Remove' })).toHaveCount(0);
  await expect(details.getByText('if the engine was off')).toHaveCount(0);
});

test('shows an engine run of a replay until a seek removes it', async ({ page, app }) => {
  await app.open('/');
  await app.setFlightRecording(
    Array.from({ length: NEWEST + 1 }, (_, index) => trailSample(index)),
  );
  await app.emitMode([{ topic: 'replay', value: REPLAY }, ...trailTopics([RUN])]);
  await waitForTrail(page);
  let { latitudeDegrees, longitudeDegrees } = trailSample(60).position;
  await tapMap(page, latitudeDegrees, longitudeDegrees);
  await page.getByRole('link', { name: 'Engine run' }).click();
  let details = page.getByRole('region', { name: 'Engine run' });
  await expect(details.getByText('0:40 min')).toBeVisible();

  await app.emitSeek(trailTopics([]));
  await expect(details.getByText('This engine run is no longer available.')).toBeVisible();

  await details.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL('/');
});

function trailTopics(runs: TrailEngineRun[]): Topic[] {
  let value = {
    recordingStart: RECORDING_START,
    sample: trailSample(NEWEST),
    maxAltitudeMslMeters: 1_000,
    maxAltitudeAglMeters: 800,
  };
  return [
    { topic: 'trailEngineRuns', value: runs },
    { topic: 'trail', value },
  ];
}

/** Waits until the map has the complete trail and its markers. */
async function waitForTrail(page: Page) {
  await page.waitForFunction((count) => {
    let { mapState, trail } = window.__updraftApp!;
    let features = trail.segments.featureCollection().features;
    return features.length === count && mapState.map?.getLayer('trail-engine-markers');
  }, NEWEST);
}

/** Returns the number of trail segments with a running engine. */
function engineSegments(page: Page): Promise<number> {
  return page.evaluate(() => {
    let { features } = window.__updraftApp!.trail.segments.featureCollection();
    return features.filter(({ properties }) => properties.engineRunning).length;
  });
}

async function waitForCamera(page: Page) {
  await page.waitForFunction(() => !window.__updraftApp!.mapState.map!.isMoving());
}

async function readCamera(page: Page) {
  await waitForCamera(page);
  return page.evaluate(() => {
    let map = window.__updraftApp!.mapState.map!;
    let { lat: latitude, lng: longitude } = map.getCenter();
    return { latitude, longitude, zoom: map.getZoom() };
  });
}

async function tapMap(page: Page, latitude: number, longitude: number) {
  await waitForCamera(page);
  let point = await page.evaluate(
    ([latitude, longitude]) => window.__updraftApp!.mapState.map!.project([longitude, latitude]),
    [latitude, longitude],
  );
  let canvas = (await page.locator('.maplibregl-canvas').boundingBox())!;
  await page.mouse.click(canvas.x + point.x, canvas.y + point.y);
  await expect(page).toHaveURL(/\/nearby\//);
}
