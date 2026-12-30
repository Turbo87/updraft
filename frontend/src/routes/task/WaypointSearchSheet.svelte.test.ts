import type { ComponentProps } from 'svelte';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../app.css';

import { AAT_RULES } from '#lib/task/zones.fixture.js';
import {
  AACHEN,
  FREE_POINT,
  MARBURG,
  PADERBORN,
  taskFixture,
  waypointFeature,
} from './task.fixture';
import WaypointSearchSheet from './WaypointSearchSheet.svelte';

const sheet = page.getByRole('region');
const field = sheet.getByRole('searchbox', { name: 'Find a waypoint' });
const results = sheet.getByRole('listitem');

const WAYPOINTS = [AACHEN, MARBURG, PADERBORN].map(waypointFeature);

async function renderSearch(props: Partial<ComponentProps<typeof WaypointSearchSheet>> = {}) {
  let onPick = vi.fn<ComponentProps<typeof WaypointSearchSheet>['onPick']>();
  let { rerender } = await render(WaypointSearchSheet, {
    taskEditor: taskFixture([]).taskEditor,
    waypoints: WAYPOINTS,
    onRetry: () => {},
    glider: null,
    distanceUnit: 'km',
    size: 'full',
    onCoveredArea: () => {},
    onPick,
    onBack: () => {},
    onClose: () => {},
    ...props,
  });
  return { onPick, rerender };
}

it('shows the waypoints nearest to the last point first and adds one with a tap', async () => {
  let { taskEditor } = taskFixture([PADERBORN, AACHEN]);
  let { onPick } = await renderSearch({ taskEditor });

  await expect.element(sheet.getByText('Distances from Aachen Merzbrück')).toBeVisible();
  await expect.element(results.nth(0)).toHaveTextContent('Aachen Merzbrück Last point');
  await expect.element(results.nth(1)).toHaveTextContent('Marburg Schönstadt 185 km · 087°');
  await expect.element(results.nth(2)).toHaveTextContent('Paderborn Haxterberg 205 km · 061°');

  await results.nth(1).getByRole('button').click();
  expect(onPick).toHaveBeenCalledExactlyOnceWith(MARBURG);
});

it('measures from the last turnpoint of a closed task and also disables the finish', async () => {
  let { taskEditor } = taskFixture([AACHEN, PADERBORN, MARBURG, AACHEN]);
  await renderSearch({ taskEditor });

  await expect.element(sheet.getByText('Distances from Marburg Schönstadt')).toBeVisible();
  await expect.element(results.nth(0)).toHaveTextContent('Marburg Schönstadt Turnpoint 2');
  await expect.element(results.nth(1)).toHaveTextContent('Paderborn Haxterberg 90 km · 358°');
  await expect.element(results.nth(2)).toHaveTextContent('Aachen Merzbrück Finish');
  for (let [row, disabled] of [true, false, true].entries()) {
    let button = results.nth(row).getByRole('button');
    await (disabled ? expect.element(button).toBeDisabled() : expect.element(button).toBeEnabled());
  }
});

it('names an area of an AAT', async () => {
  let { taskEditor } = taskFixture([AACHEN, PADERBORN, MARBURG, AACHEN], { rules: AAT_RULES });
  await renderSearch({ taskEditor });

  await expect.element(results.nth(0)).toHaveTextContent('Marburg Schönstadt Area 2');
});

it('opens with the focus in the field and finds a waypoint by its name', async () => {
  await renderSearch({ taskEditor: taskFixture([AACHEN]).taskEditor });

  await expect.element(field).toHaveFocus();
  // A screen reader announces only a text that appears in an existing region.
  let status = sheet.getByRole('status');
  await expect.element(status).toHaveTextContent(/^$/);
  await userEvent.keyboard('schoen marb');
  await expect.element(results).toHaveLength(1);
  await expect.element(results).toHaveTextContent('Marburg Schönstadt');

  await field.fill('nowhere');
  await expect.element(results).toHaveLength(0);
  await expect.element(status).toHaveTextContent('No waypoint with this name.');
});

it('gives the focus back with Enter, so that the on-screen keyboard closes', async () => {
  await renderSearch();

  await expect.element(field).toHaveFocus();
  await userEvent.keyboard('{Enter}');
  await expect.element(field).not.toHaveFocus();
});

it('measures from the replaced point and disables this point and its neighbors', async () => {
  let { taskEditor } = taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN]);
  let near = { ...MARBURG, name: 'Near Marburg', latitudeDegrees: 50.9 };
  let { onPick } = await renderSearch({
    taskEditor,
    replaced: taskEditor.points[1],
    waypoints: [...WAYPOINTS, waypointFeature(near)],
  });

  await expect
    .element(sheet.getByRole('heading', { name: 'Replace Marburg Schönstadt' }))
    .toBeVisible();
  await expect.element(results.nth(0)).toHaveTextContent('Marburg Schönstadt Turnpoint 1');
  await expect.element(results.nth(1)).toHaveTextContent('Near Marburg 2.4 km · 000°');
  await expect.element(results.nth(2)).toHaveTextContent('Paderborn Haxterberg Turnpoint 2');
  await expect.element(results.nth(3)).toHaveTextContent('Aachen Merzbrück Start');
  for (let row of [0, 2, 3]) {
    await expect.element(results.nth(row).getByRole('button')).toBeDisabled();
  }
  await results.nth(1).getByRole('button').click();
  expect(onPick).toHaveBeenCalledExactlyOnceWith(near);
});

it('can replace a point with the waypoint of a point that is not its neighbor', async () => {
  let { taskEditor } = taskFixture([AACHEN, MARBURG, PADERBORN]);
  await renderSearch({ taskEditor, replaced: taskEditor.points[0] });

  await field.fill('paderborn');
  await expect.element(results.getByRole('button')).toBeEnabled();
});

it('starts from the glider without a task and keeps the order while the glider flies', async () => {
  let { rerender } = await renderSearch({ glider: { ...PADERBORN, latitudeDegrees: 51.7 } });

  await expect.element(sheet.getByText('Distances from your position')).toBeVisible();
  await expect.element(results.nth(0)).toHaveTextContent('Paderborn Haxterberg 1.3 km · 180°');
  await rerender({ glider: AACHEN });
  await expect.element(results.nth(0)).toHaveTextContent('Paderborn Haxterberg 1.3 km · 180°');
});

it('sorts by name without a task and a position', async () => {
  await renderSearch();

  await expect.element(results.nth(0)).toHaveTextContent('Aachen Merzbrück');
  await expect.element(results.nth(1)).toHaveTextContent('Marburg Schönstadt');
  await expect.element(sheet).not.toHaveTextContent('km');
});

it('shows the first 50 waypoints and returns to the top after an input', async () => {
  let waypoints = Array.from({ length: 60 }, (_, index) =>
    waypointFeature({ ...AACHEN, name: `Point ${index + 10}` }),
  );
  await renderSearch({ waypoints });

  await expect.element(results).toHaveLength(50);
  results.nth(49).element().scrollIntoView();
  await expect.element(results.nth(0)).not.toBeInViewport();
  await field.fill('point');
  await expect.element(results.nth(0)).toBeInViewport({ ratio: 1 });
});

it('tells why it has no waypoints', async () => {
  let onRetry = vi.fn<() => void>();
  let { rerender } = await renderSearch({ waypoints: 'loading', onRetry });
  let status = sheet.getByRole('status');
  await expect.element(status).toHaveTextContent('Loading waypoints…');

  await rerender({ waypoints: [] });
  await expect.element(status).toHaveTextContent('No waypoints. Import or enable a waypoint file');

  await rerender({ waypoints: 'failed' });
  await expect.element(sheet.getByRole('alert')).toHaveTextContent('Could not load waypoints.');
  await sheet.getByRole('button', { name: 'Retry' }).click();
  expect(onRetry).toHaveBeenCalledOnce();
});

it('measures from a free point', async () => {
  let { taskEditor } = taskFixture([AACHEN, FREE_POINT]);
  let { rerender } = await renderSearch({ taskEditor });
  await expect.element(sheet.getByText('Distances from Free point')).toBeVisible();
  await expect.element(results.nth(0)).toHaveTextContent('Marburg Schönstadt 17 km · 143°');

  await rerender({ replaced: taskEditor.points[1] });
  await expect.element(sheet.getByRole('heading')).toHaveTextContent('Replace Free point');
});
