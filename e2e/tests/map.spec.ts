import type { Locator, Page } from '@playwright/test';
import type * as GeoJSON from 'geojson';
import type { GeoJSONSource } from 'maplibre-gl';
import type { AirspaceProperties } from '#lib/airspace';
import type { UpdraftClient, WeglideFlightTrack } from '#lib/client';
import type { OwnshipLayer } from '#lib/map/ownship-layer';
import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget';
import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus';
import type { WaypointProperties } from '#lib/waypoints';
import type { TestApp } from './app';

import { expect } from '@playwright/test';

import { fleetFixture } from '../../frontend/src/lib/aircraft.fixture';
import { AIRSPACE_BROWSER_FIXTURE } from '../../frontend/src/lib/map/airspace.fixture';
import { waypointsFixture } from '../../frontend/src/lib/map/waypoint.fixture';
import { settingsFixture } from '../../frontend/src/lib/settings.fixture';
import { enteredValues, trafficRecord } from '../../frontend/src/lib/traffic.fixture';
import { weglideFlight, weglideGlider } from '../../frontend/src/lib/weglide.fixture';
import { test } from './app';

type MapState = {
  center: number[];
  ownshipCoordinates: number[];
};

type MapCenter = {
  latitudeDegrees: number;
  longitudeDegrees: number;
};

type AirspaceMapState = {
  featureCount: number;
  layerOrder: string[];
  renderedLayerIds: string[];
};

// Without a ground speed, the map shows the received position.
const POSITION_A: GpsInstruments = {
  position: { latitudeDegrees: 50.823, longitudeDegrees: 6.186 },
  trackDegrees: 45,
  groundSpeedMetersPerSecond: null,
  turnRateDegreesPerSecond: null,
  altitudeMeters: 400,
  fixTime: null,
  stale: false,
};

const POSITION_B: GpsInstruments = {
  position: { latitudeDegrees: 50.824, longitudeDegrees: 6.187 },
  trackDegrees: 90,
  groundSpeedMetersPerSecond: null,
  turnRateDegreesPerSecond: null,
  altitudeMeters: 410,
  fixTime: null,
  stale: false,
};

const POSITION_C: GpsInstruments = {
  position: { latitudeDegrees: 50.825, longitudeDegrees: 6.188 },
  trackDegrees: 135,
  groundSpeedMetersPerSecond: null,
  turnRateDegreesPerSecond: null,
  altitudeMeters: 420,
  fixTime: null,
  stale: false,
};

const TRAFFIC_A: PublishedTrafficTarget = {
  id: '000001',
  identity: {},
  received: {},
  source: 'direct',
  position: { latitudeDegrees: 50.823, longitudeDegrees: 6.186 },
  altitudeMslMeters: 400,
  altitudeSourceChanges: 0,
  trafficType: 'glider',
  trackDegrees: 45,
  groundSpeedMetersPerSecond: null,
  alarmLevel: 'none',
  stale: false,
  old: false,
  positionAgeSeconds: 0,
  positionTimeMilliseconds: 0,
};

const TRAFFIC_B: PublishedTrafficTarget = {
  id: '000002',
  identity: {},
  received: {},
  source: 'direct',
  position: { latitudeDegrees: 50.823, longitudeDegrees: 6.186 },
  altitudeMslMeters: 500,
  altitudeSourceChanges: 0,
  trafficType: 'towPlane',
  trackDegrees: 90,
  groundSpeedMetersPerSecond: null,
  alarmLevel: 'none',
  stale: false,
  old: false,
  positionAgeSeconds: 0,
  positionTimeMilliseconds: 0,
};

const REPLAY: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: Date.UTC(2026, 6, 4, 12, 39, 32),
  seek: null,
  playback: 'playing',
  speed: 1,
};

test('follows live positions until the user pans and returns', async ({ page, app }) => {
  await app.open('/');

  await app.emitInstruments(POSITION_A);
  await expectMapPosition(page, POSITION_A);

  let followedCenter = await readMapCenter(page);
  await panMap(page);
  let returnButton = page.getByRole('button', { name: 'Return to position' });
  await expect(returnButton).toBeVisible();
  let manualCenter = await expectFullPan(page, followedCenter);

  await panMap(page);
  manualCenter = await expectFullPan(page, manualCenter);

  await app.emitInstruments(POSITION_B);
  await expectMapPosition(page, POSITION_B, manualCenter);

  await returnButton.click();
  await expect(returnButton).not.toBeVisible();
  await expectMapPosition(page, POSITION_B);

  await app.emitInstruments(POSITION_C);
  await expectMapPosition(page, POSITION_C);
});

test('pans the map while the ownship moves', async ({ page, app }) => {
  await app.open('/');
  await app.emitInstruments(POSITION_A);
  await expectMapPosition(page, POSITION_A);

  await app.emitInstruments({ ...POSITION_B, groundSpeedMetersPerSecond: 30 });
  await panMap(page);
  await expect(page.getByRole('button', { name: 'Return to position' })).toBeVisible();
  await expect(page).not.toHaveURL(/nearby/);
});

test('keeps the Main menu button inside the safe area', async ({ page, app }) => {
  await page.setViewportSize({ width: 360, height: 780 });
  await app.open('/');
  await page.locator('html').evaluate((element) => {
    element.style.setProperty('--safe-area-top', '32px');
    element.style.setProperty('--safe-area-right', '24px');
  });

  await expect(page.locator('meta[name="viewport"]')).toHaveAttribute(
    'content',
    'width=device-width, initial-scale=1, viewport-fit=cover',
  );

  let menuButton = page.getByRole('link', { name: 'Main menu' });
  await expect(menuButton).toHaveCSS('width', '56px');
  await expect(menuButton).toHaveCSS('height', '56px');
  await expect(menuButton.locator('..')).toHaveCSS('top', '48px');
  await expect(menuButton.locator('..')).toHaveCSS('right', '40px');
});

test('keeps the return-to-position button inside the safe area', async ({ page, app }) => {
  await page.setViewportSize({ width: 360, height: 780 });
  await app.open('/');
  await page.locator('html').evaluate((element) => {
    element.style.setProperty('--safe-area-right', '24px');
    element.style.setProperty('--safe-area-bottom', '20px');
  });

  await panMap(page);
  let returnButton = page.getByRole('button', { name: 'Return to position' });
  await expect(returnButton).toHaveCSS('width', '56px');
  await expect(returnButton).toHaveCSS('height', '56px');
  await expect(returnButton.locator('..')).toHaveCSS('right', '40px');
  await expect(returnButton.locator('..')).toHaveCSS('bottom', '16px');
});

test('renders active airspace below traffic and ownship', async ({ page, app }) => {
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, AIRSPACE_BROWSER_FIXTURE);
  await app.open('/');

  await app.emitInstruments(POSITION_A);
  await app.emit({
    topic: 'airspace',
    value: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'browser-fixture.txt', airspaceCount: 2 }],
    },
  });

  await expect
    .poll(() => readAirspaceMapState(page), { message: 'map to render the airspace layers' })
    .toEqual({
      featureCount: 2,
      layerOrder: [
        'airspace-inner-band',
        'airspace-outline',
        'traffic-fixed',
        'traffic-directional',
        'ownship-symbol',
      ],
      renderedLayerIds: ['airspace-inner-band', 'airspace-outline'],
    });
});

test('opens a tapped map position and updates its ownship relation', async ({ page, app }) => {
  await app.open('/');

  await app.emitInstruments(POSITION_A);
  await expectMapPosition(page, POSITION_A);

  let bounds = await page.locator('.maplibregl-canvas').boundingBox();
  if (!bounds) throw new Error('Map canvas is not visible');

  await page.mouse.click(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
  await expect(page).toHaveURL('/nearby/50.823000/6.186000');
  let sheet = page.getByRole('region', { name: 'Nearby' });
  await expect(sheet.getByText('Distance')).toBeVisible();
  await expect(sheet.getByText('0.0km', { exact: true })).toBeVisible();
  await expect(sheet.getByText('Bearing 0°')).toBeVisible();

  await app.emitInstruments(POSITION_B);
  await expect(sheet.getByText('0.1km', { exact: true })).toBeVisible();
  await expect(sheet.getByText('Bearing 212°')).toBeVisible();

  await sheet.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(sheet).not.toBeAttached();

  await app.open('/nearby/91/6.186');
  await expect(sheet.getByText('The selected map position is invalid.')).toBeVisible();
  await expect(sheet.getByRole('button', { name: 'Navigate here' })).not.toBeAttached();
  await sheet.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL('/');
});

test('shows the terrain and glide values of the selected position', async ({ page, app }) => {
  // A portrait sheet that fits the bearing and the L/D next to the large values.
  await page.setViewportSize({ width: 430, height: 932 });
  await app.open('/nearby/50.823000/6.186000');
  let sheet = page.getByRole('region', { name: 'Nearby' });
  await expect(sheet.getByText('No GPS position is available.')).toBeVisible();

  // A new ownship position requests the values again.
  await app.setPositionInspection({
    terrainElevationMeters: 642,
    glide: {
      arrival: { marginMeters: 410, status: 'reachable' },
      requiredGlideRatio: 24.2,
      stale: false,
    },
  });
  await app.emitInstruments(POSITION_A);
  await expect(sheet.getByText('642m', { exact: true })).toBeVisible();
  await expect(sheet.getByText('+410m', { exact: true })).toBeVisible();
  await expect(sheet.getByText('24', { exact: true })).toBeVisible();

  await app.setPositionInspection({
    terrainElevationMeters: 642,
    glide: {
      arrival: { marginMeters: -50, status: 'belowReserve' },
      requiredGlideRatio: null,
      stale: false,
    },
  });
  await app.emitInstruments(POSITION_B);
  await expect(sheet.getByText('−50m', { exact: true })).toBeVisible();
  await expect(sheet.getByText('99+', { exact: true })).toBeVisible();
});

test('shows overlapping nearby airspaces sorted by upper limit', async ({ page, app }) => {
  await page.setViewportSize({ width: 360, height: 780 });
  let airspaceFixture = structuredClone(AIRSPACE_BROWSER_FIXTURE);
  airspaceFixture.features[1].properties.name = 'SIV MARSEILLE NORD 1 EXTENDED AIRSPACE';
  airspaceFixture.features[1].properties.type = 29;
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, airspaceFixture);
  await app.open('/');
  await app.setNearbyFeatures({ airspaces: airspaceFixture.features });
  await emitAirspace(app, { type: 'active', generation: 1 });
  await expect.poll(() => readAirspaceMapState(page)).not.toBeNull();

  await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.182 });
  let airspaces = page.getByRole('region', { name: 'Airspaces' });
  await expect(airspaces.getByRole('listitem')).toHaveText([
    /Düsseldorf CTR\s+D\s+Class D\s+Control zone/,
    /SIV MARSEILLE NORD 1 EXTENDED AIRSPACE\s+E\s+Class E\s+Low-altitude overflight restriction/,
  ]);
  let longRow = airspaces.getByRole('listitem').nth(1);
  let name = airspaces.getByText('SIV MARSEILLE NORD 1 EXTENDED AIRSPACE');
  let detail = airspaces.getByText(/Low-altitude overflight restriction/);
  let nameBox = await name.boundingBox();
  let detailBox = await detail.boundingBox();
  if (!nameBox || !detailBox) throw new Error('Airspace row text is not visible');
  expect(detailBox.y).toBeGreaterThanOrEqual(nameBox.y + nameBox.height);
  for (let [value, overflow] of [
    [name, 'hidden'],
    [detail, 'clip visible'],
  ] as const) {
    await expect
      .poll(() =>
        value.evaluate((element) => {
          let style = getComputedStyle(element);
          return [style.overflow, style.textOverflow, style.whiteSpace];
        }),
      )
      .toEqual([overflow, 'ellipsis', 'nowrap']);
  }
  let rowBox = await longRow.boundingBox();
  let limitBox = await longRow.getByText('UNL').boundingBox();
  if (!rowBox || !limitBox) throw new Error('Airspace row is not visible');
  expect(detailBox.x + detailBox.width).toBeLessThanOrEqual(limitBox.x);
  expect(limitBox.x + limitBox.width).toBeLessThanOrEqual(rowBox.x + rowBox.width);
  await expect(longRow.getByRole('link')).toHaveCSS('border-width', '0px');
  let sheet = page.getByRole('region', { name: 'Nearby' });
  expect(await sheet.evaluate((element) => element.scrollWidth)).toBe(
    await sheet.evaluate((element) => element.clientWidth),
  );
});

test('sorts AGL airspace limits with the terrain elevation', async ({ page, app }) => {
  let airspaceFixture: GeoJSON.FeatureCollection<GeoJSON.Polygon, AirspaceProperties> =
    structuredClone(AIRSPACE_BROWSER_FIXTURE);
  // Without terrain, 200 m AGL is below 1000 ft MSL. With 642 m terrain, it is above.
  airspaceFixture.features[0].properties.lowerLimit = { referenceDatum: 0, unit: 0, value: 200 };
  airspaceFixture.features[1].properties.lowerLimit = { referenceDatum: 1, unit: 1, value: 1000 };
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, airspaceFixture);
  await app.open('/');
  await app.setPositionInspection({ terrainElevationMeters: 642, glide: null });
  await app.setNearbyFeatures({ airspaces: airspaceFixture.features });
  await emitAirspace(app, { type: 'active', generation: 1 });
  await expect.poll(() => readAirspaceMapState(page)).not.toBeNull();

  await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.182 });
  let airspaces = page.getByRole('region', { name: 'Airspaces' });
  await expect(airspaces.getByRole('listitem')).toHaveText([/Köln RMZ/, /Düsseldorf CTR/]);
});

test('shows a placeholder without nearby features', async ({ page, app }) => {
  await app.open('/nearby/50.82/6.15');
  let sheet = page.getByRole('region', { name: 'Nearby' });
  await expect(sheet.getByText('No GPS position is available.', { exact: true })).toBeVisible();
  await expect(sheet.getByText('Nothing at this point')).toBeVisible();
  await expect(sheet.getByText('No airspace, waypoints, or traffic here.')).toBeVisible();
  await expect(sheet.getByRole('heading')).toHaveCount(0);

  await sheet.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL('/');
  await emitAirspace(app, { type: 'unavailable' });
  await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.15 });
  await expect(sheet.getByText('Nothing at this point')).toBeVisible();
});

test('invalidates nearby airspaces when the catalog changes', async ({ page, app }) => {
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, AIRSPACE_BROWSER_FIXTURE);
  await app.open('/');
  await app.setNearbyFeatures({ airspaces: [AIRSPACE_BROWSER_FIXTURE.features[1]] });
  await emitAirspace(app, { type: 'active', generation: 1 });
  await expect.poll(() => readAirspaceMapState(page)).not.toBeNull();

  await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.19 });
  let airspaces = page.getByRole('region', { name: 'Airspaces' });
  await expect(airspaces.getByRole('listitem')).toHaveText(
    /Köln RMZ\s+E\s+Class E\s+Radio mandatory zone/,
  );
  await expect(airspaces.getByRole('link', { name: 'Köln RMZ' })).toHaveAttribute(
    'href',
    '/airspaces/1:0:1',
  );

  await app.setNearbyFeatures({ airspaces: [] });
  await emitAirspace(app, { type: 'unavailable' });
  await expect(page.getByText('Nothing at this point')).toBeVisible();
  await expect(airspaces).not.toBeAttached();
});

test('keeps nearby traffic membership while targets update', async ({ page, app }) => {
  await page.setViewportSize({ width: 360, height: 780 });
  await app.open('/');
  await app.emitInstruments(POSITION_A);
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A, TRAFFIC_B] });
  let selectedPosition = TRAFFIC_A.position;
  await expect
    .poll(() => readTrafficIdsAt(page, selectedPosition))
    .toEqual([TRAFFIC_B.id, TRAFFIC_A.id]);

  await clickMapPosition(page, selectedPosition);
  let traffic = page.getByRole('region', { name: 'Traffic' });
  await expect(traffic.getByRole('listitem')).toHaveText([
    /Tow plane\s*000002\s*\+100\s*m\s*500 m/,
    /Glider\s*000001\s*0\s*m\s*400 m/,
  ]);
  let firstTrafficRow = traffic.getByRole('listitem').first();
  let trafficLabel = firstTrafficRow.getByText('Tow plane');
  let trafficDetail = firstTrafficRow.getByText('000002');
  let trafficLabelBox = await trafficLabel.boundingBox();
  let trafficDetailBox = await trafficDetail.boundingBox();
  if (!trafficLabelBox || !trafficDetailBox) throw new Error('Traffic row text is not visible');
  expect(trafficDetailBox.y).toBeGreaterThanOrEqual(trafficLabelBox.y + trafficLabelBox.height);
  await expect(firstTrafficRow.locator('.traffic-symbol')).toHaveCSS('width', '40px');

  let updated = {
    ...TRAFFIC_A,
    position: { latitudeDegrees: 0, longitudeDegrees: 0 },
    trafficType: 'balloon' as const,
  };
  let unrelated = { ...TRAFFIC_A, id: '000003' };
  await app.emitTraffic({
    type: 'delta',
    value: { upserts: [updated, unrelated], removed: [TRAFFIC_B.id] },
  });
  await expect(traffic.getByRole('listitem')).toHaveText([
    /Tow plane\s*000002\s*\d+ s\s*\+100\s*m\s*500 m/,
    /Balloon\s*000001/,
  ]);

  let recovered = { ...TRAFFIC_B, trafficType: 'paraglider' as const };
  await app.emitTraffic({
    type: 'delta',
    value: { upserts: [recovered], removed: [] },
  });
  await expect(traffic.getByRole('listitem')).toHaveText([
    /Paraglider\s*000002\s*\+100\s*m\s*500 m/,
    /Balloon\s*000001/,
  ]);

  await app.emitTraffic({
    type: 'delta',
    value: { upserts: [], removed: [TRAFFIC_B.id] },
  });
  await traffic.getByRole('link', { name: /Paraglider 000002 .*Stale/ }).click();
  await expect(page).toHaveURL('/traffic/000002');
  await expect(page.getByText('Traffic not found.')).toBeVisible();
});

test('shows nearby results while the ownship moves', async ({ page, app }) => {
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, AIRSPACE_BROWSER_FIXTURE);
  await app.open('/');
  await app.emitInstruments(POSITION_A);
  await app.setNearbyFeatures({ airspaces: AIRSPACE_BROWSER_FIXTURE.features });
  await emitAirspace(app, { type: 'active', generation: 1 });
  await expect.poll(() => readAirspaceMapState(page)).not.toBeNull();
  let target = {
    ...TRAFFIC_A,
    position: { latitudeDegrees: 50.82, longitudeDegrees: 6.182 },
  };
  await app.emitTraffic({ type: 'snapshot', value: [target] });
  await expect.poll(() => readTrafficIdsAt(page, target.position)).toEqual([target.id]);

  // Repeated positions keep the dead reckoning running, so the map never becomes idle.
  await page.evaluate((gps) => {
    let fixes = 0;
    setInterval(() => {
      fixes += 1;
      let position = {
        ...gps.position,
        latitudeDegrees: gps.position.latitudeDegrees + fixes * 1e-5,
      };
      let { instruments } = window.__updraftApp!;
      window.__updraftFake!.emit({
        topic: 'instruments',
        value: {
          ...instruments.current,
          gps: { ...gps, position, trackDegrees: 0, groundSpeedMetersPerSecond: 10 },
        },
      });
    }, 100);
  }, POSITION_A);

  await clickMapPosition(page, target.position);
  let sheet = page.getByRole('region', { name: 'Nearby' });
  await expect(sheet.getByRole('link', { name: /000001/ })).toBeVisible();
  await expect(sheet.getByRole('link', { name: /Düsseldorf CTR/ })).toBeVisible();
});

test('shows nearby traffic climb with the climb average setting', async ({ page, app }) => {
  await app.open('/');
  await app.emit({
    topic: 'settings',
    value: settingsFixture({ climbAverageMethod: 'average30s' }),
  });
  await app.emitInstruments(POSITION_A);
  let climbing = {
    ...TRAFFIC_A,
    climb: { average20s: 1.2, average30s: 2.4, normalizedEma: 1.8, smoothed20s: 3.1 },
  };
  await app.emitTraffic({ type: 'snapshot', value: [climbing] });
  await expect.poll(() => readTrafficIdsAt(page, climbing.position)).toEqual([climbing.id]);

  await clickMapPosition(page, climbing.position);
  let traffic = page.getByRole('region', { name: 'Traffic' });
  await expect(traffic.getByRole('listitem')).toHaveText([/Glider\s*000001\s*\+2\.4\s*m\/s/]);
});

test('centers the map on an off-screen nearby URL', async ({ page, app }) => {
  let [point] = waypointsFixture.features;
  let offScreenWaypoints: GeoJSON.FeatureCollection<GeoJSON.Point, WaypointProperties> = {
    type: 'FeatureCollection',
    features: [{ ...point, geometry: { type: 'Point', coordinates: [0, 0] } }],
  };
  await page.addInitScript(
    ({ airspace, waypoints }) => {
      window.__updraftTestAirspaceData = airspace;
      window.__updraftTestWaypointData = waypoints;
    },
    {
      airspace: AIRSPACE_BROWSER_FIXTURE,
      waypoints: offScreenWaypoints,
    },
  );
  await app.open('/nearby/0/0');
  await app.setNearbyFeatures({ waypoints: offScreenWaypoints.features });
  await emitAirspace(app, { type: 'active', generation: 1 });
  await app.emit({
    topic: 'waypoints',
    value: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'local.cup', waypointCount: 1, warnings: [] }],
    },
  });

  let waypoints = page.getByRole('region', { name: 'Waypoints', exact: true });
  await expect(waypoints.getByRole('link', { name: /Point 0/ })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Airspaces' })).not.toBeAttached();
  expect(await readMapCenter(page)).toEqual({ latitudeDegrees: 0, longitudeDegrees: 0 });
  await expect(page.getByRole('button', { name: 'Return to position' })).not.toBeAttached();
});

test('finds off-screen traffic for a map selection', async ({ page, app }) => {
  await app.open('/');
  let target = { ...TRAFFIC_A, position: { latitudeDegrees: 0, longitudeDegrees: 0 } };
  await app.emitTraffic({ type: 'snapshot', value: [target] });

  // The selected position is off-screen, so the test fires the map click directly.
  await page.evaluate(() => {
    let map = window.__updraftApp?.mapState.map;
    if (!map) throw new Error('Map is not available');
    map.fire('click', { lngLat: { lat: 0, lng: 0 } });
  });
  await expect(page).toHaveURL('/nearby/0.000000/0.000000');

  let traffic = page.getByRole('region', { name: 'Traffic' });
  await expect(traffic.getByRole('listitem')).toHaveText([/Glider\s*000001/]);
});

test('resumes follow mode when the nearby page closes', async ({ page, app }) => {
  await app.open('/');
  await app.emitInstruments(POSITION_A);
  await expectMapPosition(page, POSITION_A);

  await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.182 });
  let [latitude, longitude] = new URL(page.url()).pathname.split('/').slice(2).map(Number);
  let selectedCenter = { latitudeDegrees: latitude, longitudeDegrees: longitude };
  await app.emitInstruments(POSITION_B);
  await expectMapPosition(page, POSITION_B, selectedCenter);

  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expectMapPosition(page, POSITION_B);
  await expect(page.getByRole('button', { name: 'Return to position' })).not.toBeAttached();
});

test('returns to the map history entry when the inspector opened from the map closes', async ({
  page,
  app,
}) => {
  await app.open('/');
  await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.182 });
  let sheet = page.getByRole('region', { name: 'Nearby' });

  await sheet.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(sheet).not.toBeAttached();

  // The map entry is the first entry, so Back leaves the application.
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('replaces the history entry of a direct nearby URL with the map', async ({ page, app }) => {
  await app.open('/nearby/50.823/6.186');
  let sheet = page.getByRole('region', { name: 'Nearby' });

  await sheet.getByRole('button', { name: 'Navigate here' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(sheet).not.toBeAttached();

  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('keeps follow mode off after a map drag while the inspector is open', async ({
  page,
  app,
}) => {
  await app.open('/');
  await app.emitInstruments(POSITION_A);
  await expectMapPosition(page, POSITION_A);
  await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.182 });
  await expect(page.getByRole('region', { name: 'Nearby' })).toBeVisible();

  let bounds = await page.locator('.maplibregl-canvas').boundingBox();
  if (!bounds) throw new Error('Map canvas is not visible');
  let start = { x: bounds.x + bounds.width * 0.75, y: bounds.y + bounds.height * 0.25 };
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move(start.x - 100, start.y + 50, { steps: 5 });
  await page.mouse.up();

  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(page.getByRole('button', { name: 'Return to position' })).toBeVisible();
  await page.waitForFunction(() => !window.__updraftApp!.mapState.map!.isMoving());
  let draggedCenter = await readMapCenter(page);
  await app.emitInstruments(POSITION_B);
  expect(await page.evaluate(() => window.__updraftApp!.mapState.followMode)).toBe(false);
  expect(await readMapCenter(page)).toEqual(draggedCenter);
});

for (let viewport of [
  { width: 360, height: 780 },
  { width: 844, height: 390 },
]) {
  test(`shows the selected position beside the sheet at ${viewport.width}x${viewport.height}`, async ({
    page,
    app,
  }) => {
    await page.setViewportSize(viewport);
    await app.open('/nearby/50.82/6.15');
    let sheet = page.getByRole('region', { name: 'Nearby' });
    await expect(sheet.getByText('Nothing at this point')).toBeVisible();

    await waitForCamera(page);
    let selected = await page.evaluate(() => {
      let map = window.__updraftApp!.mapState.map!;
      let point = map.project([6.15, 50.82]);
      let canvas = map.getCanvas().getBoundingClientRect();
      return { x: canvas.x + point.x, y: canvas.y + point.y };
    });
    let sheetBox = await sheet.boundingBox();
    if (!sheetBox) throw new Error('Sheet is not visible');
    if (viewport.width > viewport.height) {
      expect(selected.x).toBeGreaterThan(sheetBox.x + sheetBox.width);
    } else {
      expect(selected.y).toBeLessThan(sheetBox.y);
    }
  });
}

test('marks the selected position on the map', async ({ page, app }) => {
  await app.open('/nearby/50.82/6.15');
  await expect(page.getByText('Nothing at this point')).toBeVisible();

  let marker = page.locator('.selection-marker');
  await expect(marker).toHaveCSS('pointer-events', 'none');
  await waitForCamera(page);
  let selected = await page.evaluate(() => {
    let map = window.__updraftApp!.mapState.map!;
    let point = map.project([6.15, 50.82]);
    let canvas = map.getCanvas().getBoundingClientRect();
    return { x: canvas.x + point.x, y: canvas.y + point.y };
  });
  let box = await marker.boundingBox();
  if (!box) throw new Error('Selection marker is not visible');
  expect(box.x + box.width / 2).toBeCloseTo(selected.x, 0);
  expect(box.y + box.height / 2).toBeCloseTo(selected.y, 0);

  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(marker).not.toBeAttached();
});

test('replaces the nearby route for a map tap beside the sheet', async ({ page, app }) => {
  await page.setViewportSize({ width: 360, height: 780 });
  await app.open('/');
  await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.182 });
  let sheet = page.getByRole('region', { name: 'Nearby' });
  await expect(sheet.getByText('Nothing at this point')).toBeVisible();
  let halfHeight = (await sheet.boundingBox())?.height;

  // Full, then peek.
  let grabber = sheet.getByRole('button', { name: 'Resize panel' });
  await grabber.click();
  await grabber.click();
  await expect.poll(async () => (await sheet.boundingBox())?.height).toBeLessThan(halfHeight!);

  let firstUrl = page.url();
  await clickMapPosition(page, { latitudeDegrees: 50.83, longitudeDegrees: 6.19 });
  await expect(page).not.toHaveURL(firstUrl);
  await expect.poll(async () => (await sheet.boundingBox())?.height).toBe(halfHeight);

  await page.goBack();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(sheet).not.toBeAttached();
});

test('shows airspace details on direct visits and reloads', async ({ page, app }) => {
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, AIRSPACE_BROWSER_FIXTURE);
  await app.open('/airspaces/1:0:0');
  await emitAirspace(app, { type: 'active', generation: 1 });

  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Düsseldorf CTR');
  let sheet = page.getByRole('region', { name: 'Airspace', exact: true });
  await expect(sheet.getByText('Control zone')).toBeVisible();
  await expect(sheet.getByRole('definition').filter({ hasText: '5000 ft' })).toHaveText(
    /5000 ft\s+1524 m\s+max\. FL 120\s+≈ 3656 m \(QNH 1013\)/,
  );
  await app.emit({ topic: 'qnh', value: 1008 });
  await expect(sheet.getByText('≈ 3614 m (QNH 1008)')).toBeVisible();

  await page.reload();
  await page.waitForFunction(() => '__updraftFake' in window);
  await emitAirspace(app, { type: 'active', generation: 2 });
  await expect(page.getByText('Airspace not found.')).toBeVisible();
});

test('shows the horizontal distance to the airspace', async ({ page, app }) => {
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, AIRSPACE_BROWSER_FIXTURE);
  await app.open('/airspaces/1:0:0');
  await emitAirspace(app, { type: 'active', generation: 1 });
  let horizontal = page
    .getByRole('region', { name: 'Airspace', exact: true })
    .locator('dl > div')
    .filter({ hasText: 'Horizontal' });
  await expect(horizontal).toHaveText(/–/);

  await app.setAirspaceDistance({ inside: false, distanceMeters: 3210 });
  await app.emitInstruments(POSITION_A);
  await expect(horizontal).toHaveText(/3\.2\s*km/);

  await app.setAirspaceDistance({ inside: true, distanceMeters: 800 });
  await app.emitInstruments(POSITION_B);
  await expect(horizontal).toHaveText(/Inside/);
});

test('shows airspace not found for unavailable data and missing IDs', async ({ page, app }) => {
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, AIRSPACE_BROWSER_FIXTURE);
  await app.open('/airspaces/1:0:0');
  await emitAirspace(app, { type: 'unavailable' });
  await expect(page.getByText('Airspace not found.')).toBeVisible();

  await app.open('/airspaces/1:0:999');
  await emitAirspace(app, { type: 'active', generation: 1 });
  await expect(page.getByText('Airspace not found.')).toBeVisible();
});

/** The position that `openAirspaceList()` taps. */
const TAP_POINT: MapCenter = { latitudeDegrees: 50.82, longitudeDegrees: 6.17 };

/** Opens the map inspector from the map at a position inside `count` airspaces. */
async function openAirspaceList(
  page: Page,
  app: TestApp,
  count = 1,
  geometry: GeoJSON.Polygon = AIRSPACE_BROWSER_FIXTURE.features[0].geometry,
) {
  await page.setViewportSize({ width: 360, height: 780 });
  let features = Array.from({ length: count }, (_, index) => {
    let [feature] = AIRSPACE_BROWSER_FIXTURE.features;
    let id = `1:0:${index}`;
    let name = `Airspace ${index + 1}`;
    return { ...feature, id, geometry, properties: { ...feature.properties, id, name } };
  });
  await page.addInitScript(
    (data) => {
      window.__updraftTestAirspaceData = data;
    },
    { ...AIRSPACE_BROWSER_FIXTURE, features },
  );
  await app.open('/');
  await app.setNearbyFeatures({ airspaces: features });
  await emitAirspace(app, { type: 'active', generation: 1 });
  await expect.poll(() => readAirspaceMapState(page)).not.toBeNull();
  await clickMapPosition(page, TAP_POINT);
  let list = page.getByRole('region', { name: 'Nearby' });
  await expect(list.getByRole('link')).toHaveCount(count);
  return list;
}

async function openDirectAirspaceDetails(page: Page, app: TestApp) {
  await page.setViewportSize({ width: 360, height: 780 });
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, AIRSPACE_BROWSER_FIXTURE);
  await app.open('/airspaces/1:0:0');
  await emitAirspace(app, { type: 'active', generation: 1 });
  let details = page.getByRole('region', { name: 'Airspace', exact: true });
  await expect(details.getByRole('heading', { level: 1 })).toHaveText('Düsseldorf CTR');
  return details;
}

test('keeps the list while the airspace details are open in the sheet', async ({ page, app }) => {
  let list = await openAirspaceList(page, app, 20);
  let listUrl = page.url();
  await list.getByRole('button', { name: 'Resize panel' }).click();
  await waitForSheet(list);
  let row = list.getByRole('link', { name: /Airspace 18/ });
  await row.scrollIntoViewIfNeeded();
  await waitForScroll(list);
  let rowBox = await row.boundingBox();

  for (let back of ['header', 'system']) {
    await row.click();
    let details = page.getByRole('region', { name: 'Airspace', exact: true });
    await expect(details.getByRole('heading', { level: 1 })).toHaveText('Airspace 18');
    await expect(list).not.toBeAttached();

    if (back === 'header') await details.getByRole('button', { name: 'Back', exact: true }).click();
    else await page.goBack();
    await expect(page).toHaveURL(listUrl);
    await expect(details).not.toBeAttached();
    await expect.poll(() => row.boundingBox()).toEqual(rowBox);
  }
});

test('does not reload the list when the map moves behind the airspace details', async ({
  page,
  app,
}) => {
  let list = await openAirspaceList(page, app);
  let center = await readMapCenter(page);
  await list.getByRole('link').click();
  let details = page.getByRole('region', { name: 'Airspace', exact: true });
  await expect(details.getByRole('heading', { level: 1 })).toHaveText('Airspace 1');

  // A new search would not find the airspace.
  await app.setNearbyFeatures({ airspaces: [] });
  await page.evaluate(async () => {
    let map = window.__updraftApp!.mapState.map!;
    map.jumpTo({ center: [0, 0] });
    await map.once('idle');
  });
  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(details).not.toBeAttached();
  await expect(list.getByRole('link')).toHaveText(/Airspace 1/);
  await expect
    .poll(() => readMapCenter(page))
    .toEqual({
      latitudeDegrees: expect.closeTo(center.latitudeDegrees, 6),
      longitudeDegrees: expect.closeTo(center.longitudeDegrees, 6),
    });
});

/** Creates a polygon around the bounds of an airspace in degrees. */
function airspaceBox(west: number, south: number, east: number, north: number): GeoJSON.Polygon {
  return {
    type: 'Polygon',
    coordinates: [
      [
        [west, south],
        [east, south],
        [east, north],
        [west, north],
        [west, south],
      ],
    ],
  };
}

/** An airspace that fits into the visible map area at a zoom between 8 and 11. */
const WIDE_AIRSPACE = airspaceBox(6.1, 50.75, 6.5, 50.9);

type Box = { left: number; top: number; right: number; bottom: number };

/** Reads the screen position of `WIDE_AIRSPACE`, in CSS pixels. */
async function readWideAirspaceBox(page: Page): Promise<Box> {
  await waitForCamera(page);
  return page.evaluate(() => {
    let map = window.__updraftApp!.mapState.map!;
    let canvas = map.getCanvas().getBoundingClientRect();
    let { x: left, y: top } = map.project([6.1, 50.9]);
    let { x: right, y: bottom } = map.project([6.5, 50.75]);
    return {
      left: canvas.left + left,
      top: canvas.top + top,
      right: canvas.left + right,
      bottom: canvas.top + bottom,
    };
  });
}

/** Expects that `WIDE_AIRSPACE` is in the middle of `visible` and 32 px from its side edges. */
async function expectWideAirspaceFit(page: Page, visible: Box) {
  let box = await readWideAirspaceBox(page);
  expect(box.left).toBeCloseTo(visible.left + 32, 0);
  expect(box.right).toBeCloseTo(visible.right - 32, 0);
  expect((box.top + box.bottom) / 2).toBeCloseTo((visible.top + visible.bottom) / 2, 0);
}

/** Reads the map area beside the sheet in landscape, in CSS pixels. */
async function readVisibleMapArea(page: Page, sheet: Locator): Promise<Box> {
  let sheetBox = (await sheet.boundingBox())!;
  let map = (await page.locator('.maplibregl-canvas').boundingBox())!;
  expect(sheetBox.x).toBe(8);
  return {
    left: sheetBox.x + sheetBox.width,
    top: map.y,
    right: map.x + map.width,
    bottom: map.y + map.height,
  };
}

async function readCamera(page: Page) {
  await waitForCamera(page);
  let zoom = await page.evaluate(() => window.__updraftApp!.mapState.map!.getZoom());
  return { ...(await readMapCenter(page)), zoom };
}

async function openFirstAirspace(page: Page, list: Locator) {
  await list.getByRole('link').click();
  let details = page.getByRole('region', { name: 'Airspace', exact: true });
  await expect(details.getByRole('heading', { level: 1 })).toHaveText('Airspace 1');
  // The fit starts after the sheet shows the name.
  await page.waitForFunction(() =>
    window.__updraftApp!.mapState.map!.getLayer('selected-airspace-outline'),
  );
  return details;
}

/** Waits until the sheet has reached its new height. */
async function waitForSheet(sheet: Locator) {
  await sheet.evaluate((element) =>
    Promise.all(element.getAnimations().map((animation) => animation.finished)),
  );
}

/** Waits until the header of the sheet has its final size after a scroll of the list. */
async function waitForScroll(sheet: Locator) {
  await sheet.evaluate(async (element) => {
    // The browser sends the scroll event before the next animation frame.
    await new Promise(requestAnimationFrame);
    await Promise.all(
      element.getAnimations({ subtree: true }).map((animation) => animation.finished),
    );
  });
}

test('fits the camera to the airspace while its details are open', async ({ page, app }) => {
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  let camera = await readCamera(page);
  let details = await openFirstAirspace(page, list);

  let sheetTop = async () => (await details.boundingBox())!.y;
  let halfTop = await sheetTop();
  await expectWideAirspaceFit(page, { left: 0, top: 0, right: 360, bottom: halfTop });
  let halfCamera = await readCamera(page);

  // Full, then peek.
  let grabber = details.getByRole('button', { name: 'Resize panel' });
  await grabber.click();
  await expect.poll(sheetTop).toBe(24);
  expect(await readCamera(page)).toEqual(halfCamera);
  await grabber.click();
  await waitForSheet(details);
  let peekTop = await sheetTop();
  expect(peekTop).toBeGreaterThan(halfTop);
  await expectWideAirspaceFit(page, { left: 0, top: 0, right: 360, bottom: peekTop });
  await grabber.click();
  await expect.poll(sheetTop).toBe(halfTop);
  await expectWideAirspaceFit(page, { left: 0, top: 0, right: 360, bottom: halfTop });

  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(list).toBeVisible();
  await expect
    .poll(() => readCamera(page))
    .toEqual({
      latitudeDegrees: expect.closeTo(camera.latitudeDegrees, 6),
      longitudeDegrees: expect.closeTo(camera.longitudeDegrees, 6),
      zoom: 11,
    });
});

test('keeps the sheet height at peek between the airspace details and the list', async ({
  page,
  app,
}) => {
  let list = await openAirspaceList(page, app);
  await list.getByRole('link').click();
  let details = page.getByRole('region', { name: 'Airspace', exact: true });
  await expect(details.getByRole('button', { name: 'Today' })).toBeDisabled();

  // Full, then peek.
  let grabber = details.getByRole('button', { name: 'Resize panel' });
  await grabber.click();
  await grabber.click();
  await waitForSheet(details);
  let detailsTop = (await details.boundingBox())!.y;

  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(list).toBeVisible();
  expect((await list.boundingBox())!.y).toBe(detailsTop);
});

test('fits the camera to the airspace beside the sheet in landscape', async ({ page, app }) => {
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  let details = await openFirstAirspace(page, list);
  await page.setViewportSize({ width: 844, height: 390 });
  let canvas = page.locator('.maplibregl-canvas');

  await expect.poll(async () => (await details.boundingBox())!.x).toBe(8);
  let sheet = (await details.boundingBox())!;
  let map = (await canvas.boundingBox())!;
  await expect(async () => {
    await expectWideAirspaceFit(page, {
      left: sheet.x + sheet.width,
      top: 0,
      right: map.x + map.width,
      bottom: map.height,
    });
  }).toPass();
});

test('keeps the camera at full height in portrait and moves it in landscape', async ({
  page,
  app,
}) => {
  let portrait = { width: 360, height: 780 };
  let landscape = { width: 844, height: 390 };
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  let listCamera = await readCamera(page);
  await list.getByRole('button', { name: 'Resize panel' }).click();
  await waitForSheet(list);
  await page.setViewportSize(landscape);
  await expect(async () => {
    let visible = await readVisibleMapArea(page, list);
    let marker = (await page.locator('.selection-marker').boundingBox())!;
    expect(marker.x + marker.width / 2).toBeCloseTo((visible.left + visible.right) / 2, 0);
    expect(marker.y + marker.height / 2).toBeCloseTo((visible.top + visible.bottom) / 2, 0);
  }).toPass();

  let details = await openFirstAirspace(page, list);
  await expectWideAirspaceFit(page, await readVisibleMapArea(page, details));
  let detailsCamera = await readCamera(page);

  await page.setViewportSize(portrait);
  await expect.poll(async () => (await details.boundingBox())!.y).toBe(24);
  expect(await readCamera(page)).toEqual(detailsCamera);

  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(list).toBeVisible();
  let closeToListCamera = {
    latitudeDegrees: expect.closeTo(listCamera.latitudeDegrees, 6),
    longitudeDegrees: expect.closeTo(listCamera.longitudeDegrees, 6),
    zoom: listCamera.zoom,
  };
  await expect.poll(() => readCamera(page)).toEqual(closeToListCamera);
  await openFirstAirspace(page, list);
  expect(await readCamera(page)).toEqual(closeToListCamera);

  await page.setViewportSize(landscape);
  await expect(async () => {
    await expectWideAirspaceFit(page, await readVisibleMapArea(page, details));
  }).toPass();
});

test('keeps the bearing for the airspace fit', async ({ page, app }) => {
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  await page.evaluate(() => window.__updraftApp!.mapState.map!.setBearing(30));
  await openFirstAirspace(page, list);
  let { zoom } = await readCamera(page);
  expect(zoom).toBeLessThan(10);
  expect(await page.evaluate(() => window.__updraftApp!.mapState.map!.getBearing())).toBe(30);
});

test('keeps the tap point in the middle for an airspace that is too large', async ({
  page,
  app,
}) => {
  let list = await openAirspaceList(page, app, 1, airspaceBox(6, 48, 20, 58));
  await openFirstAirspace(page, list);
  let [latitude, longitude] = [TAP_POINT.latitudeDegrees, TAP_POINT.longitudeDegrees];
  await expect
    .poll(() => readCamera(page))
    .toEqual({
      latitudeDegrees: expect.closeTo(latitude, 2),
      longitudeDegrees: expect.closeTo(longitude, 2),
      zoom: 4,
    });
});

test('limits the zoom for a small airspace', async ({ page, app }) => {
  let list = await openAirspaceList(page, app, 1, airspaceBox(6.168, 50.818, 6.172, 50.822));
  await openFirstAirspace(page, list);
  await expect
    .poll(() => readCamera(page))
    .toEqual({
      latitudeDegrees: expect.closeTo(50.82, 4),
      longitudeDegrees: expect.closeTo(6.17, 4),
      zoom: 12,
    });
});

/**
 * Records the zoom of each camera move that follows.
 *
 * The clock of the page then advances by 100 ms in each animation frame, so a late frame does not
 * skip an animation.
 */
async function recordZooms(page: Page) {
  await page.evaluate(() => {
    let now = performance.now();
    performance.now = () => now;
    function advance() {
      now += 100;
      requestAnimationFrame(advance);
    }
    requestAnimationFrame(advance);

    let map = window.__updraftApp!.mapState.map!;
    let zooms = (window.__zooms = [] as number[]);
    map.on('zoom', () => zooms.push(map.getZoom()));
  });
}

/** Expects that the recorded zooms end at the initial zoom and contain steps of an animation. */
async function expectAnimatedZoomRestore(page: Page) {
  await expect.poll(() => page.evaluate(() => window.__zooms!.at(-1))).toBeCloseTo(11, 6);
  let zooms = await page.evaluate(() => window.__zooms!);
  expect(zooms.filter((zoom) => zoom > 9.1 && zoom < 10.9)).not.toEqual([]);
}

test('animates the camera back to the list', async ({ page, app }) => {
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  let details = await openFirstAirspace(page, list);
  // Full, then peek. At peek, the list has a different height than the details.
  let grabber = details.getByRole('button', { name: 'Resize panel' });
  await grabber.click();
  await grabber.click();
  await waitForCamera(page);
  await recordZooms(page);

  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expectAnimatedZoomRestore(page);
});

test('opens the airspace details again while the camera returns', async ({ page, app }) => {
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  let details = await openFirstAirspace(page, list);
  await waitForCamera(page);
  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await list.getByRole('link').click();
  await expect.poll(() => readHighlightedAirspaceIds(page)).toEqual(['1:0:0']);
  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expect.poll(async () => (await readCamera(page)).zoom).toBe(11);
});

test('restores the zoom and follows the ownship when the airspace details close', async ({
  page,
  app,
}) => {
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  await app.emitInstruments(POSITION_B);
  await openFirstAirspace(page, list);
  await waitForCamera(page);
  await recordZooms(page);

  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expectAnimatedZoomRestore(page);
  await expectMapPosition(page, POSITION_B);
});

test('restores the zoom when the airspace details close without a GPS position', async ({
  page,
  app,
}) => {
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  await openFirstAirspace(page, list);
  await waitForCamera(page);
  await recordZooms(page);

  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expectAnimatedZoomRestore(page);
});

test('restores the camera without follow mode when the airspace details close', async ({
  page,
  app,
}) => {
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  await app.emitInstruments(POSITION_B);
  await page.evaluate(() => (window.__updraftApp!.mapState.followSuspension!.resume = false));
  let camera = await readCamera(page);
  await openFirstAirspace(page, list);
  await waitForCamera(page);
  await recordZooms(page);

  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expectAnimatedZoomRestore(page);
  let { latitudeDegrees, longitudeDegrees } = await readCamera(page);
  expect(latitudeDegrees).toBeCloseTo(camera.latitudeDegrees, 6);
  expect(longitudeDegrees).toBeCloseTo(camera.longitudeDegrees, 6);
});

test('restores the zoom for a map tap beside direct airspace details', async ({ page, app }) => {
  await openDirectAirspaceDetails(page, app);
  await app.emitInstruments(POSITION_B);
  await expect.poll(async () => (await readCamera(page)).zoom).toBe(12);

  await app.setNearbyFeatures({ airspaces: [AIRSPACE_BROWSER_FIXTURE.features[0]] });
  await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.17 });
  let list = page.getByRole('region', { name: 'Nearby' });
  await expect(list.getByRole('link')).toHaveText(/Düsseldorf CTR/);
  expect((await readCamera(page)).zoom).toBe(11);
});

test('restores the zoom for a map tap beside the airspace details', async ({ page, app }) => {
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  await openFirstAirspace(page, list);
  await expect.poll(async () => (await readCamera(page)).zoom).not.toBe(11);

  await clickMapPosition(page, { latitudeDegrees: 50.85, longitudeDegrees: 6.4 });
  await expect(list.getByRole('link')).toHaveText(/Airspace 1/);
  expect(await readCamera(page)).toEqual({
    latitudeDegrees: expect.closeTo(50.85, 2),
    longitudeDegrees: expect.closeTo(6.4, 2),
    zoom: 11,
  });
});

test('searches with the zoom of the map tap beside the airspace details', async ({ page, app }) => {
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  await openFirstAirspace(page, list);
  expect((await readCamera(page)).zoom).toBeLessThan(10);

  let tap = { latitudeDegrees: 50.85, longitudeDegrees: 6.4 };
  // The target is 18 pixels from the tap, but more than 60 pixels at the restored zoom.
  let position = await page.evaluate(({ latitudeDegrees, longitudeDegrees }) => {
    let map = window.__updraftApp!.mapState.map!;
    let { x, y } = map.project([longitudeDegrees, latitudeDegrees]);
    let { lng, lat } = map.unproject([x + 18, y]);
    return { latitudeDegrees: lat, longitudeDegrees: lng };
  }, tap);
  await app.emitTraffic({ type: 'snapshot', value: [{ ...TRAFFIC_A, position }] });

  await clickMapPosition(page, tap);
  await expect(list.getByRole('link', { name: /^Glider 000001/ })).toBeVisible();
  expect((await readCamera(page)).zoom).toBe(11);
});

test('limits the search for waypoints but not for traffic at a low zoom', async ({ page, app }) => {
  await app.open('/');
  await app.emitInstruments(POSITION_A);
  let tap = { latitudeDegrees: 50.82, longitudeDegrees: 7 };
  // At this zoom, 18 pixels are more than 50 km.
  let position = await page.evaluate(({ latitudeDegrees, longitudeDegrees }) => {
    let fake = window.__updraftFake as UpdraftClient;
    let nearbyFeatures = fake.nearbyFeatures.bind(fake);
    fake.nearbyFeatures = (position, radius) => {
      window.__waypointRadius = radius;
      return nearbyFeatures(position, radius);
    };
    let map = window.__updraftApp!.mapState.map!;
    map.setZoom(4);
    let { x, y } = map.project([longitudeDegrees, latitudeDegrees]);
    let { lng, lat } = map.unproject([x + 18, y]);
    return { latitudeDegrees: lat, longitudeDegrees: lng };
  }, tap);
  await app.emitTraffic({ type: 'snapshot', value: [{ ...TRAFFIC_A, position }] });

  await clickMapPosition(page, tap);
  let list = page.getByRole('region', { name: 'Nearby' });
  await expect(list.getByRole('link', { name: /^Glider 000001/ })).toBeVisible();
  // 24 pixels at zoom 6.
  expect(await page.evaluate(() => window.__waypointRadius)).toBeCloseTo(18_523, -3);
});

test('restores the zoom at the tap point after a detour from the airspace details', async ({
  page,
  app,
}) => {
  let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
  let camera = await readCamera(page);
  await openFirstAirspace(page, list);
  await expect.poll(async () => (await readCamera(page)).zoom).not.toBe(11);
  await page.getByRole('link', { name: 'Main menu' }).click();
  await expect(page).toHaveURL('/menu');
  await page.goBack();
  await expect.poll(async () => (await readCamera(page)).zoom).not.toBe(11);

  await page.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(list).toBeVisible();
  await expect
    .poll(() => readCamera(page))
    .toEqual({
      latitudeDegrees: expect.closeTo(camera.latitudeDegrees, 5),
      longitudeDegrees: expect.closeTo(camera.longitudeDegrees, 5),
      zoom: 11,
    });
});

test('keeps the camera after a drag before the airspace loads', async ({ page, app }) => {
  await page.setViewportSize({ width: 360, height: 780 });
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, AIRSPACE_BROWSER_FIXTURE);
  await app.open('/airspaces/1:0:0');
  let details = page.getByRole('region', { name: 'Airspace', exact: true });
  await expect(details.getByText('Airspace not found.')).toBeVisible();
  await waitForSheet(details);
  await page.mouse.move(180, 150);
  await page.mouse.down();
  await page.mouse.move(240, 200, { steps: 5 });
  await page.mouse.up();
  let moved = await readCamera(page);

  await emitAirspace(app, { type: 'active', generation: 1 });
  await expect.poll(() => readHighlightedAirspaceIds(page)).toEqual(['1:0:0']);
  expect(await readCamera(page)).toEqual(moved);
});

for (let gesture of ['drag', 'zoom']) {
  test(`keeps the camera after a ${gesture} while the airspace details are open`, async ({
    page,
    app,
  }) => {
    let list = await openAirspaceList(page, app, 1, WIDE_AIRSPACE);
    let details = await openFirstAirspace(page, list);
    let fitted = await readCamera(page);

    await page.mouse.move(180, 150);
    if (gesture === 'drag') {
      await page.mouse.down();
      await page.mouse.move(240, 200, { steps: 5 });
      await page.mouse.up();
    } else {
      await page.mouse.wheel(0, -300);
    }
    await expect.poll(() => readCamera(page)).not.toEqual(fitted);
    let moved = await readWideAirspaceBox(page);

    // Full, then peek, then half.
    let grabber = details.getByRole('button', { name: 'Resize panel' });
    for (let size = 0; size < 3; size++) {
      await grabber.click();
      expect(await readWideAirspaceBox(page)).toEqual({
        left: expect.closeTo(moved.left, 2),
        top: expect.closeTo(moved.top, 2),
        right: expect.closeTo(moved.right, 2),
        bottom: expect.closeTo(moved.bottom, 2),
      });
    }

    let { zoom } = await readCamera(page);
    await details.getByRole('button', { name: 'Back', exact: true }).click();
    await expect(list).toBeVisible();
    expect(await readCamera(page)).toMatchObject({ zoom });
    expect((await readWideAirspaceBox(page)).left).toBeCloseTo(moved.left, 2);

    // The details fit the airspace again when they open again.
    await openFirstAirspace(page, list);
    await expect
      .poll(() => readCamera(page))
      .toEqual({
        latitudeDegrees: expect.closeTo(fitted.latitudeDegrees, 6),
        longitudeDegrees: expect.closeTo(fitted.longitudeDegrees, 6),
        zoom: expect.closeTo(fitted.zoom, 6),
      });
  });
}

test('highlights the airspace only while its details are open', async ({ page, app }) => {
  let list = await openAirspaceList(page, app, 2);
  let row = list.getByRole('link', { name: /Airspace 2/ });
  expect(await readHighlightedAirspaceIds(page)).toEqual([]);

  let menuLink = page.getByRole('link', { name: 'Main menu' });
  let backToMap = page.getByRole('button', { name: 'Back to map' });
  let closeDetails = [
    () => page.getByRole('button', { name: 'Back', exact: true }).click(),
    async () => {
      await menuLink.click();
      await expect(page).toHaveURL('/menu');
      await expect.poll(() => readHighlightedAirspaceIds(page)).toEqual([]);
      await page.goBack();
      await expect.poll(() => readHighlightedAirspaceIds(page)).toEqual(['1:0:1']);
      await page.goBack();
    },
    () => clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.17 }),
    () => backToMap.click(),
  ];
  for (let close of closeDetails) {
    await row.click();
    await expect.poll(() => readHighlightedAirspaceIds(page)).toEqual(['1:0:1']);
    await close();
    await expect.poll(() => readHighlightedAirspaceIds(page)).toEqual([]);
  }
});

test('removes the airspace highlight when the catalog changes', async ({ page, app }) => {
  let details = await openDirectAirspaceDetails(page, app);
  await expect.poll(() => readHighlightedAirspaceIds(page)).toEqual(['1:0:0']);

  await emitAirspace(app, { type: 'active', generation: 2 });
  await expect(details.getByText('Airspace not found.')).toBeVisible();
  await expect(details.getByRole('heading', { level: 1 })).toHaveText('Airspace');
  await expect.poll(() => readHighlightedAirspaceIds(page)).toEqual([]);
});

test('removes the list and the airspace details from the history on close', async ({
  page,
  app,
}) => {
  let list = await openAirspaceList(page, app);
  await list.getByRole('link').click();
  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(page.getByRole('button', { name: 'Back to map' })).not.toBeAttached();

  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('selects a new position for a map tap beside the airspace details', async ({ page, app }) => {
  let list = await openAirspaceList(page, app);
  let firstListUrl = page.url();
  await list.getByRole('link').click();
  await expect.poll(() => readHighlightedAirspaceIds(page)).toEqual(['1:0:0']);
  await app.setNearbyFeatures({ airspaces: [] });
  await clickMapPosition(page, { latitudeDegrees: 50.825, longitudeDegrees: 6.19 });
  await expect(list.getByText('Nothing at this point')).toBeVisible();
  await expect(page).not.toHaveURL(firstListUrl);

  await page.goBack();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(list).not.toBeAttached();
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('closes the sheet after a detour from the airspace details', async ({ page, app }) => {
  let list = await openAirspaceList(page, app);
  let listUrl = page.url();
  await list.getByRole('link').click();
  // A second click would cancel the navigation to the details.
  await expect(list).not.toBeAttached();
  await page.getByRole('link', { name: 'Main menu' }).click();
  await expect(page).toHaveURL('/menu');
  await page.goBack();

  await page.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page).toHaveURL(listUrl);
  await page.goForward();
  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(list).not.toBeAttached();
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

for (let screen of ['list', 'details']) {
  test(`removes the ${screen} from the history on close after a detour`, async ({ page, app }) => {
    let list = await openAirspaceList(page, app);
    if (screen === 'details') {
      await list.getByRole('link').click();
      await expect(list).not.toBeAttached();
    }
    let sheetUrl = page.url();
    await page.getByRole('link', { name: 'Main menu' }).click();
    await page.getByRole('link', { name: 'Settings' }).click();
    await expect(page).toHaveURL('/settings');
    await page.goBack();
    await expect(page).toHaveURL('/menu');
    await page.goBack();
    await expect(page).toHaveURL(sheetUrl);

    await page.getByRole('button', { name: 'Back to map' }).click();
    await expect(page).toHaveURL((url) => url.pathname === '/');
    await page.goBack();
    await expect(page).toHaveURL('about:blank');
  });
}

for (let action of ['Back to map', 'Navigate here']) {
  test(`goes to the map from an inspector that opened from Navigation with "${action}"`, async ({
    page,
    app,
  }) => {
    await app.open('/');
    await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.182 });
    await page.getByRole('button', { name: 'Back to map' }).click();
    await expect(page).toHaveURL((url) => url.pathname === '/');
    await openRecentMapPosition(page, app);

    await page.getByRole('button', { name: action }).click();
    await expect(page).toHaveURL((url) => url.pathname === '/');
    await page.goBack();
    await expect(page).toHaveURL('/navigation');
  });
}

test('returns to the map entry after a second map tap', async ({ page, app }) => {
  await app.open('/');
  await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.182 });
  let firstUrl = page.url();
  await clickMapPosition(page, { latitudeDegrees: 50.825, longitudeDegrees: 6.19 });
  await expect(page).not.toHaveURL(firstUrl);

  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('returns to the map entry from an older inspector entry', async ({ page, app }) => {
  await app.open('/');
  await clickMapPosition(page, { latitudeDegrees: 50.82, longitudeDegrees: 6.182 });
  let inspectorUrl = page.url();
  await openRecentMapPosition(page, app);
  await page.goBack();
  await expect(page).toHaveURL('/navigation');
  await page.goBack();
  await expect(page).toHaveURL('/menu');
  await page.goBack();
  await expect(page).toHaveURL(inspectorUrl);

  await page.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('replaces direct airspace details with the map on close after a detour', async ({
  page,
  app,
}) => {
  let details = await openDirectAirspaceDetails(page, app);
  await page.getByRole('link', { name: 'Main menu' }).click();
  await expect(page).toHaveURL('/menu');
  await page.goBack();
  await details.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');

  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('replaces direct airspace details with the map on close', async ({ page, app }) => {
  let details = await openDirectAirspaceDetails(page, app);
  await expect(details.getByRole('button', { name: 'Back', exact: true })).not.toBeAttached();
  await expect(page.getByRole('button', { name: 'Return to position' })).not.toBeAttached();
  expect(await page.evaluate(() => window.__updraftApp!.mapState.followMode)).toBe(false);
  await details.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(details).not.toBeAttached();

  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('returns to the map after a map tap beside direct airspace details', async ({ page, app }) => {
  await openDirectAirspaceDetails(page, app);
  await expect.poll(() => readHighlightedAirspaceIds(page)).toEqual(['1:0:0']);
  await clickMapPosition(page, { latitudeDegrees: 50.838, longitudeDegrees: 6.17 });
  let list = page.getByRole('region', { name: 'Nearby' });
  await expect(list.getByText('Nothing at this point')).toBeVisible();

  await page.goBack();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(list).not.toBeAttached();
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('treats reloaded airspace details as a direct entry', async ({ page, app }) => {
  let list = await openAirspaceList(page, app);
  let listUrl = page.url();
  await list.getByRole('link').click();
  await expect(page.getByRole('button', { name: 'Back', exact: true })).toBeVisible();

  // The link drops the test mode, which the app needs outside Tauri.
  await page.evaluate(() => history.replaceState(history.state, '', '?testMode=1'));
  await page.reload();
  await expect(page.getByRole('button', { name: 'Back to map' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Back', exact: true })).not.toBeAttached();
  await page.goBack();
  await expect(page).toHaveURL(listUrl);
});

test('omits an unclassified airspace class', async ({ page, app }) => {
  let fixture = structuredClone(AIRSPACE_BROWSER_FIXTURE) as GeoJSON.FeatureCollection<
    GeoJSON.Polygon,
    AirspaceProperties
  >;
  fixture.features[0].properties.icaoClass = 8;
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, fixture);
  await app.open('/airspaces/1:0:0');
  await emitAirspace(app, { type: 'active', generation: 1 });

  let sheet = page.getByRole('region', { name: 'Airspace', exact: true });
  await expect(sheet.getByText('Control zone')).toBeVisible();
  await expect(sheet.getByText(/^(Class|Unclassified)/)).toHaveCount(0);
});

test('retries an airspace source read failure', async ({ page, app }) => {
  await page.addInitScript(() => {
    window.__updraftTestAirspaceData = '/missing-airspace.geojson';
  });
  await app.open('/airspaces/1:0:0');
  await emitAirspace(app, { type: 'active', generation: 1 });

  let retry = page.getByRole('button', { name: 'Retry' });
  await expect(page.getByText('The airspace could not be loaded.')).toBeVisible();
  await expect(retry).toBeVisible();

  await page.evaluate(async (data) => {
    let source = window.__updraftApp?.mapState.map?.getSource<GeoJSONSource>('airspace');
    if (!source) throw new Error('Airspace source is not available');
    await source.setData(data);
  }, AIRSPACE_BROWSER_FIXTURE);
  await retry.click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Düsseldorf CTR');
});

test('shows complete traffic details on direct visits and reloads', async ({ page, app }) => {
  await app.open(`/traffic/${TRAFFIC_A.id}`);
  await app.emitInstruments(POSITION_A);
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });

  let details = page.getByRole('region', { name: 'Traffic' });
  await expect(details.getByRole('heading', { level: 1 })).toHaveText('Glider');
  await expect(details.getByRole('button', { name: 'Back', exact: true })).not.toBeAttached();
  await expect(details).toMatchAriaSnapshot(`
    - region "Traffic":
      - term: Altitude
      - definition: 400 m MSL
      - term: Received by
      - definition: FLARM
      - term: ID
      - definition: "000001"
  `);

  await page.reload();
  await page.waitForFunction(() => '__updraftFake' in window);
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Glider');
});

test('updates and retains traffic details', async ({ page, app }) => {
  await app.open(`/traffic/${TRAFFIC_A.id}`);
  await app.emitInstruments(POSITION_A);
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });

  let movedTarget = {
    ...TRAFFIC_A,
    position: POSITION_B.position,
    altitudeMslMeters: 450,
    stale: true,
  };
  await app.emitTraffic({
    type: 'delta',
    value: { upserts: [movedTarget], removed: [] },
  });
  await expect(page.getByText('450 m MSL')).toBeVisible();

  await app.emitInstruments(POSITION_C);
  await expect.poll(() => readTrafficIdsAt(page, POSITION_B.position)).toEqual([TRAFFIC_A.id]);
  await app.emitTraffic({
    type: 'delta',
    value: { upserts: [], removed: [TRAFFIC_A.id] },
  });
  await expect(page.getByText('450 m MSL')).toBeVisible();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Glider');
  // The map keeps the mark at the last position, but not the symbol.
  await expect.poll(() => readTrafficIdsAt(page, POSITION_B.position)).toEqual([]);
  let readMark = () =>
    page.evaluate(() => {
      let source = window.__updraftApp!.mapState.map!.getSource<GeoJSONSource>('selected-traffic');
      return source!.getData();
    });
  await expect.poll(readMark).toMatchObject({
    features: [
      { properties: { kind: 'target' }, geometry: { coordinates: [6.187, 50.824] } },
      { properties: { kind: 'line' } },
      { properties: { kind: 'label', text: '0.1 km  212°' } },
    ],
  });

  await app.emitTraffic({
    type: 'delta',
    value: { upserts: [TRAFFIC_A], removed: [] },
  });
  await expect(page.getByText('400 m MSL')).toBeVisible();
});

test('forgets the open traffic target of a replay when the replay ends', async ({ page, app }) => {
  await app.open(`/traffic/${TRAFFIC_A.id}`);
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });
  await expect(page.getByText('Received by')).toBeVisible();

  await app.emitMode([{ topic: 'replay', value: null }]);
  await expect(page.getByText('Traffic not found.')).toBeVisible();

  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });
  await expect(page.getByText('Received by')).toBeVisible();
});

test('shows data from WeGlide only with WeGlide Live traffic, and not in a replay', async ({
  page,
  app,
}) => {
  await app.open(`/traffic/${TRAFFIC_A.id}`);
  await app.setWeglideGlider(weglideGlider());
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });
  let link = page.getByRole('link', { name: 'Lena Vogt' });
  await expect(link).toBeVisible();
  let title = page.getByRole('heading', { level: 1 });
  await expect(title).toHaveText('Lena Vogt');
  await page.getByRole('button', { name: 'Edit data' }).click();
  await expect(page.getByRole('textbox', { name: 'Pilot' })).toHaveValue('Lena Vogt');
  await page.getByRole('button', { name: 'Close' }).last().click();

  await app.emit({ topic: 'settings', value: settingsFixture({ ognTraffic: false }) });
  await expect(link).not.toBeAttached();
  await expect(title).toHaveText('Glider');
  await app.emit({ topic: 'settings', value: settingsFixture() });
  await expect(link).toBeVisible();

  await app.emitMode([{ topic: 'replay', value: REPLAY }]);
  await app.emitInstruments(POSITION_A);
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });
  await clickMapPosition(page, TRAFFIC_A.position);
  await page.getByRole('link', { name: /Glider/ }).click();
  await expect(page.getByText('Received by')).toBeVisible();
  await expect(title).toHaveText('Glider');
  await expect(link).not.toBeAttached();
});

test('does not ask WeGlide about the position of a replay', async ({ page, app }) => {
  await app.open(`/traffic/${TRAFFIC_A.id}`);
  await page.evaluate(() => {
    window.__weglideLatitudes = [];
    let client: UpdraftClient = window.__updraftFake!;
    client.loadWeglideGlider = async (_radioId, { latitudeDegrees }) => {
      window.__weglideLatitudes!.push(latitudeDegrees);
      return null;
    };
  });
  await app.emit({ topic: 'replay', value: REPLAY });
  let replayed = { ...TRAFFIC_A, position: { latitudeDegrees: 10, longitudeDegrees: 6 } };
  await app.emitTraffic({ type: 'snapshot', value: [replayed] });
  await expect(page.getByText('Received by')).toBeVisible();

  await app.emitMode([{ topic: 'replay', value: null }]);
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });
  await expect(page.getByText('Received by')).toBeVisible();
  await expect
    .poll(() => page.evaluate(() => window.__weglideLatitudes))
    .toEqual([TRAFFIC_A.position.latitudeDegrees]);
});

test('shows a buddy on the map and in the results', async ({ page, app }) => {
  await app.open('/');
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });
  let record = trafficRecord({ buddyColor: 'yellow' });
  await app.emit({ topic: 'trafficRecords', value: { [TRAFFIC_A.id]: record } });
  let readRings = () =>
    page.evaluate(() => {
      let { map } = window.__updraftApp!.mapState;
      if (!map?.getLayer('traffic-buddy-ring')) return [];
      let rings = map.queryRenderedFeatures({ layers: ['traffic-buddy-ring'] });
      return rings.map(({ id, properties }) => [id, properties.buddyColor]);
    });
  await expect.poll(readRings).toEqual([[TRAFFIC_A.id, 'yellow']]);

  await clickMapPosition(page, TRAFFIC_A.position);
  let row = page.getByRole('region', { name: 'Traffic' }).getByRole('listitem');
  await expect(row.locator('.buddy-ring')).toHaveCSS('border-color', 'rgb(255, 240, 133)');
});

test('marks a traffic target as the own aircraft in its details', async ({ page, app }) => {
  let fleet = fleetFixture();
  let [ls8] = fleet.aircraft;
  await app.open(`/traffic/${TRAFFIC_A.id}`);
  await app.emit({ topic: 'aircraft', value: fleet });
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });

  let ownAircraft = page.getByRole('switch', { name: 'This is me' });
  await ownAircraft.click();
  ls8!.radioIds.push(TRAFFIC_A.id);
  await app.emit({ topic: 'aircraft', value: fleet });
  await app.emitTraffic({ type: 'delta', value: { upserts: [], removed: [TRAFFIC_A.id] } });
  await expect(ownAircraft).toBeChecked();
  await ownAircraft.click();

  expect(await app.settingsCommands()).toEqual([
    ['changeAircraft', ls8!.id, { type: 'addRadioId', radioId: TRAFFIC_A.id }],
    ['changeAircraft', ls8!.id, { type: 'removeRadioId', radioId: TRAFFIC_A.id }],
  ]);

  let random = { ...TRAFFIC_A, id: `random:${TRAFFIC_A.id}` };
  await app.open(`/traffic/${random.id}`);
  await app.emit({ topic: 'aircraft', value: fleetFixture() });
  await app.emitTraffic({ type: 'snapshot', value: [random] });
  await expect(page.getByText('Received by')).toBeVisible();
  await expect(ownAircraft).toBeHidden();
});

test('marks a traffic target as a buddy in its details', async ({ page, app }) => {
  await app.open(`/traffic/${TRAFFIC_A.id}`);
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });

  let buddy = page.getByRole('group', { name: 'Buddy' });
  await buddy.getByRole('button', { name: 'Blue' }).click();
  let record = trafficRecord({ buddyColor: 'blue' });
  await app.emit({ topic: 'trafficRecords', value: { [TRAFFIC_A.id]: record } });
  await buddy.getByRole('button', { name: 'Blue', pressed: true }).click();

  expect(await app.settingsCommands()).toEqual([
    ['setBuddyColor', TRAFFIC_A.id, 'blue'],
    ['setBuddyColor', TRAFFIC_A.id, null],
  ]);

  let random = { ...TRAFFIC_A, id: `random:${TRAFFIC_A.id}` };
  await app.open(`/traffic/${random.id}`);
  await app.emitTraffic({ type: 'snapshot', value: [random] });
  await expect(page.getByText('Received by')).toBeVisible();
  await expect(buddy).toBeHidden();
});

test('edits the data of a traffic target in its details', async ({ page, app }) => {
  await app.open(`/traffic/${TRAFFIC_A.id}`);
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });

  await page.getByRole('button', { name: 'Edit data' }).click();
  await page.getByLabel('Pilot').fill('Jane Doe');
  await page.getByLabel('Note').fill('Tow pilot');
  await page.getByRole('button', { name: 'Save' }).click();
  let entered = enteredValues({ pilot: 'Jane Doe', note: 'Tow pilot' });
  expect(await app.settingsCommands()).toEqual([['setEnteredValues', TRAFFIC_A.id, entered]]);

  let value = { [TRAFFIC_A.id]: trafficRecord({ entered }) };
  await app.emit({ topic: 'trafficRecords', value });
  await expect(page.getByRole('button', { name: 'From you: Pilot, Note' })).toBeVisible();

  let random = { ...TRAFFIC_A, id: `random:${TRAFFIC_A.id}` };
  await app.open(`/traffic/${random.id}`);
  await app.emitTraffic({ type: 'snapshot', value: [random] });
  await expect(page.getByText('Received by')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Edit data' })).toBeHidden();
});

test('shows traffic not found for missing IDs', async ({ page, app }) => {
  await app.open('/traffic/999999');
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });
  await expect(page.getByText('Traffic not found.')).toBeVisible();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('999999');
});

test('keeps the results while the inspector details are open', async ({ page, app }) => {
  await page.addInitScript((data) => {
    window.__updraftTestAirspaceData = data;
  }, AIRSPACE_BROWSER_FIXTURE);
  await app.open('/');
  await app.setNearbyFeatures({ airspaces: AIRSPACE_BROWSER_FIXTURE.features });
  await emitAirspace(app, { type: 'active', generation: 1 });

  let selectedPosition = { latitudeDegrees: 50.82, longitudeDegrees: 6.182 };
  let trafficTarget = { ...TRAFFIC_A, position: selectedPosition };
  await app.emitTraffic({ type: 'snapshot', value: [trafficTarget] });
  await expect.poll(() => readAirspaceMapState(page)).not.toBeNull();
  await expect.poll(() => readTrafficIdsAt(page, selectedPosition)).toEqual([TRAFFIC_A.id]);

  await clickMapPosition(page, selectedPosition);
  let nearbyUrl = page.url();
  let airspaces = page.getByRole('region', { name: 'Airspaces' });
  let traffic = page.getByRole('region', { name: 'Traffic' });
  await expect(airspaces.getByRole('listitem')).toHaveText([
    /Düsseldorf CTR\s+D\s+Class D\s+Control zone/,
    /Köln RMZ\s+E\s+Class E\s+Radio mandatory zone/,
  ]);
  await expect(traffic.getByRole('listitem')).toHaveText(/Glider\s*000001\s*400 m/);

  await airspaces.getByRole('link', { name: 'Köln RMZ' }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Köln RMZ');
  await page.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page).toHaveURL(nearbyUrl);
  await expect(traffic.getByRole('link', { name: /^Glider 000001/ })).toBeVisible();

  await traffic.getByRole('link', { name: /^Glider 000001/ }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Glider');
  await app.emitTraffic({
    type: 'delta',
    value: {
      upserts: [{ ...trafficTarget, position: { latitudeDegrees: 0, longitudeDegrees: 0 } }],
      removed: [],
    },
  });
  await expect.poll(() => readTrafficIdsAt(page, selectedPosition)).toEqual([]);

  // A new search would find neither the airspaces nor the target.
  await app.setNearbyFeatures({ airspaces: [] });
  await page.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page).toHaveURL(nearbyUrl);
  await expect(traffic.getByRole('link', { name: /^Glider 000001/ })).toBeVisible();
  await expect(airspaces.getByRole('listitem')).toHaveText([
    /Düsseldorf CTR\s+D\s+Class D\s+Control zone/,
    /Köln RMZ\s+E\s+Class E\s+Radio mandatory zone/,
  ]);
});

/** Opens the details of `TRAFFIC_A` from the results at its position. */
async function openTrafficFromList(page: Page, app: TestApp) {
  await page.setViewportSize({ width: 360, height: 780 });
  await app.open('/');
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });
  await clickMapPosition(page, TRAFFIC_A.position);
  let list = page.getByRole('region', { name: 'Nearby' });
  await list.getByRole('link', { name: /^Glider 000001/ }).click();
  let details = page.getByRole('region', { name: 'Traffic' });
  await expect(details.getByRole('heading', { level: 1 })).toHaveText('Glider');
  return { list, details };
}

test('keeps the origin of traffic details from the results and from Navigation', async ({
  page,
  app,
}) => {
  let { list, details } = await openTrafficFromList(page, app);
  let back = details.getByRole('button', { name: 'Back', exact: true });
  await expect(back).toBeVisible();

  let recent = { type: 'traffic', id: TRAFFIC_A.id } as const;
  await app.emit({ topic: 'recentTargets', value: [{ target: recent }] });
  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'Navigation', exact: true }).click();
  await page.getByRole('link', { name: TRAFFIC_A.id, exact: true }).click();
  await expect(details).toBeVisible();
  await expect(back).not.toBeAttached();
  await page.goBack();
  await expect(page).toHaveURL('/navigation');

  await page.goForward();
  await details.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await page.goBack();
  await expect(page).toHaveURL('/navigation');

  await page.goBack();
  await expect(page).toHaveURL('/menu');
  await page.goBack();
  await expect(details).toBeVisible();
  await back.click();
  await expect(list).toBeVisible();
  await list.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

/** 12 km east and 5 km north of `POSITION_A`. */
const TRAFFIC_FAR: PublishedTrafficTarget = {
  ...TRAFFIC_A,
  position: { latitudeDegrees: 50.868, longitudeDegrees: 6.356 },
};

/** Reads the screen positions of map positions after the camera stops, in CSS pixels. */
async function readScreenPositions(page: Page, positions: MapCenter[]) {
  await waitForCamera(page);
  return page.evaluate((positions) => {
    let map = window.__updraftApp!.mapState.map!;
    let canvas = map.getCanvas().getBoundingClientRect();
    return positions.map(({ latitudeDegrees, longitudeDegrees }) => {
      let { x, y } = map.project([longitudeDegrees, latitudeDegrees]);
      return { x: canvas.left + x, y: canvas.top + y };
    });
  }, positions);
}

/**
 * Expects that the camera shows both gliders as large as possible in `visible`. The margin is 64 px,
 * and 124 px at the top because of the menu button.
 */
async function expectGlidersFit(page: Page, target: MapCenter, visible: Box) {
  let gliders = await readScreenPositions(page, [POSITION_A.position, target]);
  let left = Math.min(...gliders.map(({ x }) => x));
  let right = Math.max(...gliders.map(({ x }) => x));
  let top = Math.min(...gliders.map(({ y }) => y));
  let bottom = Math.max(...gliders.map(({ y }) => y));
  expect((left + right) / 2).toBeCloseTo((visible.left + visible.right) / 2, 0);
  expect((top + bottom) / 2).toBeCloseTo((visible.top + 60 + visible.bottom) / 2, 0);
  let free = Math.min(left - visible.left - 64, top - visible.top - 124);
  expect(free).toBeCloseTo(0, 0);
}

async function readPortraitMapArea(details: Locator): Promise<Box> {
  await waitForSheet(details);
  return { left: 0, top: 0, right: 360, bottom: (await details.boundingBox())!.y };
}

/** Opens the details of `target` from the results, and returns the camera of the results. */
async function openTrafficWithOwnship(page: Page, app: TestApp, target: PublishedTrafficTarget) {
  await page.setViewportSize({ width: 360, height: 780 });
  await app.open('/');
  await app.emitInstruments(POSITION_A);
  await app.emitTraffic({ type: 'snapshot', value: [target] });
  await expectMapPosition(page, POSITION_A);
  await page.evaluate(({ latitudeDegrees, longitudeDegrees }) => {
    let { mapState } = window.__updraftApp!;
    mapState.followMode = false;
    mapState.map!.jumpTo({ center: [longitudeDegrees, latitudeDegrees] });
  }, target.position);
  await clickMapPosition(page, target.position);
  let list = page.getByRole('region', { name: 'Nearby' });
  await expect(list.getByRole('link', { name: /^Glider 000001/ })).toBeVisible();
  let listCamera = await readCamera(page);
  await list.getByRole('link', { name: /^Glider 000001/ }).click();
  let details = page.getByRole('region', { name: 'Traffic' });
  await expect(details.getByRole('heading', { level: 1 })).toHaveText('Glider');
  return { list, details, listCamera };
}

test('shows both gliders when the traffic details open and then keeps the camera', async ({
  page,
  app,
}) => {
  let { list, details, listCamera } = await openTrafficWithOwnship(page, app, TRAFFIC_FAR);
  let marker = page.locator('.selection-marker');
  await expect(marker).not.toBeAttached();
  await expectGlidersFit(page, TRAFFIC_FAR.position, await readPortraitMapArea(details));
  let halfCamera = await readCamera(page);

  // The map does not move by itself while the gliders fly.
  let moved = {
    ...TRAFFIC_FAR,
    position: { latitudeDegrees: 50.8, longitudeDegrees: 6.4 },
    altitudeMslMeters: 450,
  };
  await app.emitTraffic({ type: 'delta', value: { upserts: [moved], removed: [] } });
  await expect(details.getByText('450 m MSL')).toBeVisible();
  expect(await readCamera(page)).toEqual(halfCamera);

  // The camera stays at full height and fits the new positions at peek.
  let grabber = details.getByRole('button', { name: 'Resize panel' });
  await grabber.click();
  await waitForSheet(details);
  expect(await readCamera(page)).toEqual(halfCamera);
  await grabber.click();
  await expectGlidersFit(page, moved.position, await readPortraitMapArea(details));

  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(list).toBeVisible();
  await expect(marker).toBeVisible();
  await expect
    .poll(() => readCamera(page))
    .toEqual({
      latitudeDegrees: expect.closeTo(listCamera.latitudeDegrees, 6),
      longitudeDegrees: expect.closeTo(listCamera.longitudeDegrees, 6),
      zoom: listCamera.zoom,
    });
});

/** The corners of the area that `FLIGHT_TRACK` covers. */
const FLIGHT_CORNERS = [
  { latitudeDegrees: 50.6, longitudeDegrees: 6 },
  { latitudeDegrees: 51.1, longitudeDegrees: 7 },
];
const FLIGHT_TRACK: WeglideFlightTrack = {
  serverUnixMilliseconds: 7_200_000,
  parts: [
    [
      { unixMilliseconds: 0, position: FLIGHT_CORNERS[0]!, altitudeMslMeters: 200 },
      { unixMilliseconds: 3_600_000, position: FLIGHT_CORNERS[1]!, altitudeMslMeters: 900 },
    ],
  ],
};

/**
 * Expects that the camera shows `FLIGHT_TRACK` as large as possible in `visible`. The margin is 24
 * px, and 84 px at the top because of the menu button.
 */
async function expectFlightFit(page: Page, visible: Box) {
  let [start, end] = await readScreenPositions(page, FLIGHT_CORNERS);
  expect((start!.x + end!.x) / 2).toBeCloseTo((visible.left + visible.right) / 2, 0);
  expect((start!.y + end!.y) / 2).toBeCloseTo((visible.top + 60 + visible.bottom) / 2, 0);
  let free = Math.min(start!.x - visible.left - 24, end!.y - visible.top - 84);
  expect(free).toBeCloseTo(0, 0);
}

test('changes between the whole flight of a target and both gliders', async ({ page, app }) => {
  let { details } = await openTrafficWithOwnship(page, app, TRAFFIC_FAR);
  let visible = await readPortraitMapArea(details);
  await expectGlidersFit(page, TRAFFIC_FAR.position, visible);
  let camera = await readCamera(page);
  let showFlight = page.getByRole('button', { name: 'Show the whole flight' });
  await expect(showFlight).not.toBeAttached();

  // The track arrives when the details open again. It does not move the map.
  await app.setWeglideFlightTrack(FLIGHT_TRACK);
  await app.setWeglideGlider(weglideGlider({ flight: weglideFlight({ airfield: 'Ohlstadt' }) }));
  await app.emitSettings({ ognTraffic: false });
  await app.emitSettings({});
  await expect(showFlight).toBeVisible();
  expect(await readCamera(page)).toEqual(camera);

  let button = (await showFlight.boundingBox())!;
  expect(button.x + button.width).toBe(360 - 16);
  expect(button.y + button.height).toBe(visible.bottom - 12);
  await showFlight.click();
  await expectFlightFit(page, visible);
  let flightCamera = await readCamera(page);
  await expect
    .poll(() =>
      page.evaluate(() => {
        let map = window.__updraftApp!.mapState.map!;
        let labels = map.queryRenderedFeatures({ layers: ['flight-route-takeoff-label'] });
        return labels.map(({ properties }) => properties.text);
      }),
    )
    .toEqual([expect.stringMatching(/^Ohlstadt\n\d+:42/)]);

  // The map does not follow the target, and a new sheet height fits the flight again.
  let moved = { ...TRAFFIC_FAR, altitudeMslMeters: 450, positionTimeMilliseconds: 2000 };
  await app.emitTraffic({ type: 'delta', value: { upserts: [moved], removed: [] } });
  await expect(details.getByText('450 m MSL')).toBeVisible();
  expect(await readCamera(page)).toEqual(flightCamera);
  let grabber = details.getByRole('button', { name: 'Resize panel' });
  let showGliders = page.getByRole('button', { name: 'Show both gliders' });
  await grabber.click();
  await waitForSheet(details);
  await expect(showGliders).not.toBeAttached();
  await grabber.click();
  await expectFlightFit(page, await readPortraitMapArea(details));

  // The button also moves the map after the pilot moved it.
  let peekCamera = await readCamera(page);
  await page.mouse.move(180, 200);
  await page.mouse.down();
  await page.mouse.move(180, 300, { steps: 5 });
  await page.mouse.up();
  expect(await readCamera(page)).not.toEqual(peekCamera);
  await showGliders.click();
  await expectGlidersFit(page, moved.position, await readPortraitMapArea(details));
  await showFlight.click();

  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByRole('region', { name: 'Nearby' })).toBeVisible();
  await expect(showFlight).not.toBeAttached();
  await expect(showGliders).not.toBeAttached();
});

test('shows the whole flight beside the sheet in landscape, but not in a replay', async ({
  page,
  app,
}) => {
  let { details } = await openTrafficWithOwnship(page, app, TRAFFIC_FAR);
  await app.setWeglideFlightTrack(FLIGHT_TRACK);
  await app.emitSettings({ ognTraffic: false });
  await app.emitSettings({});
  await page.setViewportSize({ width: 844, height: 390 });
  let showFlight = page.getByRole('button', { name: 'Show the whole flight' });
  await expect(async () => {
    let { right, bottom } = await readVisibleMapArea(page, details);
    let button = (await showFlight.boundingBox())!;
    expect(button.x + button.width).toBe(right - 16);
    expect(button.y + button.height).toBe(bottom - 12);
  }).toPass();
  await showFlight.click();
  await expectFlightFit(page, await readVisibleMapArea(page, details));

  await app.emitMode([{ topic: 'replay', value: REPLAY }]);
  await app.emitInstruments(POSITION_A);
  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_A] });
  await expectMapPosition(page, POSITION_A);
  await clickMapPosition(page, TRAFFIC_A.position);
  await page.getByRole('link', { name: /Glider/ }).click();
  await expect(details.getByText('Received by')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Show both gliders' })).not.toBeAttached();
  await expect(showFlight).not.toBeAttached();
});

test('shows both gliders beside the sheet in landscape', async ({ page, app }) => {
  let { details } = await openTrafficWithOwnship(page, app, TRAFFIC_FAR);
  await page.setViewportSize({ width: 844, height: 390 });
  await expect(async () => {
    let visible = await readVisibleMapArea(page, details);
    await expectGlidersFit(page, TRAFFIC_FAR.position, visible);
  }).toPass();
});

for (let [name, instruments, position] of [
  ['farther than 60 km away', POSITION_A, { latitudeDegrees: 51.4, longitudeDegrees: 6.186 }],
  ['without an ownship position', null, TRAFFIC_FAR.position],
] as const) {
  test(`shows only a traffic target ${name}`, async ({ page, app }) => {
    await page.setViewportSize({ width: 360, height: 780 });
    await app.open(`/traffic/${TRAFFIC_A.id}`);
    if (instruments) await app.emitInstruments(instruments);
    await app.emitTraffic({ type: 'snapshot', value: [{ ...TRAFFIC_A, position }] });

    let details = page.getByRole('region', { name: 'Traffic' });
    await expect(details.getByText('Received by')).toBeVisible();
    await expect.poll(async () => (await readCamera(page)).zoom).toBe(12);
    let [target] = await readScreenPositions(page, [position]);
    let { right, bottom } = await readPortraitMapArea(details);
    expect(target!.x).toBeCloseTo(right / 2, 0);
    expect(target!.y).toBeCloseTo((60 + bottom) / 2, 0);
  });
}

test('keeps the camera after a seek to a time without the open traffic target', async ({
  page,
  app,
}) => {
  let { details } = await openTrafficWithOwnship(page, app, TRAFFIC_FAR);
  await expect(details.getByText('400 m MSL')).toBeVisible();
  let positions = [POSITION_A.position, TRAFFIC_FAR.position];
  let before = await readScreenPositions(page, positions);

  await app.emitSeek([]);
  await expect(details.getByText('400 m MSL')).toBeHidden();
  await expect(details.getByRole('heading', { level: 1 })).toHaveText('Glider');
  let afterSeek = await readScreenPositions(page, positions);

  // Full, then peek.
  let grabber = details.getByRole('button', { name: 'Resize panel' });
  await grabber.click();
  await grabber.click();
  await waitForSheet(details);
  let afterResize = await readScreenPositions(page, positions);

  await app.emitTraffic({ type: 'snapshot', value: [TRAFFIC_FAR] });
  await expect(details.getByText('400 m MSL')).toBeAttached();
  for (let screen of [afterSeek, afterResize, await readScreenPositions(page, positions)]) {
    for (let [index, { x, y }] of screen.entries()) {
      expect(x).toBeCloseTo(before[index]!.x, 2);
      expect(y).toBeCloseTo(before[index]!.y, 2);
    }
  }
});

test('keeps the camera of the user while the traffic details are open', async ({ page, app }) => {
  let { list, details } = await openTrafficWithOwnship(page, app, TRAFFIC_FAR);
  let fitted = await readCamera(page);
  await page.mouse.move(180, 150);
  await page.mouse.wheel(0, -300);
  await expect.poll(() => readCamera(page)).not.toEqual(fitted);
  let positions = [POSITION_A.position, TRAFFIC_FAR.position];
  let moved = await readScreenPositions(page, positions);

  // Full, then peek.
  let grabber = details.getByRole('button', { name: 'Resize panel' });
  await grabber.click();
  await grabber.click();
  await waitForSheet(details);
  let kept = await readScreenPositions(page, positions);
  await details.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(list).toBeVisible();
  for (let screen of [kept, await readScreenPositions(page, positions)]) {
    for (let [index, { x, y }] of screen.entries()) {
      expect(x).toBeCloseTo(moved[index]!.x, 2);
      expect(y).toBeCloseTo(moved[index]!.y, 2);
    }
  }
});

test('follows the ownship after the end of a replay only when the inspector closes', async ({
  page,
  app,
}) => {
  let { details, listCamera } = await openTrafficWithOwnship(page, app, TRAFFIC_FAR);
  await expectGlidersFit(page, TRAFFIC_FAR.position, await readPortraitMapArea(details));

  await app.emitMode([{ topic: 'replay', value: null }]);
  await expect(details.getByText('Traffic not found.')).toBeVisible();
  await app.emitInstruments(POSITION_B);
  // The camera from before the details shows the tapped position.
  let { latitudeDegrees, longitudeDegrees, zoom } = listCamera;
  await expectMapPosition(page, POSITION_B, { latitudeDegrees, longitudeDegrees });
  expect((await readCamera(page)).zoom).toBe(zoom);

  // Follow mode was off before the inspector opened. The new mode turns it on.
  await details.getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await app.emitInstruments(POSITION_C);
  await expectMapPosition(page, POSITION_C);
});

async function emitAirspace(
  app: TestApp,
  state: { type: 'none' } | { type: 'unavailable' } | { type: 'active'; generation: number },
) {
  await app.emit({
    topic: 'airspace',
    value: {
      generation: state.type === 'active' ? state.generation : 0,
      sources:
        state.type === 'active'
          ? [
              {
                type: 'active',
                sourceName: 'browser-fixture.txt',
                airspaceCount: AIRSPACE_BROWSER_FIXTURE.features.length,
              },
            ]
          : state.type === 'unavailable'
            ? [{ type: 'unavailable', sourceName: 'broken.txt', error: 'readFailed' }]
            : [],
    },
  });
}

/** Opens a recent map position from the Navigation screen in the map inspector. */
async function openRecentMapPosition(page: Page, app: TestApp) {
  await app.emit({
    topic: 'recentTargets',
    value: [{ target: { type: 'mapPosition', latitudeDegrees: 50.825, longitudeDegrees: 6.19 } }],
  });
  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'Navigation', exact: true }).click();
  await page.getByRole('link', { name: 'Map position', exact: true }).click();
  await expect(page).toHaveURL('/nearby/50.825/6.19');
}

async function clickMapPosition(page: Page, position: MapCenter) {
  await waitForCamera(page);
  let point = await page.evaluate(({ latitudeDegrees, longitudeDegrees }) => {
    let map = window.__updraftApp?.mapState.map;
    if (!map) throw new Error('Map is not available');
    return map.project([longitudeDegrees, latitudeDegrees]);
  }, position);
  let bounds = await page.locator('.maplibregl-canvas').boundingBox();
  if (!bounds) throw new Error('Map canvas is not visible');

  await page.mouse.click(bounds.x + point.x, bounds.y + point.y);
  await expect(page).toHaveURL(/\/nearby\//);
}

async function waitForCamera(page: Page) {
  await page.waitForFunction(() => !window.__updraftApp!.mapState.map!.isMoving());
}

async function expectMapPosition(
  page: Page,
  instruments: GpsInstruments,
  expectedCenter = instruments.position,
) {
  let { latitudeDegrees, longitudeDegrees } = instruments.position;

  await expect
    .poll(() => readMapState(page), {
      message: `map to render position ${latitudeDegrees}, ${longitudeDegrees}`,
    })
    .toEqual({
      center: [
        expect.closeTo(expectedCenter.longitudeDegrees, 6),
        expect.closeTo(expectedCenter.latitudeDegrees, 6),
      ],
      ownshipCoordinates: [expect.closeTo(longitudeDegrees, 6), expect.closeTo(latitudeDegrees, 6)],
    });
}

async function panMap(page: Page) {
  let bounds = await page.locator('.maplibregl-canvas').boundingBox();
  if (!bounds) throw new Error('Map canvas is not visible');

  let centerX = bounds.x + bounds.width / 2;
  let centerY = bounds.y + bounds.height / 2;
  await page.mouse.move(centerX, centerY);
  await page.mouse.down();
  await page.mouse.move(centerX + 120, centerY, { steps: 5 });
  await page.mouse.up();
}

async function readMapCenter(page: Page): Promise<MapCenter> {
  return page.evaluate(() => {
    let map = window.__updraftApp?.mapState.map;
    if (!map) throw new Error('Map is not available');

    let center = map.getCenter();
    return { latitudeDegrees: center.lat, longitudeDegrees: center.lng };
  });
}

async function expectFullPan(page: Page, previousCenter: MapCenter): Promise<MapCenter> {
  await expect
    .poll(() => page.evaluate(() => window.__updraftApp?.mapState.map?.isMoving()))
    .toBe(false);

  let { center, displacementPixels } = await page.evaluate((previous) => {
    let map = window.__updraftApp?.mapState.map;
    if (!map) throw new Error('Map is not available');

    let current = map.getCenter();
    let previousPoint = map.project([previous.longitudeDegrees, previous.latitudeDegrees]);
    let currentPoint = map.project(current);
    return {
      center: { latitudeDegrees: current.lat, longitudeDegrees: current.lng },
      displacementPixels: Math.abs(previousPoint.x - currentPoint.x),
    };
  }, previousCenter);
  expect(displacementPixels).toBeGreaterThan(100);
  return center;
}

async function readMapState(page: Page): Promise<MapState | null> {
  return page.evaluate(() => {
    let map = window.__updraftApp?.mapState.map;
    // MapLibre does not export the type of the wrapper around a custom layer.
    let layer = map?.getLayer('ownship-symbol') as { implementation: OwnshipLayer } | undefined;
    let ownship = layer?.implementation.position;
    if (!map || !ownship) return null;

    let center = map.getCenter();
    return {
      center: [center.lng, center.lat],
      ownshipCoordinates: [ownship.longitudeDegrees, ownship.latitudeDegrees],
    };
  });
}

async function readAirspaceMapState(page: Page): Promise<AirspaceMapState | null> {
  return page.evaluate(async () => {
    let map = window.__updraftApp?.mapState.map;
    let source = map?.getSource<GeoJSONSource>('airspace');
    if (!map || !source || !map.isSourceLoaded('airspace')) return null;

    let data = await source.getData();
    if (data.type !== 'FeatureCollection') return null;

    let airspaceLayerIds = ['airspace-inner-band', 'airspace-outline'];
    if (airspaceLayerIds.some((id) => !map.getLayer(id))) return null;

    let relevantLayerIds = new Set([
      ...airspaceLayerIds,
      'traffic-fixed',
      'traffic-directional',
      'ownship-symbol',
    ]);
    let layerOrder = map.getLayersOrder().filter((id) => relevantLayerIds.has(id));
    let renderedLayerIds = [
      ...new Set(
        map.queryRenderedFeatures({ layers: airspaceLayerIds }).map((feature) => feature.layer.id),
      ),
    ].sort();

    return {
      featureCount: data.features.length,
      layerOrder,
      renderedLayerIds,
    };
  });
}

/** Reads the IDs of the airspaces that the map draws with a highlight. */
async function readHighlightedAirspaceIds(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    let map = window.__updraftApp?.mapState.map;
    if (!map?.getLayer('selected-airspace-outline')) return [];
    let features = map.queryRenderedFeatures({ layers: ['selected-airspace-outline'] });
    return [...new Set(features.map(({ properties }) => properties.id as string))];
  });
}

async function readTrafficIdsAt(page: Page, position: MapCenter): Promise<(string | number)[]> {
  return page.evaluate(({ latitudeDegrees, longitudeDegrees }) => {
    let map = window.__updraftApp?.mapState.map;
    if (!map?.getLayer('traffic-hit')) return [];

    let point = map.project([longitudeDegrees, latitudeDegrees]);
    return map
      .queryRenderedFeatures(point, { layers: ['traffic-hit'] })
      .flatMap(({ id }) => (id === undefined ? [] : [id]));
  }, position);
}
