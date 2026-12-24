import type { Page } from '@playwright/test';
import type { PinnedTarget } from '#lib/protocol/generated/PinnedTarget';

import { expect } from '@playwright/test';

import { metricUnits } from '../../frontend/src/lib/settings.fixture';
import { pinnedTarget, targetNavigation, test } from './app';

function debugPanel(page: Page) {
  return page.getByRole('region', { name: 'Debug panel' });
}

test('changes the debug panel with the D key only in developer mode', async ({ page, app }) => {
  await app.open('/');
  await app.emitSettings({ debugPanel: true });
  await page.keyboard.press('d');
  await expect(debugPanel(page)).toBeHidden();

  await app.emitSettings({ developerMode: true, debugPanel: true });
  await expect(debugPanel(page)).toBeVisible();
  // The second event is a repetition, because the key stays down.
  await page.keyboard.down('d');
  await page.keyboard.down('d');
  await page.keyboard.up('d');
  expect(await app.settingsCommands()).toEqual([
    ['changeSetting', { type: 'debugPanel', enabled: false }],
  ]);

  await app.emitSettings({ developerMode: true });
  await expect(debugPanel(page)).toBeHidden();
  await page.keyboard.press('Shift+D');
  expect((await app.settingsCommands()).slice(1)).toEqual([
    ['changeSetting', { type: 'debugPanel', enabled: true }],
  ]);
});

test('shows the debug panel only while nothing covers the Flight View', async ({ page, app }) => {
  await app.open('/');
  await app.emitSettings({ developerMode: true, debugPanel: true });
  let mainMenu = page.getByRole('link', { name: 'Main menu' });

  async function expectNoPanel(path: RegExp) {
    await expect(page).toHaveURL((url) => path.test(url.pathname));
    await expect(debugPanel(page)).toBeHidden();
    await page.keyboard.press('d');
  }

  await expect(debugPanel(page)).toBeVisible();
  await mainMenu.click();
  await expectNoPanel(/^\/menu$/);
  await page.getByRole('link', { name: /^QNH/ }).click();
  await expectNoPanel(/^\/qnh$/);
  await page.getByRole('button', { name: 'Back to map' }).click();

  await expect(debugPanel(page)).toBeVisible();
  await mainMenu.click();
  await page.getByRole('link', { name: 'Weather' }).click();
  await expectNoPanel(/^\/weather$/);
  await page.goBack();

  await expect(debugPanel(page)).toBeVisible();
  let { x, y, width, height } = (await debugPanel(page).boundingBox())!;
  // The tap goes through the panel to the map.
  await page.mouse.click(x + width / 2, y + height / 2);
  await expectNoPanel(/^\/nearby\//);

  expect(await app.settingsCommands()).toEqual([]);
});

const PINS: PinnedTarget[] = [1, 2, 3].map((id) =>
  pinnedTarget(id, { type: 'mapPosition', latitudeDegrees: 50 + id, longitudeDegrees: 6 }),
);

for (let { name, width, height, insets } of [
  { name: 'portrait', width: 360, height: 780, insets: { top: 32, right: 0, bottom: 24, left: 0 } },
  {
    name: 'landscape',
    width: 780,
    height: 360,
    insets: { top: 24, right: 0, bottom: 20, left: 32 },
  },
  {
    name: 'small landscape',
    width: 667,
    height: 375,
    insets: { top: 0, right: 0, bottom: 0, left: 0 },
  },
]) {
  for (let targets of [false, true]) {
    let title = `keeps the debug panel beside the Main Menu control in ${name}`;
    test(targets ? `${title} with targets` : title, async ({ page, app }) => {
      await page.setViewportSize({ width, height });
      await app.open('/');
      await page.locator('html').evaluate((root, insets) => {
        for (let [edge, inset] of Object.entries(insets))
          root.style.setProperty(`--safe-area-${edge}`, `${inset}px`);
      }, insets);
      let units = { altitude: 'ft', verticalSpeed: 'ft/min' } as const;
      await app.emitSettings({
        developerMode: true,
        debugPanel: true,
        units: { ...metricUnits, ...units },
      });
      let position = { latitudeDegrees: -50.82345, longitudeDegrees: -106.18645 };
      await app.emitInstruments({
        position,
        altitudeMeters: 5_000,
        groundSpeedMetersPerSecond: null,
        trackDegrees: null,
        turnRateDegreesPerSecond: null,
        fixTime: { type: 'utcInstant', unixMilliseconds: 1_767_268_800_123 },
        stale: false,
      });
      if (targets) {
        let target = { type: 'mapPosition', latitudeDegrees: 50, longitudeDegrees: 6 } as const;
        await app.emit({ topic: 'navigation', value: targetNavigation(target) });
        await app.emitPins(PINS);
      }
      await expect(debugPanel(page)).toContainText('-50.82345, -106.18645');
      await page.evaluate(() => document.fonts.ready);

      let panel = (await debugPanel(page).boundingBox())!;
      let map = (await page.locator('.maplibregl-map').boundingBox())!;
      let mainMenu = (await page.getByRole('link', { name: 'Main menu' }).boundingBox())!;
      expect(panel.x).toBeGreaterThanOrEqual(insets.left);
      expect(panel.y).toBeGreaterThanOrEqual(Math.max(map.y, insets.top));
      expect(panel.x + panel.width).toBeLessThan(mainMenu.x);
      let mapBottom = Math.min(map.y + map.height, height - insets.bottom);
      expect(panel.y + panel.height).toBeLessThanOrEqual(mapBottom);
    });
  }
}
