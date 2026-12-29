import type { ComponentProps } from 'svelte';

import { afterEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { AAT_RULES, AAT_ZONES } from '#lib/task/zones.fixture.js';
import { withViewport } from '#lib/viewport.fixture.js';
import { InsertionPreview } from './insertion-preview.svelte';
import PreviewSheet from './PreviewSheet.svelte';
import {
  AACHEN,
  FREE_POINT,
  MARBURG,
  PADERBORN,
  taskFixture,
  waypointFeature,
} from './task.fixture';

const KORBACH = { ...AACHEN, name: 'Korbach', latitudeDegrees: 51.3, longitudeDegrees: 8.9 };
const sheet = page.getByRole('region', { name: 'New point', exact: true });

afterEach(() => applyLocaleSetting('en'));

const AAT = { rules: AAT_RULES, zones: AAT_ZONES };

async function renderPreview(targets = [AACHEN, MARBURG, PADERBORN], change = {}) {
  let { task, taskEditor } = taskFixture(targets, change);
  let preview = new InsertionPreview(taskEditor, () => task.zones);
  preview.show(KORBACH);
  let props = {
    point: preview.current!,
    task,
    taskEditor,
    waypoints: [AACHEN, MARBURG, PADERBORN].map(waypointFeature),
    distanceUnit: 'km',
    size: 'half',
    onCoveredArea: () => {},
    onOtherLeg: vi.fn<() => void>(),
    onInsert: vi.fn<() => void>(),
    onCancel: vi.fn<() => void>(),
    onSelect: vi.fn<(id: number) => void>(),
  } satisfies ComponentProps<typeof PreviewSheet>;
  let { rerender } = await render(PreviewSheet, props);
  return { ...props, preview, rerender };
}

it('shows the leg, the detour, and the total distance', async () => {
  let { preview, rerender } = await renderPreview();
  await expect.element(sheet.getByRole('heading')).toHaveTextContent('Korbach');
  await expect.element(sheet.getByText('Between 1 and F · +1.2 km · 277 km')).toBeVisible();

  preview.showOtherLeg();
  await rerender({ point: preview.current! });
  await expect.element(sheet.getByText('Between S and 2 · +59 km · 335 km')).toBeVisible();
});

it('shows the range of an AAT instead of the detour', async () => {
  await renderPreview([AACHEN, MARBURG, PADERBORN], AAT);
  let text = sheet.getByText('Between 1 and F · 249–314 km', { exact: true });
  await expect.element(text).toBeVisible();
  // The legs go through the centers of the areas.
  await expect
    .element(sheet.getByRole('listitem').nth(1))
    .toHaveTextContent('185 km · 67 % · 087°');
});

it('shows where a free point is', async () => {
  let { preview, rerender } = await renderPreview();
  preview.moveTo(FREE_POINT);
  await rerender({ point: preview.current! });

  await expect.element(sheet.getByRole('heading')).toHaveTextContent('Free point');
  let header = document.querySelector('header');
  expect(header).toHaveTextContent('17 km · 323° from Marburg Schönstadt');
});

it('inserts, cancels, and selects another leg', async () => {
  let { onInsert, onCancel, onOtherLeg } = await renderPreview();
  await sheet.getByRole('button', { name: 'Other leg' }).click();
  expect(onOtherLeg).toHaveBeenCalledOnce();
  await sheet.getByRole('button', { name: 'Insert' }).click();
  expect(onInsert).toHaveBeenCalledOnce();
  await sheet.getByRole('button', { name: 'Cancel' }).click();
  expect(onCancel).toHaveBeenCalledOnce();
});

it('has no other leg in a task with two points', async () => {
  await renderPreview([AACHEN, MARBURG]);
  await expect.element(sheet.getByRole('button', { name: 'Other leg' })).toBeDisabled();
});

it('shows the list with the new point, but without handles', async () => {
  let { onSelect } = await renderPreview();
  let rows = sheet.getByRole('listitem');
  expect(rows.elements()).toHaveLength(4);
  await expect.element(rows.nth(2)).toHaveTextContent('Korbach');
  expect(document.querySelector('.handle')).toBeNull();
  await rows.nth(1).getByRole('button').click();
  expect(onSelect).toHaveBeenCalledExactlyOnceWith(1);
});

it('keeps its lowest height for a long name', async () => {
  applyLocaleSetting('de');
  await withViewport(async () => {
    await page.viewport(360, 740);
    let german = page.getByRole('region', { name: 'Neuer Punkt' });
    let headerHeight = () =>
      german.getByRole('heading').element().closest('header')!.getBoundingClientRect().height;
    let { preview, rerender } = await renderPreview();
    let height = headerHeight();

    preview.show({ ...KORBACH, name: 'Donaueschingen-Villingen Segelfluggelände' });
    await rerender({ point: preview.current! });
    await expect.element(german.getByRole('heading')).toHaveTextContent('Donaueschingen');
    expect(headerHeight()).toBe(height);
  });
});
