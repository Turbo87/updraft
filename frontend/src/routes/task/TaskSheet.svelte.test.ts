import type { ComponentProps } from 'svelte';

import { createRawSnippet } from 'svelte';
import { afterEach, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { AACHEN, MARBURG, PADERBORN, taskFixture } from './task.fixture';
import TaskSheet from './TaskSheet.svelte';

afterEach(() => applyLocaleSetting('en'));

const sheet = page.getByRole('region', { name: 'Task', exact: true });
const rows = sheet.getByRole('listitem');

async function renderSheet(props: Partial<ComponentProps<typeof TaskSheet>> = {}) {
  await render(TaskSheet, {
    ...taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN]),
    distanceUnit: 'km',
    replaying: false,
    waypoints: [],
    waypointsFailed: false,
    onRetryWaypoints: () => {},
    actions: createRawSnippet(() => ({ render: () => '<span>Actions</span>' })),
    size: 'full',
    onCoveredArea: () => {},
    onClose: () => {},
    ...props,
  });
}

it('shows the legs between the points and the total distance', async () => {
  await renderSheet();

  await expect.element(sheet.getByText('480 km', { exact: true })).toBeVisible();
  await expect.element(rows.nth(0)).not.toHaveTextContent('km');
  await expect.element(rows.nth(1)).toHaveTextContent('185 km · 39 % · 087°');
  await expect.element(rows.nth(2)).toHaveTextContent('90 km · 19 % · 358°');
  await expect.element(rows.nth(3)).toHaveTextContent('205 km · 43 % · 243°');
});

it('uses the distance unit and the number format of the settings', async () => {
  applyLocaleSetting('de');
  let nearAachen = { ...MARBURG, latitudeDegrees: 50.9, longitudeDegrees: 6.186 };
  await renderSheet({ ...taskFixture([AACHEN, nearAachen]), distanceUnit: 'nm' });

  let german = page.getByRole('region', { name: 'Aufgabe', exact: true });
  await expect.element(german.getByText('4,6 nm', { exact: true })).toBeVisible();
  await expect.element(german.getByText('4,6 nm · 100 % · 000°')).toBeVisible();
});

it('shows no distance before the second point', async () => {
  await renderSheet(taskFixture([AACHEN]));

  await expect.element(rows).toHaveTextContent('Aachen Merzbrück');
  await expect.element(sheet).not.toHaveTextContent('km');
});

it('shows no share of the total when all points are at the same place', async () => {
  await renderSheet(taskFixture([AACHEN, AACHEN]));

  await expect.element(rows.nth(1)).toHaveTextContent('0.0 km · 0 %');
});
