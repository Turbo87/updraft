import type { Topic } from '#lib/protocol/generated/Topic';
import type { WaypointFeature } from '#lib/waypoints';

import { expect } from '@playwright/test';

import { waypointsFixture } from '../../frontend/src/lib/map/waypoint.fixture';
import { waypointTarget } from '../../frontend/src/lib/navigation-target';
import { test } from './app';

const waypointTopic: Extract<Topic, { topic: 'waypoints' }> = {
  topic: 'waypoints',
  value: {
    generation: 1,
    sources: [
      {
        type: 'active',
        sourceName: 'local.cup',
        waypointCount: 3,
        warnings: [],
      },
    ],
  },
};

for (let notes of ['Notes', '']) {
  test(`opens map waypoints and invalidates details after removal (notes: ${notes})`, async ({
    page,
    app,
  }) => {
    let features = waypointsFixture.features.map((feature) => ({
      ...feature,
      properties: { ...feature.properties, notes },
    }));
    await page.addInitScript(
      (data) => {
        window.__updraftTestWaypointData = data;
      },
      { ...waypointsFixture, features },
    );
    await app.open('/');
    await app.setNearbyFeatures({ waypoints: [features[0]] });
    await app.emit(waypointTopic);
    await page.waitForFunction(() => {
      let map = window.__updraftApp!.mapState.map;
      return map?.getLayer('waypoint-hit') && map.isSourceLoaded('waypoints');
    });
    let point = await page.evaluate(() => {
      let map = window.__updraftApp!.mapState.map!;
      let point = map.project([6.186, 50.823]);
      let bounds = map.getCanvas().getBoundingClientRect();
      return { x: bounds.x + point.x, y: bounds.y + point.y };
    });
    await page.mouse.click(point.x, point.y);
    let waypoint = page
      .getByRole('region', { name: 'Waypoints', exact: true })
      .getByRole('link', { name: /Point 0/ });
    await expect(waypoint).toContainText(`100 m · 123.500 MHz · ${notes || 'Grass airfield'}`);
    await expect(waypoint).not.toContainText('local.cup');
    await expect(waypoint.locator('.waypoint-symbol')).toBeVisible();
    await expect(waypoint.locator('.runway')).toBeVisible();
    await waypoint.click();
    await expect(page.getByRole('heading', { name: 'Point 0' })).toBeVisible();
    await expect(page.getByText('123.500 MHz')).toBeVisible();
    await expect(page.getByText('090°')).toBeVisible();
    await page.getByRole('button', { name: 'Pin target', exact: true }).click();
    await page.getByRole('button', { name: 'Navigate to waypoint' }).click();
    await expect(page).toHaveURL('/');
    let target = waypointTarget(waypointsFixture.features[0] as WaypointFeature);
    expect(await app.navigationCommands()).toEqual([
      ['pinTarget', target],
      ['setNavigationTarget', target],
    ]);
    await page.goBack();
    await app.setNearbyFeatures({ waypoints: [] });
    await app.emit({ topic: 'waypoints', value: { generation: 2, sources: [] } });
    await expect(page.getByText('This waypoint is no longer available.')).toBeVisible();
    await page.goBack();
    await expect(page.getByText('Nothing at this point')).toBeVisible();
  });
}

test('retries a failed waypoint resource with a new request', async ({ page, app }) => {
  let available = false;
  let requests = 0;
  await page.route('**/waypoint-resource.geojson', async (route) => {
    requests++;
    await route.fulfill({
      status: available ? 200 : 503,
      contentType: 'application/geo+json',
      body: JSON.stringify(available ? waypointsFixture : {}),
    });
  });
  await page.addInitScript(() => {
    Object.assign(window, { __updraftTestWaypointData: '/waypoint-resource.geojson' });
  });
  await app.open('/waypoints/1:0:0');
  await app.emit(waypointTopic);
  await expect(page.getByText('Could not load waypoints.')).toBeVisible();
  let failedRequests = requests;
  available = true;
  await page.getByRole('button', { name: 'Retry' }).click();
  await expect(page.getByRole('heading', { name: 'Point 0' })).toBeVisible();
  expect(requests).toBeGreaterThan(failedRequests);
});
