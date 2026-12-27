import type { ComponentProps } from 'svelte';

import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { zoneFixture } from '#lib/task/zones.fixture.js';
import { withViewport } from '#lib/viewport.fixture.js';
import PointSheet from './PointSheet.svelte';
import {
  AACHEN,
  FREE_POINT,
  MARBURG,
  PADERBORN,
  taskFixture,
  waypointFeature,
} from './task.fixture';

const sheet = page.getByRole('region', { name: 'Task point', exact: true });
const order = sheet.getByRole('group', { name: 'Order' });
const flyHere = sheet.getByRole('button', { name: 'Fly here' });

let now = 0;
beforeEach(() => {
  now = performance.now();
  vi.spyOn(performance, 'now').mockImplementation(() => now);
  vi.spyOn(Event.prototype, 'timeStamp', 'get').mockImplementation(() => now);
});
afterEach(() => {
  vi.restoreAllMocks();
  applyLocaleSetting('en');
});

/**
 * Shows the point with this ID, and waits until the sheet accepts taps. The IDs of the fixture count
 * from 0.
 */
async function renderPoint(id: number, props: Partial<ComponentProps<typeof PointSheet>> = {}) {
  let { task, taskEditor } = taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN]);
  await render(PointSheet, {
    point: taskEditor.points[id],
    task,
    taskEditor,
    isTaskTarget: true,
    waypoints: [AACHEN, MARBURG, PADERBORN].map(waypointFeature),
    distanceUnit: 'km',
    size: 'half',
    onCoveredArea: () => {},
    onZone: () => {},
    onReplace: () => {},
    onBack: () => {},
    onClose: () => {},
    ...props,
  });
  now += 600;
  return taskEditor;
}

it('shows the name, the role, and the zone of the point', async () => {
  await renderPoint(2);

  await expect.element(sheet.getByRole('heading')).toHaveTextContent('Paderborn Haxterberg');
  await expect.element(sheet.getByText('Turnpoint 2', { exact: true })).toBeVisible();
  await expect.element(sheet.getByText('10 km Keyhole', { exact: true })).toBeVisible();
  await expect.element(sheet.getByText('Next')).not.toBeInTheDocument();
});

it('shows the own zone of the point', async () => {
  let fixture = taskFixture([AACHEN, MARBURG, PADERBORN]);
  let point = fixture.task.points[2];
  point.zone = zoneFixture();
  await renderPoint(2, { point, ...fixture });

  await expect.element(sheet.getByText('Cylinder 500 m', { exact: true })).toBeVisible();
});

it('shows where a free point is', async () => {
  let { task, taskEditor } = taskFixture([AACHEN, FREE_POINT]);
  await renderPoint(1, { point: taskEditor.points[1], task, taskEditor });

  await expect.element(sheet.getByRole('heading')).toHaveTextContent('Free point');
  await expect.element(sheet.getByText('17 km · 323° from Marburg Schönstadt')).toBeVisible();
});

it('moves the point until it is the first or the last one', async () => {
  let taskEditor = await renderPoint(2);
  let earlier = order.getByRole('button', { name: 'Move earlier' });
  let later = order.getByRole('button', { name: 'Move later' });
  let ids = () => taskEditor.points.map(({ id }) => id);

  await expect.element(order.getByText('After 1')).toBeVisible();
  await later.click();
  expect(ids()).toEqual([0, 1, 3, 2]);
  await expect.element(sheet.getByText('Finish', { exact: true })).toBeVisible();
  await expect.element(later).toBeDisabled();

  await earlier.click();
  await earlier.click();
  await expect.element(order.getByText('After S')).toBeVisible();
  await earlier.click();
  expect(ids()).toEqual([2, 0, 1, 3]);
  await expect.element(sheet.getByText('Start', { exact: true })).toBeVisible();
  await expect.element(order.getByText('First')).toBeVisible();
  await expect.element(earlier).toBeDisabled();
});

it('has no order in a task with one point', async () => {
  let { task, taskEditor } = taskFixture([AACHEN]);
  await renderPoint(0, { point: taskEditor.points[0], task, taskEditor });

  await expect.element(sheet.getByRole('heading')).toBeVisible();
  await expect.element(order).not.toBeInTheDocument();
  await expect.element(flyHere).toBeDisabled();
});

it('ignores the second tap of a double tap that opened the details', async () => {
  let taskEditor = await renderPoint(1);
  let later = order.getByRole('button', { name: 'Move later' });
  let ids = () => taskEditor.points.map(({ id }) => id);

  now -= 1;
  await later.click();
  await sheet.getByRole('button', { name: 'Remove' }).click();
  expect(ids()).toEqual([0, 1, 2, 3]);
  now += 1;
  await later.click();
  await later.click();
  expect(ids()).toEqual([0, 2, 3, 1]);
});

it('ignores the second tap also when a slow phone handles it late', async () => {
  let taskEditor = await renderPoint(1);
  // The finger touched the screen before the end of the lock, but the sheet handles the tap after it.
  vi.spyOn(Event.prototype, 'timeStamp', 'get').mockImplementation(() => now - 1);

  await sheet.getByRole('button', { name: 'Remove' }).click();
  expect(taskEditor.points.map(({ id }) => id)).toEqual([0, 1, 2, 3]);
});

it('undoes a change, but not with the second tap of a double tap', async () => {
  let taskEditor = await renderPoint(1, { showsHistory: true });
  let ids = () => taskEditor.points.map(({ id }) => id);
  let undo = sheet.getByRole('button', { name: 'Undo' });
  await expect.element(undo).not.toBeInTheDocument();

  let later = order.getByRole('button', { name: 'Move later' });
  let { top } = later.element().getBoundingClientRect();
  await later.click();
  expect(ids()).toEqual([0, 2, 1, 3]);
  await expect.element(undo).toBeEnabled();
  // The new row must not move the button below the finger.
  expect(later.element().getBoundingClientRect().top).toBe(top);

  now -= 1;
  await undo.click();
  expect(ids()).toEqual([0, 2, 1, 3]);
  now += 1;
  await undo.click();
  expect(ids()).toEqual([0, 1, 2, 3]);
  await sheet.getByRole('button', { name: 'Redo' }).click();
  expect(ids()).toEqual([0, 2, 1, 3]);
});

it('keeps all buttons inside the narrow panel of a small phone in landscape', async () => {
  applyLocaleSetting('de');
  await withViewport(async () => {
    await page.viewport(568, 320);
    await renderPoint(1);
    let panel = page.getByRole('region', { name: 'Aufgabenpunkt' });
    await expect.poll(() => panel.element().getBoundingClientRect().width).toBeLessThan(270);
    let { right } = panel.element().getBoundingClientRect();
    for (let name of ['Später anfliegen', 'Hierhin fliegen', 'Zone', 'Ersetzen', 'Entfernen']) {
      let button = panel.getByRole('button', { name }).element();
      expect(button.getBoundingClientRect().right, name).toBeLessThan(right);
    }
  });
});

it('fills the width of a tablet in portrait with the buttons', async () => {
  await withViewport(async () => {
    await page.viewport(800, 1200);
    await renderPoint(1);
    let bounds = (button: typeof flyHere) => button.element().getBoundingClientRect();
    let remove = sheet.getByRole('button', { name: 'Remove' });
    await expect.poll(() => bounds(remove).right - bounds(flyHere).left).toBeCloseTo(512, 0);
    expect(bounds(remove).width).toBeCloseTo(bounds(flyHere).width, 0);
  });
});

it('removes the point', async () => {
  let taskEditor = await renderPoint(1);

  await sheet.getByRole('button', { name: 'Remove' }).click();
  expect(taskEditor.points.map(({ id }) => id)).toEqual([0, 2, 3]);
});

it.each([
  ['the page for the zone', 'Zone', 'onZone'],
  ['the search for another waypoint', 'Replace', 'onReplace'],
])('opens %s, but not with the second tap of a double tap', async (_, name, property) => {
  let onOpen = vi.fn<() => void>();
  await renderPoint(1, { [property]: onOpen });
  let button = sheet.getByRole('button', { name });

  now -= 1;
  await button.click();
  expect(onOpen).not.toHaveBeenCalled();
  now += 1;
  await button.click();
  expect(onOpen).toHaveBeenCalledOnce();
});

it('flies to a point that is not the target', async () => {
  let taskEditor = await renderPoint(2);
  let select = vi.spyOn(taskEditor, 'select');

  await flyHere.click();
  expect(select).toHaveBeenCalledExactlyOnceWith(taskEditor.points[2]);
});

it('disables "Fly here" only while Updraft flies to the point', async () => {
  await renderPoint(1);
  await expect.element(sheet.getByText('Next')).toBeVisible();
  await expect.element(flyHere).toBeDisabled();
});

it('returns from another target to the next point of the task', async () => {
  await renderPoint(1, { isTaskTarget: false });
  await expect.element(sheet.getByText('Next')).toBeVisible();
  await expect.element(flyHere).toBeEnabled();
});

it('shows a rejected change', async () => {
  let taskEditor = await renderPoint(1);
  taskEditor.failed = true;
  await expect.element(sheet.getByRole('alert')).toHaveTextContent('The task change failed');
});
