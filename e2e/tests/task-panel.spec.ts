import type { Page } from '@playwright/test';
import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask';
import type { TestApp } from './app';

import { expect } from '@playwright/test';

import {
  localTime,
  publishedTaskFixture,
  TASK_ID,
  taskTimingFixture,
  taskValuesFixture,
} from '../../frontend/src/lib/task/task.fixture';
import { pinnedTarget, test } from './app';

function waypoint(name: string, latitudeDegrees: number): NavigationTarget {
  return { type: 'waypoint', name, latitudeDegrees, longitudeDegrees: 6.2, elevationMeters: 190 };
}

const POINTS = ['Alpha', 'Bravo', 'Charlie'].map((name, id) => ({
  id,
  target: waypoint(name, 50.8 + id / 10),
}));

function taskTo(target: number | null, values: Partial<PublishedTask> = {}): PublishedTask {
  let progress = { reached: [localTime(13), null, null] };
  return publishedTaskFixture({ points: POINTS, nextId: 3, target, progress, ...values });
}

/** Opens the Flight View with a task to its first turnpoint and with this navigation target. */
async function openTask(app: TestApp, target: NavigationTarget | null = { type: 'task' }) {
  await app.open('/');
  await app.emit({ topic: 'task', value: taskTo(1) });
  let remainingDistance = { meters: 18_400, stale: false };
  let value = taskValuesFixture({
    distanceMeters: 22_200,
    remainingDistance,
    arrival: { marginMeters: 320, stale: false },
    lastStart: localTime(13),
    timing: taskTimingFixture({
      elapsedSeconds: 3_780,
      speedMetersPerSecond: 27.2,
      lastHourSpeedMetersPerSecond: 28.9,
    }),
  });
  await app.emit({ topic: 'taskValues', value });
  await app.emitNavigation(target);
}

function panel(page: Page) {
  return page.getByRole('region', { name: 'Task', exact: true });
}

async function openFromMenu(page: Page) {
  await page.getByRole('link', { name: 'Main menu' }).click();
  await page.getByRole('link', { name: 'Task', exact: true }).click();
}

test('opens from the target bar and shows the values', async ({ page, app }) => {
  await openTask(app);
  await page.getByRole('link', { name: 'Target details' }).click();
  await expect(panel(page)).toContainText('Next: Turnpoint 1');
  await expect(panel(page)).toContainText('Bravo');
  await expect(panel(page)).toContainText(/Remaining\s*18\s*km/);
  await expect(panel(page)).toContainText(/Arrival\s*\+320\s*m/);
  await expect(panel(page)).toContainText(/Task speed\s*98\s*km\/h/);
  await expect(panel(page)).toContainText(/Last 60 min\s*104\s*km\/h/);
  await expect(panel(page)).toContainText(/Since start\s*1:03/);
  await page.goBack();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(panel(page)).toBeHidden();
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('returns from the editor to the map with one Back', async ({ page, app }) => {
  await openTask(app);
  await page.getByRole('link', { name: 'Target details' }).click();
  await panel(page).getByRole('button', { name: 'Edit task' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/task');
  await page.goBack();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('keeps a goto after an arrow until the pilot returns to the task', async ({ page, app }) => {
  await openTask(app, waypoint('Elsewhere', 51));
  await openFromMenu(page);
  await expect(panel(page)).toBeVisible();
  // The arrows ignore a tap directly after the panel opens.
  await page.waitForTimeout(600);
  await panel(page).getByRole('button', { name: 'Next point' }).click();
  await app.emit({ topic: 'task', value: taskTo(2) });
  await expect(panel(page)).toContainText('Next: Finish');
  await panel(page).getByRole('button', { name: 'Fly task' }).click();
  expect(await app.navigationCommands()).toEqual([
    ['changeTask', TASK_ID, { type: 'makeNext', id: 2 }],
    ['setNavigationTarget', { type: 'task' }],
  ]);
  await app.emitNavigation({ type: 'task' });
  await expect(panel(page).getByRole('button', { name: 'Fly task' })).toBeHidden();

  await panel(page).getByRole('button', { name: 'Back to map' }).click();
  await expect(page).toHaveURL((url) => url.pathname === '/');
});

test('opens the panel from a pin, but the editor with fewer than two points', async ({
  page,
  app,
}) => {
  await openTask(app, waypoint('Elsewhere', 51));
  await app.emitPins([pinnedTarget(0, { type: 'task' })]);
  let pin = page.getByRole('region', { name: 'Pinned targets' }).getByRole('link');
  await pin.click();
  await expect(page).toHaveURL((url) => url.pathname === '/task-panel');
  await page.goBack();

  await app.emit({ topic: 'task', value: taskTo(null, { points: [POINTS[0]] }) });
  await pin.click();
  await expect(page).toHaveURL((url) => url.pathname === '/task');
  await page.goBack();
  await openFromMenu(page);
  await expect(page).toHaveURL((url) => url.pathname === '/task');
});

test('ignores the arrows during a seek in a replay', async ({ page, app }) => {
  await openTask(app);
  await page.getByRole('link', { name: 'Target details' }).click();
  let next = panel(page).getByRole('button', { name: 'Next point' });
  await expect(next).toBeEnabled();
  let replay = {
    fileName: 'Flight.igc',
    unixMilliseconds: Date.UTC(2026, 6, 4, 12),
    playback: 'playing',
    speed: 1,
  } as const;
  await app.emit({ topic: 'replay', value: { ...replay, seek: { target: 0, percent: 50 } } });
  await expect(next).toBeDisabled();
  await app.emit({ topic: 'replay', value: { ...replay, seek: null } });
  await expect(next).toBeEnabled();
});
