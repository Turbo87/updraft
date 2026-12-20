import { expect } from '@playwright/test';

import { AIRSPACE_BROWSER_FIXTURE } from '../../frontend/src/lib/map/airspace.fixture';
import { test } from './app';

test('imports two airspace files, replaces one, and removes only the confirmed file', async ({
  page,
  app,
}) => {
  await app.open('/settings');
  await page.getByRole('link', { name: 'Data', exact: true }).click();
  await page.evaluate(() => {
    let client = window.__updraftFake!;
    let commands = window.__updraftApp!.client;
    let imports = ['a.txt', 'b.txt', 'a.txt', 'a.txt'];
    let sources = new Map<string, number>();
    let generation = 0;
    commands.selectDataFile = async () => {
      let name = imports.shift()!;
      return { selectionId: name, sourceName: name, dataType: 'airspace' };
    };
    commands.importDataFile = async (name) => {
      sources.set(name, (sources.get(name) ?? 0) + 1);
      client.emit({
        topic: 'airspace',
        value: {
          generation: ++generation,
          sources: [...sources].map(([sourceName, airspaceCount]) => ({
            type: 'active',
            sourceName,
            airspaceCount,
          })),
        },
      });
      return { selectionId: name, sourceName: name, dataType: 'airspace' };
    };
  });
  let importButton = page.getByRole('button', { name: 'Add data', exact: true });
  let first = page.getByRole('button', { name: /^a\.txt / });
  let second = page.getByRole('button', { name: /^b\.txt / });
  await importButton.click();
  await page.getByRole('button', { name: 'Import custom file…', exact: true }).click();
  await expect(first).toBeVisible();
  await importButton.click();
  await page.getByRole('button', { name: 'Import custom file…', exact: true }).click();
  await expect(second).toBeVisible();
  await importButton.click();
  await page.getByRole('button', { name: 'Import custom file…', exact: true }).click();
  await expect(page.getByRole('alertdialog')).toBeVisible();
  await page.evaluate(() => history.back());
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await expect(page.getByRole('heading', { name: 'Add data', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Import custom file…', exact: true }).click();
  await page.getByRole('button', { name: 'Replace file', exact: true }).click();
  await expect(first).toContainText('2 airspaces');
  await expect(second).toContainText('1 airspace');
  await first.click();
  await page.getByRole('button', { name: 'Remove from device' }).click();
  let confirmation = page.getByRole('alertdialog', { name: 'Remove a.txt?' });
  await expect(confirmation).toBeVisible();
  await confirmation.getByRole('button', { name: 'Cancel' }).click();
  await expect(first).toBeVisible();
  await first.click();
  await page.getByRole('button', { name: 'Remove from device' }).click();
  await confirmation.getByRole('button', { name: 'Remove', exact: true }).click();
  await expect.poll(() => app.dataFileCommands()).toEqual([['removeAirspace', 'a.txt']]);
  await app.emit({
    topic: 'airspace',
    value: { generation: 4, sources: [{ type: 'active', sourceName: 'b.txt', airspaceCount: 1 }] },
  });
  await expect(first).toHaveCount(0);
  await expect(second).toBeVisible();
});

test('keeps duplicate airspaces separate and invalidates details after any source change', async ({
  page,
  app,
}) => {
  let feature = AIRSPACE_BROWSER_FIXTURE.features[0];
  let features = ['a.txt', 'b.txt'].map((sourceName, index) => ({
    ...feature,
    id: `1:${index}:0`,
    properties: { ...feature.properties, id: `1:${index}:0`, sourceName },
  }));
  let data = { type: 'FeatureCollection', features };
  await page.addInitScript((data) => {
    Object.assign(window, { __updraftTestAirspaceData: data });
  }, data);
  await app.open('/nearby/50.82/6.175');
  await app.setNearbyFeatures({ airspaces: features });
  await app.emit({
    topic: 'airspace',
    value: {
      generation: 1,
      sources: ['a.txt', 'b.txt'].map((sourceName) => ({
        type: 'active',
        sourceName,
        airspaceCount: 1,
      })),
    },
  });
  let links = page.getByRole('region', { name: 'Airspaces', exact: true }).getByRole('link');
  await expect(links).toHaveCount(2);
  expect(
    (await links.evaluateAll((links) => links.map((link) => link.getAttribute('href')))).sort(),
  ).toEqual(['/airspaces/1:0:0', '/airspaces/1:1:0']);
  await page.locator('a[href="/airspaces/1:1:0"]').click();
  await expect(
    page.getByRole('heading', { level: 1, name: feature.properties.name }),
  ).toBeVisible();
  await app.emit({
    topic: 'airspace',
    value: { generation: 2, sources: [{ type: 'active', sourceName: 'b.txt', airspaceCount: 1 }] },
  });
  await expect(page.getByText('Airspace not found.')).toBeVisible();
});
