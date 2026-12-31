import type { Page } from '@playwright/test';
import type { GeoJSONSource } from 'maplibre-gl';
import type { LatLon } from '#lib/protocol/generated/LatLon';

import { expect } from '@playwright/test';

import {
  localTime,
  publishedTaskFixture,
  taskValuesFixture,
} from '../../frontend/src/lib/task/task.fixture';
import { AAT_RULES, AAT_ZONES } from '../../frontend/src/lib/task/zones.fixture';
import { test } from './app';

const LATITUDES = [50.8, 51.2, 51.6, 50.8];

const TASK = publishedTaskFixture({
  points: LATITUDES.map((latitudeDegrees, id) => ({
    id,
    target: { type: 'mapPosition', latitudeDegrees, longitudeDegrees: 6.2 },
  })),
  rules: AAT_RULES,
  zones: AAT_ZONES,
  target: 1,
  progress: { reached: [localTime(13), null, null, null] },
});

/** Returns a route in flight through places with these longitudes. */
function route(...longitudes: number[]): LatLon[] {
  return LATITUDES.map((latitudeDegrees, index) => ({
    latitudeDegrees,
    longitudeDegrees: longitudes[index],
  }));
}

/** Returns the longitudes of the route on the map, or `null` when there is no source with this ID. */
function longitudes(page: Page, id: string): Promise<number[] | null> {
  return page.evaluate(async (id) => {
    let source = window.__updraftApp!.mapState.map?.getSource<GeoJSONSource>(id);
    let data = await source?.getData();
    return data?.type === 'LineString' ? data.coordinates.map(([longitude]) => longitude) : null;
  }, id);
}

test('moves the route in flight without new zones and hides it in the editor', async ({
  page,
  app,
}) => {
  await app.open('/');
  await app.emit({ topic: 'task', value: TASK });
  let emitRoute = (...longitudes: number[]) =>
    app.emit({ topic: 'taskValues', value: taskValuesFixture({ route: route(...longitudes) }) });
  await emitRoute(6.2, 6.3, 6.4, 6.2);
  await expect.poll(() => longitudes(page, 'route-in-flight')).toEqual([6.2, 6.3, 6.4, 6.2]);

  let zoneUpdates = await page.evaluateHandle(() => {
    let source = window.__updraftApp!.mapState.map!.getSource<GeoJSONSource>('task-zones')!;
    let updates = { count: 0 };
    let setData = source.setData.bind(source);
    source.setData = (...parameters) => {
      updates.count++;
      return setData(...parameters);
    };
    return updates;
  });
  await emitRoute(6.2, 6.3, 6.5, 6.2);
  await expect.poll(() => longitudes(page, 'route-in-flight')).toEqual([6.2, 6.3, 6.5, 6.2]);
  expect(await zoneUpdates.jsonValue()).toEqual({ count: 0 });

  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'Task', exact: true }).click();
  await page.getByRole('button', { name: 'Edit task' }).click();
  await expect.poll(() => longitudes(page, 'route-in-flight')).toBeNull();
  await expect.poll(() => longitudes(page, 'task-route')).toEqual([6.2, 6.2, 6.2, 6.2]);
});
