import type { PublishedTask } from '#lib/protocol/generated/PublishedTask';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint';
import type { WaypointFeature } from '#lib/waypoints';

import { expect } from '@playwright/test';

import { waypointsFixture } from '../../frontend/src/lib/map/waypoint.fixture';
import { waypointTarget } from '../../frontend/src/lib/navigation-target';
import { publishedTaskFixture, TASK_ID } from '../../frontend/src/lib/task/task.fixture';
import { RACING_RULES } from '../../frontend/src/lib/task/zones.fixture';
import { pinnedTarget, test } from './app';
import { passTapLock } from './clock';

const targets = waypointsFixture.features.map((feature) =>
  waypointTarget(feature as WaypointFeature),
);

/** Returns the points that the task editor creates for the waypoints of the fixture. */
function points(order: number[]): TaskPoint[] {
  return order.map((id) => ({ id, target: targets[id] }));
}

/** Returns the recorded call for a change of the points. */
function edit(points: TaskPoint[]) {
  return ['changeTask', TASK_ID, { type: 'edit', points, rules: RACING_RULES }];
}

function task(order: number[], target = order[0] ?? null): PublishedTask {
  return publishedTaskFixture({ points: points(order), nextId: targets.length, target });
}

for (let viewport of [
  { width: 390, height: 844 },
  { width: 844, height: 390 },
]) {
  test(`edits and navigates a task at ${viewport.width}x${viewport.height}`, async ({
    page,
    app,
  }) => {
    await page.setViewportSize(viewport);
    await page.clock.install();
    await page.addInitScript((data) => {
      window.__updraftTestWaypointData = data;
    }, waypointsFixture);
    await app.open('/task');
    await app.emit({
      topic: 'waypoints',
      value: {
        generation: 1,
        sources: [{ type: 'active', sourceName: 'local.cup', waypointCount: 3, warnings: [] }],
      },
    });
    let rows = page.getByRole('list').getByRole('listitem');
    // The empty task starts in the add mode, and the lowest sheet hides the list.
    if (viewport.height > viewport.width) {
      await page.getByRole('button', { name: 'Resize panel' }).dblclick();
    }
    // The sheet shows all points before the core publishes the first one.
    for (let id of [0, 1, 2]) {
      await page.getByRole('button', { name: 'Add by name' }).click();
      await page.getByRole('searchbox', { name: 'Find a waypoint' }).fill(`point ${id}`);
      await page.getByRole('button', { name: `Point ${id}` }).click();
      await expect(rows).toHaveCount(id + 1);
    }
    for (let order of [[0], [0, 1], [0, 1, 2]]) {
      let command = edit(points(order));
      expect((await app.navigationCommands()).slice(order.length - 1)).toEqual([command]);
      await app.emit({ topic: 'task', value: task(order) });
    }
    await expect(rows).toHaveCount(3);
    await page.waitForFunction(
      () =>
        window.__updraftApp!.mapState.map?.getLayer('task-route-line') &&
        window.__updraftApp!.mapState.map?.getLayer('task-zone-outline'),
    );
    await rows.nth(2).getByRole('button').click();
    let moveEarlier = page.getByRole('button', { name: 'Move earlier' });
    await expect(moveEarlier).toBeVisible();
    // The details ignore the second tap of a double tap.
    await passTapLock(page);
    await moveEarlier.click();
    await app.emit({ topic: 'task', value: task([0, 2, 1]) });
    let flyHere = page.getByRole('button', { name: 'Fly here' });
    await flyHere.click();
    await app.emit({ topic: 'task', value: task([0, 2, 1], 2) });
    await app.emitNavigation({ type: 'task' });
    await expect(flyHere).toBeDisabled();
    await page.getByRole('button', { name: 'Back', exact: true }).click();
    await expect(rows.nth(1)).toContainText('Point 2');
    await expect(rows.nth(1)).toContainText('Next');
    await page.getByRole('button', { name: 'Back to map' }).click();
    await page.getByRole('link', { name: 'Main menu' }).click();
    await page.getByRole('link', { name: 'Navigation', exact: true }).click();
    await page.getByRole('button', { name: 'Pin target', exact: true }).click();
    await app.emitPins([pinnedTarget(0, { type: 'task' }, true)]);
    await expect(page.getByRole('link', { name: 'Task', exact: true })).toHaveCount(1);
    await app.emitNavigation({ type: 'traffic', id: 'ABC123' });
    await app.emitPins([pinnedTarget(0, { type: 'task' })]);
    await page.getByRole('link', { name: 'Task', exact: true }).click();
    await expect(rows.nth(1)).toContainText('Next');
    // At half height, the button is below the visible part of the list.
    if (viewport.height > viewport.width) {
      await page.getByRole('button', { name: 'Resize panel' }).click();
    }
    await page.getByRole('button', { name: 'New task' }).click();
    await app.emit({ topic: 'task', value: { ...task([]), id: 'new' } });
    await expect(page.getByRole('status')).toHaveText('Tap where you start');
    await expect(rows).toHaveCount(0);
    expect((await app.navigationCommands()).slice(3)).toEqual([
      edit(points([0, 2, 1])),
      ['changeTask', TASK_ID, { type: 'select', id: 2 }],
      ['pinTarget', { type: 'task' }],
      ['openNewTask'],
    ]);
  });
}
