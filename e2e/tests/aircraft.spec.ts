import { expect } from '@playwright/test';

import { fleetFixture } from '../../frontend/src/lib/aircraft.fixture';
import { test } from './app';

test('selects and removes an aircraft', async ({ page, app }) => {
  let fleet = fleetFixture();
  let [ls8, ask21] = fleet.aircraft;
  await app.open('/');
  await app.emit({ topic: 'aircraft', value: fleet });

  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'Aircraft D-0008' }).click();
  await page.getByRole('button', { name: 'Fly this one: D-0021' }).click();
  let configurationId = ask21!.configurations[0]!.id;
  expect(await app.settingsCommands()).toEqual([['selectAircraft', ask21!.id, configurationId]]);
  await app.emit({
    topic: 'aircraft',
    value: {
      ...fleet,
      activeAircraftId: ask21!.id,
      activeConfigurationId: configurationId,
    },
  });
  await expect(page.getByRole('group', { name: 'D-0021' })).toHaveAttribute('aria-current', 'true');

  await page.getByRole('link', { name: 'Edit D-0008' }).click();
  await page.getByRole('button', { name: 'Remove aircraft' }).click();
  await page
    .getByRole('alertdialog', { name: 'Remove D-0008?' })
    .getByRole('button', { name: 'Remove aircraft' })
    .click();
  await expect(page).toHaveURL(/\/aircraft$/);
  expect((await app.settingsCommands()).at(-1)).toEqual(['removeAircraft', ls8!.id]);

  // The browser history no longer contains the page of the removed aircraft.
  await page.goBack();
  await expect(page).toHaveURL(/\/aircraft$/);
  await page.goBack();
  await expect(page).toHaveURL(/\/menu/);
});
