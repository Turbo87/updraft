import type { ComponentProps } from 'svelte';

import { createRawSnippet } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { withViewport } from '#lib/viewport.fixture.js';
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
    onSelect: () => {},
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

it('marks the next point and shows when the start and the finish were detected', async () => {
  let progress = {
    reached: 2,
    start: { unixMilliseconds: Date.UTC(2026, 5, 20, 10, 15, 7) },
    finish: { unixMilliseconds: Date.UTC(2026, 5, 20, 14, 2, 30) },
  };
  await renderSheet(taskFixture([AACHEN, MARBURG, PADERBORN], { target: 1, progress }));

  await expect
    .element(rows.nth(0))
    .toHaveTextContent('Start Aachen Merzbrück Cylinder 500 m · 10:15:07 UTC');
  await expect
    .element(rows.nth(1))
    .toHaveTextContent('Turnpoint 1 Marburg Schönstadt Next · Cylinder 500 m');
  await expect
    .element(rows.nth(2))
    .toHaveTextContent('Finish Paderborn Haxterberg Cylinder 500 m · 14:02:30 UTC');
  await expect.element(sheet.getByText('Next')).toHaveLength(1);
});

it('selects a point with a tap on its row', async () => {
  let onSelect = vi.fn();
  await renderSheet({ onSelect });

  await sheet.getByRole('button', { name: /Paderborn/ }).click();
  expect(onSelect).toHaveBeenCalledExactlyOnceWith(2);
});

it('reverses the points with a button below the last one', async () => {
  await renderSheet(taskFixture([AACHEN, MARBURG, PADERBORN]));
  let reverse = sheet.getByRole('button', { name: 'Reverse' });

  await reverse.click();
  await expect.element(rows.nth(0)).toHaveTextContent('Start Paderborn Haxterberg');
  await expect.element(rows.nth(1)).toHaveTextContent('Turnpoint 1 Marburg Schönstadt');
  await expect.element(rows.nth(2)).toHaveTextContent('Finish Aachen Merzbrück');
});

it('reverses the points with a tap that ends the search', async () => {
  await withViewport(async (root) => {
    await page.viewport(400, 800);
    root.style.setProperty('--duration-base', '0s');
    let { task, taskEditor } = taskFixture(Array.from({ length: 12 }, () => AACHEN));
    await renderSheet({ task, taskEditor });
    let reverse = sheet.getByRole('button', { name: 'Reverse' });
    await sheet.getByRole('searchbox').click();
    await expect.element(sheet.getByText('Actions')).not.toBeInTheDocument();
    // The action bar returns to this place when the search ends.
    reverse.element().scrollIntoView({ block: 'end' });
    await expect.poll(() => reverse.element().getBoundingClientRect().bottom).toBeCloseTo(800, 0);

    await reverse.click();
    expect(taskEditor.points[0].id).toBe(11);
  });
});

it('has no button to reverse a task with one point', async () => {
  await renderSheet(taskFixture([AACHEN]));

  await expect.element(rows).toHaveLength(1);
  await expect.element(sheet.getByRole('button', { name: 'Reverse' })).not.toBeInTheDocument();
});
