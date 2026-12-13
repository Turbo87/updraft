import type { WaypointSourceStatus } from '#lib/protocol/generated/WaypointSourceStatus';

import { execFileSync } from 'node:child_process';

import { expect } from '@playwright/test';

import { aircraftFixture } from '../../frontend/src/lib/aircraft.fixture';
import { settingsFixture } from '../../frontend/src/lib/settings.fixture';
import { test } from './app';

const EXPECTED_BUILD_COMMIT_SHA = execFileSync('git', ['rev-parse', 'HEAD'], {
  encoding: 'utf8',
}).trim();

type SettingsWindow = Window & {
  __dataSelectionCalls?: number;
  __quitCalls?: number;
};

test.describe('with an unsupported browser language', () => {
  test.use({ locale: 'es-ES' });

  test('falls back to English and sends language and unit changes', async ({ page, app }) => {
    await app.open('/');
    await page.getByRole('link', { name: 'Main menu' }).click();
    await page.getByRole('link', { name: 'Settings' }).click();
    await page.getByRole('link', { name: 'Language' }).click();

    await expect(page).toHaveURL(/\/settings\/language$/);
    await expect(page.getByRole('radio', { name: 'English' })).toBeChecked();

    await page.getByRole('radio', { name: 'Deutsch' }).click();
    expect(await app.settingsCommands()).toEqual([
      ['changeSetting', { type: 'locale', locale: 'de' }],
    ]);
    await app.emit({ topic: 'settings', value: settingsFixture({ locale: 'de' }) });

    await expect(page.getByRole('heading', { name: 'Sprache' })).toBeVisible();
    await expect(page.getByRole('radio', { name: 'Deutsch' })).toBeChecked();
    await expect(page.locator('html')).toHaveAttribute('lang', 'de');

    await page.getByRole('link', { name: 'Zurück zu den Einstellungen' }).click();
    await expect(page.getByRole('heading', { name: 'Einstellungen' })).toBeVisible();

    await page.getByRole('link', { name: 'Einheiten' }).click();
    let altitude = page.getByRole('group', { name: 'Höhe', exact: true });
    await expect(altitude.getByRole('radio', { name: 'm', exact: true })).toBeChecked();
    await altitude.getByText('ft', { exact: true }).click();
    let units = { altitude: 'ft', distance: 'km', speed: 'km/h', verticalSpeed: 'm/s' } as const;
    expect(await app.settingsCommands()).toEqual([
      ['changeSetting', { type: 'locale', locale: 'de' }],
      ['changeSetting', { type: 'units', units }],
    ]);
    await app.emit({ topic: 'settings', value: settingsFixture({ locale: 'de', units }) });
    await expect(altitude.getByRole('radio', { name: 'ft', exact: true })).toBeChecked();

    await page.getByRole('link', { name: 'Zurück zu den Einstellungen' }).click();
    await page.getByRole('link', { name: 'Zurück zum Hauptmenü' }).click();
    await page.getByRole('link', { name: 'Zurück zur Flugansicht' }).click();
    await expect(page).toHaveURL('/');
  });
});

test('shows a main menu with dedicated routes and top back links', async ({ page, app }) => {
  await app.open('/menu');

  await expect(
    page.getByRole('link', { name: /^About [A-Z][a-z]{2} \d{1,2}, \d{4}$/ }),
  ).toBeVisible();
  await expect(
    page.getByRole('link', { name: 'Back to flight view' }).locator('.i-mdi-arrow-left'),
  ).toBeVisible();

  let routes = [
    ['Flight controls', '/flight-controls'],
    ['Settings', '/settings'],
    ['About', '/about'],
  ] as const;

  for (let [name, route] of routes) {
    await page.getByRole('link', { name }).click();
    await expect(page).toHaveURL(route);
    let back = page.getByRole('link', { name: 'Back to main menu' });
    await expect(back).toHaveAttribute('href', '/menu');
    await back.click();
  }
});

test('shows a settings menu with dedicated settings routes and top back links', async ({
  page,
  app,
}) => {
  await app.open('/settings');

  await expect(page.getByRole('link', { name: 'Language English' })).toBeVisible();

  let routes = [
    ['Language', '/settings/language'],
    ['Units', '/settings/units'],
    ['Data', '/settings/data'],
    ['External devices', '/settings/devices'],
  ] as const;

  await expect(page.getByRole('link', { name: 'Airspace', exact: true })).toHaveCount(0);
  await expect(page.getByRole('link', { name: 'Waypoints', exact: true })).toHaveCount(0);

  for (let [name, route] of routes) {
    await expect(page.getByRole('link', { name })).toHaveAttribute('href', route);
  }

  for (let [name, route] of routes) {
    await page.getByRole('link', { name }).click();
    await expect(page).toHaveURL(route);
    let back = page.getByRole('link', { name: 'Back to settings' });
    await expect(back).toHaveAttribute('href', '/settings');
    await back.click();
  }
});

for (let [name, route] of [
  ['language settings', '/settings/language'],
  ['unit settings', '/settings/units'],
  ['the Data library', '/settings/data'],
]) {
  test(`uses the screen scaffold for ${name}`, async ({ page, app }) => {
    await app.open(route);
    let back = page.getByRole('link', { name: 'Back to settings' });

    await expect(back).toHaveAttribute('href', '/settings');
    await expect(back.locator('.i-mdi-arrow-left')).toBeVisible();
    await expect(page.getByRole('main')).not.toContainText('Back to settings');
  });
}

test('uses the screen scaffold when an external device is not found', async ({ page, app }) => {
  await app.open('/settings/devices/999');

  let back = page.getByRole('link', { name: 'Back to external devices' });

  await expect(page.getByRole('heading', { name: 'External devices' })).toBeVisible();
  await expect(page.getByText('External device not found')).toBeVisible();
  await expect(back).toHaveAttribute('href', '/settings/devices');
  await expect(page.getByRole('main')).not.toContainText('Back to external devices');
});

test('confirms before quitting through the client from the main menu', async ({ page, app }) => {
  await app.open('/menu');
  await page.evaluate(() => {
    let testWindow = window as SettingsWindow;
    let client = testWindow.__updraftFake;
    if (!client) throw new Error('the fake client should be available');
    client.quit = async () => {
      testWindow.__quitCalls = (testWindow.__quitCalls ?? 0) + 1;
    };
  });

  await expect(page.getByText('Stops background navigation and closes the app.')).toBeVisible();
  await page.getByRole('button', { name: 'Quit Updraft' }).click();

  let dialog = page.getByRole('alertdialog', { name: 'Quit Updraft?' });
  await expect(dialog).toBeVisible();

  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).not.toBeVisible();
  await expect.poll(() => page.evaluate(() => (window as SettingsWindow).__quitCalls ?? 0)).toBe(0);

  await page.getByRole('button', { name: 'Quit Updraft' }).click();
  await dialog.getByRole('button', { name: 'Quit Updraft' }).click();
  await expect.poll(() => page.evaluate(() => (window as SettingsWindow).__quitCalls)).toBe(1);
});

test('shows source and build information on the About page', async ({ page, app }) => {
  await app.open('/about');

  await expect(page.getByRole('heading', { name: 'About' })).toBeVisible();
  await expect(page.getByRole('link', { name: 'GitHub repository' })).toHaveAttribute(
    'href',
    'https://github.com/Turbo87/updraft',
  );
  await expect(
    page.getByRole('link', { name: EXPECTED_BUILD_COMMIT_SHA.slice(0, 7) }),
  ).toHaveAttribute(
    'href',
    `https://github.com/Turbo87/updraft/commit/${EXPECTED_BUILD_COMMIT_SHA}`,
  );
  let buildTime = page.locator('time');
  await expect(buildTime).toBeVisible();
  expect(Date.parse((await buildTime.getAttribute('datetime')) ?? '')).not.toBeNaN();
  await expect(page.getByRole('heading', { name: 'Data credits' })).not.toBeVisible();
  await expect(page.getByRole('heading', { name: 'Licences' })).toBeVisible();
});

test('shows a snapshot of the current map source credits', async ({ page, app }) => {
  await app.open('/menu');
  await page.waitForFunction(() => window.__updraftApp?.mapState.map?.isStyleLoaded());
  await page.evaluate(() => {
    let map = window.__updraftApp?.mapState.map;
    if (!map) throw new Error('Map is not available');

    map.addSource('about-page-test', {
      type: 'geojson',
      data: { type: 'FeatureCollection', features: [] },
      attribution: 'Map data <a href="https://example.com/data">Example Data</a>',
    });
  });

  await page.getByRole('link', { name: 'About' }).click();

  await expect(page.getByRole('heading', { name: 'Data credits' })).toBeVisible();
  await expect(page.getByText('Map data')).toBeVisible();
  await expect(page.getByRole('link', { name: 'Example Data' })).toHaveAttribute(
    'href',
    'https://example.com/data',
  );
});

test.describe('with a supported German browser language', () => {
  test.use({ locale: 'de-DE' });

  test('uses German while the backend locale is unset', async ({ page, app }) => {
    await app.open('/settings/language');

    await expect(page.getByRole('heading', { name: 'Sprache' })).toBeVisible();
    await expect(page.getByRole('radio', { name: 'Deutsch' })).toBeChecked();

    await page.getByRole('link', { name: 'Zurück zu den Einstellungen' }).click();
    await page.getByRole('link', { name: 'Daten', exact: true }).click();
    await expect(page.getByText('Keine Daten auf diesem Gerät')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Daten hinzufügen' })).toBeEnabled();

    await page.getByRole('link', { name: 'Zurück zu den Einstellungen' }).click();
    await page.getByRole('link', { name: 'Einheiten' }).click();
    await expect(
      page.getByRole('group', { name: 'Distanz', exact: true }).getByRole('radio', { name: 'km' }),
    ).toBeChecked();
    await expect(
      page.getByRole('group', { name: 'Steigen', exact: true }).getByRole('radio', { name: 'm/s' }),
    ).toBeChecked();
  });
});

test('propagates airspace status and invokes data selection through the client', async ({
  page,
  app,
}) => {
  await app.open('/settings/data');
  await page.evaluate(() => {
    let testWindow = window as SettingsWindow;
    let client = testWindow.__updraftApp!.client;
    client.selectDataFile = async () => {
      testWindow.__dataSelectionCalls = (testWindow.__dataSelectionCalls ?? 0) + 1;
      return null;
    };
  });

  await expect(page.getByText('No data on this device')).toBeVisible();
  await page.getByRole('button', { name: 'Add data' }).click();
  await page.getByRole('button', { name: 'Import custom file…', exact: true }).click();
  await expect
    .poll(() => page.evaluate(() => (window as SettingsWindow).__dataSelectionCalls))
    .toBe(1);
  await page.getByRole('button', { name: 'Back to data', exact: true }).click();

  await app.emit({
    topic: 'airspace',
    value: {
      generation: 1,
      sources: [{ type: 'active', sourceName: 'rheinland.txt', airspaceCount: 42 }],
    },
  });

  await expect(page.getByText('rheinland.txt')).toBeVisible();
  await expect(page.getByText('42 airspaces')).toBeVisible();
});

test('selects a glide polar and keeps it when revisiting settings', async ({ page, app }) => {
  await app.open('/settings');
  await page.getByRole('link', { name: 'Glide', exact: true }).click();
  let polar = page.getByRole('combobox', { name: 'Polar', exact: true });
  let selected = polar.locator('option:checked');
  await expect(selected).toHaveText('LS 8, 15 m');
  await polar.selectOption('LS 8, 18 m');
  expect(await app.settingsCommands()).toEqual([['setAircraftPreset', 'ls-8', '18m']]);
  await app.emit({ topic: 'aircraft', value: aircraftFixture('ls-8', '18m') });
  await expect(selected).toHaveText('LS 8, 18 m');
  await page.getByRole('link', { name: 'Back to settings' }).click();
  await page.getByRole('link', { name: 'Glide', exact: true }).click();
  await expect(selected).toHaveText('LS 8, 18 m');
});

test('keeps the arrival reserve when revisiting settings', async ({ page, app }) => {
  await app.open('/settings/glide');
  let reserve = page.getByRole('spinbutton', { name: 'Arrival reserve (m)' });
  await expect(reserve).toHaveValue('200');
  await reserve.fill('350');
  await page.getByRole('heading').click();
  expect(await app.settingsCommands()).toEqual([
    ['changeSetting', { type: 'arrivalReserve', reserve: 350 }],
  ]);
  await app.emit({ topic: 'settings', value: settingsFixture({ arrivalReserve: 350 }) });
  await page.getByRole('link', { name: 'Back to settings' }).click();
  await page.getByRole('link', { name: 'Glide', exact: true }).click();
  await expect(reserve).toHaveValue('350');
});

test('keeps the sun hillshade direction when revisiting map settings', async ({ page, app }) => {
  await app.open('/settings/map');
  let sun = page.getByRole('radio', { name: 'Sun direction' });
  await sun.click();
  expect(await app.settingsCommands()).toEqual([
    ['changeSetting', { type: 'hillshadeDirection', direction: 'sun' }],
  ]);
  await app.emit({ topic: 'settings', value: settingsFixture({ hillshadeDirection: 'sun' }) });
  await expect(sun).toBeChecked();
  await page.getByRole('link', { name: 'Back to settings' }).click();
  await page.getByRole('link', { name: 'Map', exact: true }).click();
  await expect(sun).toBeChecked();
});

test('keeps MC during navigation', async ({ page, app }) => {
  await app.open('/menu');
  await expect(page.getByRole('spinbutton')).toHaveCount(0);
  await page.getByRole('link', { name: 'Flight controls', exact: true }).click();
  let mc = page.getByRole('spinbutton', { name: 'MC (m/s)' });
  await expect(mc).toHaveValue('0.0');
  await mc.fill('1.5');
  await page.getByRole('heading', { name: 'Flight controls', exact: true }).click();
  expect(await app.settingsCommands()).toEqual([['setMacCready', 1.5]]);
  await app.emit({ topic: 'glidePerformance', value: { macCready: 1.5, bugs: 0, ballast: 0 } });
  await page.getByRole('link', { name: 'Back to main menu' }).click();
  await page.getByRole('link', { name: 'Flight controls', exact: true }).click();
  await expect(mc).toHaveValue('1.5');
});

test('keeps bugs, ballast, and QNH during navigation', async ({ page, app }) => {
  await app.open('/flight-controls');
  let bugs = page.getByRole('spinbutton', { name: 'Bugs (%)', exact: true });
  await expect(bugs).toHaveValue('0');
  await bugs.fill('10.5');
  await page.getByRole('heading').click();
  let ballast = page.getByRole('spinbutton', { name: 'Ballast (L)', exact: true });
  await expect(ballast).toHaveValue('0');
  await ballast.fill('100.5');
  await page.getByRole('heading').click();
  let qnh = page.getByRole('spinbutton', { name: 'QNH (hPa)', exact: true });
  await expect(qnh).toHaveValue('1013.25');
  await qnh.fill('1008');
  await page.getByRole('heading').click();
  expect(await app.settingsCommands()).toEqual([
    ['setBugs', 10.5],
    ['setBallast', 100.5],
    ['setQnh', 1008],
  ]);
  await app.emit({
    topic: 'glidePerformance',
    value: { macCready: 0, bugs: 10.5, ballast: 100.5 },
  });
  await app.emit({ topic: 'qnh', value: 1008 });
  await page.getByRole('link', { name: 'Back to main menu' }).click();
  await page.getByRole('link', { name: 'Flight controls', exact: true }).click();
  await expect(bugs).toHaveValue('10.5');
  await expect(ballast).toHaveValue('100.5');
  await expect(qnh).toHaveValue('1008');
});

test('the Data library handles live statuses, file details, and removal', async ({ page, app }) => {
  await app.open('/settings/data');
  await expect(page.getByRole('heading', { name: 'Data', exact: true })).toBeVisible();
  await page.reload();
  await page.waitForFunction(() => '__updraftFake' in window);
  let localCup: WaypointSourceStatus = {
    type: 'active',
    sourceName: 'local.cup',
    waypointCount: 2,
    warnings: [],
  };
  await app.emit({
    topic: 'airspace',
    value: { generation: 1, sources: [{ type: 'disabled', sourceName: 'local.txt' }] },
  });
  await app.emit({ topic: 'waypoints', value: { generation: 1, sources: [localCup] } });
  await expect(page.getByRole('button', { name: /^local\.txt/ })).toBeVisible();
  await expect(page.getByRole('button', { name: /^local\.cup/ })).toBeVisible();
  await expect(page.getByText('Disabled', { exact: true })).toBeVisible();
  await page.getByRole('link', { name: 'Back to settings' }).click();
  await page.getByRole('link', { name: 'Data', exact: true }).click();
  let row = page.getByRole('button', { name: /^local\.cup/ });
  await row.click();
  let dialog = page.getByRole('dialog', { name: 'local.cup' });
  await expect(dialog).toBeVisible();
  await page.getByRole('switch', { name: 'Enabled', exact: true }).click();
  await expect(page.getByRole('switch', { name: 'Enabled', exact: true })).not.toBeChecked();
  await page.getByRole('button', { name: 'Close', exact: true }).click();
  await page.getByRole('link', { name: 'Back to settings' }).click();
  await page.getByRole('link', { name: 'Data', exact: true }).click();
  await row.click();
  await expect(page.getByRole('switch', { name: 'Enabled', exact: true })).not.toBeChecked();
  await expect(page.getByRole('button', { name: 'Remove from device' })).toBeDisabled();
  await app.emit({
    topic: 'waypoints',
    value: { generation: 2, sources: [{ type: 'disabled', sourceName: 'local.cup' }] },
  });
  await expect(page.getByRole('button', { name: 'Remove from device' })).toBeEnabled();
  await page.getByRole('switch', { name: 'Enabled', exact: true }).click();
  await app.emit({ topic: 'waypoints', value: { generation: 3, sources: [localCup] } });
  await expect(dialog.getByText('2', { exact: true })).toBeVisible();
  await page.evaluate(() => history.back());
  await expect(dialog).not.toBeVisible();
  await expect(page).toHaveURL(/\/settings\/data$/);
  await row.click();
  await expect(dialog).toBeVisible();
  await page.locator('[data-dialog-overlay]').click({ position: { x: 8, y: 100 } });
  await expect(dialog).not.toBeVisible();
  await row.click();
  await page.getByRole('button', { name: 'Remove from device' }).click();
  await page.getByRole('button', { name: 'Remove', exact: true }).click();
  await app.emit({ topic: 'waypoints', value: { generation: 4, sources: [] } });
  await expect(row).not.toBeVisible();
  await expect(page.getByRole('button', { name: /^local\.txt/ })).toBeVisible();
  await page.getByRole('button', { name: /^local\.txt/ }).click();
  await page.getByRole('switch', { name: 'Enabled', exact: true }).click();
  await expect(page.getByRole('switch', { name: 'Enabled', exact: true })).toBeChecked();
  await app.emit({
    topic: 'airspace',
    value: {
      generation: 2,
      sources: [{ type: 'unavailable', sourceName: 'local.txt', error: 'readFailed' }],
    },
  });
  await expect(page.getByRole('dialog').getByText('Could not be read')).toBeVisible();
  await page.getByRole('button', { name: 'Remove from device' }).click();
  await page.getByRole('button', { name: 'Remove', exact: true }).click();
  await app.emit({ topic: 'airspace', value: { generation: 3, sources: [] } });
  await expect(page.getByText('No data on this device')).toBeVisible();
  expect(await app.dataFileCommands()).toEqual([
    ['setWaypointsEnabled', 'local.cup', false],
    ['setWaypointsEnabled', 'local.cup', true],
    ['removeWaypoints', 'local.cup'],
    ['setAirspaceEnabled', 'local.txt', true],
    ['removeAirspace', 'local.txt'],
  ]);
});

test('the Data library imports through the client and shows published parsing errors', async ({
  page,
  app,
}) => {
  await app.open('/settings/data');
  await expect(page.getByRole('button', { name: 'Add data' })).toBeVisible();
  await page.evaluate(() => {
    let testWindow = window as SettingsWindow;
    let client = testWindow.__updraftApp!.client;
    let selected = { selectionId: '1', sourceName: 'broken.cup', dataType: 'waypoints' as const };
    client.selectDataFile = async () => selected;
    client.importDataFile = async () => {
      testWindow.__updraftFake!.emit({
        topic: 'waypoints',
        value: {
          generation: 1,
          sources: [{ type: 'unavailable', sourceName: 'broken.cup', error: 'parseFailed' }],
        },
      });
      return selected;
    };
  });
  await page.getByRole('button', { name: 'Add data' }).click();
  await page.getByRole('button', { name: 'Import custom file…', exact: true }).click();
  let row = page.getByRole('button', { name: /broken.cup/ });
  await expect(row).toContainText('Could not be parsed');
  await expect(page).toHaveURL(/\/settings\/data\?testMode=1$/);
  await expect(page.getByRole('dialog')).not.toBeVisible();
  await row.click();
  await expect(page.getByRole('switch', { name: 'Enabled', exact: true })).toBeChecked();
  await expect(page.getByRole('dialog').getByText('Could not be parsed')).toBeVisible();
});

for (let [width, height, theme] of [
  [413, 915, 'light'],
  [915, 413, 'dark'],
] as const) {
  test(`shows live basemap inventory at ${width}x${height}`, async ({ page, app }, testInfo) => {
    await page.setViewportSize({ width, height });
    await page.emulateMedia({ colorScheme: theme });
    await app.open('/');
    await page.getByRole('link', { name: 'Main menu' }).click();
    await page.getByRole('link', { name: 'Settings' }).click();
    await app.emitBasemaps({
      generation: 0,
      sources: [{ sourceName: 'local.mbtiles', type: 'active' }],
    });
    await expect
      .poll(() => page.evaluate(() => window.__updraftApp!.basemaps?.current))
      .toEqual({
        generation: 0,
        sources: [{ sourceName: 'local.mbtiles', type: 'active' }],
      });
    await page.getByRole('link', { name: 'Data', exact: true }).click();
    await page.getByRole('button', { name: /^local\b/ }).click();
    await expect(page.getByRole('switch', { name: 'Enabled' })).toBeChecked();
    await app.emitBasemaps({
      generation: 1,
      sources: [{ sourceName: 'local.mbtiles', type: 'disabled' }],
    });
    await expect(page.getByRole('switch', { name: 'Enabled' })).not.toBeChecked();
    await page.screenshot({ path: testInfo.outputPath('basemap-details.png') });
    await page.getByRole('button', { name: 'Close', exact: true }).click();
    await page.getByRole('link', { name: 'Back to Settings' }).click();
    await app.emitBasemaps({
      generation: 2,
      sources: [{ sourceName: 'local.mbtiles', type: 'unavailable' }],
    });
    await expect
      .poll(() => page.evaluate(() => window.__updraftApp!.basemaps?.current))
      .toEqual({
        generation: 2,
        sources: [{ sourceName: 'local.mbtiles', type: 'unavailable' }],
      });
    await page.getByRole('link', { name: 'Data', exact: true }).click();
    await expect(page.getByRole('button', { name: /^local\b/ })).toContainText(
      'Could not load the file.',
    );
  });
}

for (let [width, height, theme] of [
  [413, 915, 'light'],
  [915, 413, 'dark'],
] as const) {
  test(`shows live terrain inventory at ${width}x${height}`, async ({ page, app }, testInfo) => {
    await page.setViewportSize({ width, height });
    await page.emulateMedia({ colorScheme: theme });
    await app.open('/');
    await app.emitTerrain({
      generation: 0,
      sources: [{ sourceName: 'local.terrain', type: 'active' }],
    });
    await page.getByRole('link', { name: 'Main menu' }).click();
    await page.getByRole('link', { name: 'Settings' }).click();
    await page.getByRole('link', { name: 'Data', exact: true }).click();
    await page.getByRole('button', { name: /^local / }).click();
    let dialog = page.getByRole('dialog');
    await expect(dialog.getByRole('switch')).toBeChecked();
    await app.emitTerrain({
      generation: 1,
      sources: [{ sourceName: 'local.terrain', type: 'disabled' }],
    });
    await expect(dialog.getByRole('switch')).not.toBeChecked();
    await page.screenshot({ path: testInfo.outputPath('terrain-details.png') });
    await page.getByRole('button', { name: 'Close', exact: true }).click();
    await page.getByRole('link', { name: 'Back to Settings' }).click();
    await app.emitTerrain({
      generation: 2,
      sources: [{ sourceName: 'local.terrain', type: 'unavailable' }],
    });
    await page.getByRole('link', { name: 'Data', exact: true }).click();
    await expect(page.getByRole('button', { name: /^local / })).toContainText(
      'Could not load the file.',
    );
  });
}
