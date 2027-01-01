import type { Page } from '@playwright/test';
import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget';
import type { PublishedTask } from '#lib/protocol/generated/PublishedTask';
import type { TaskValues } from '#lib/protocol/generated/TaskValues';
import type { TestApp } from './app';

import { expect } from '@playwright/test';

import {
  localTime,
  publishedTaskFixture,
  TASK_ID,
  taskTimingFixture,
  taskValuesFixture,
} from '../../frontend/src/lib/task/task.fixture';
import { AAT_RULES, AAT_ZONES } from '../../frontend/src/lib/task/zones.fixture';
import { pinnedTarget, test } from './app';
import { passTapLock } from './clock';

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
    predictedFinish: { time: localTime(14, 21), durationSeconds: 4_860, stale: false },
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
  await expect(panel(page)).toContainText(/Finish\s*2:21\s*PM/);
  await page.goBack();
  await expect(page).toHaveURL((url) => url.pathname === '/');
  await expect(panel(page)).toBeHidden();
  await page.goBack();
  await expect(page).toHaveURL('about:blank');
});

test('shows the plan, the time left, and the result of an AAT', async ({ page, app }) => {
  await openTask(app);
  let aat = { rules: AAT_RULES, zones: AAT_ZONES };
  let emitValues = (values: Partial<TaskValues>) =>
    app.emit({
      topic: 'taskValues',
      value: taskValuesFixture({ distanceMeters: 29_000, ...values }),
    });
  await app.emit({ topic: 'task', value: taskTo(0, { ...aat, progress: { reached: [] } }) });
  await emitValues({});
  await page.getByRole('link', { name: 'Target details' }).click();
  await expect(panel(page)).toContainText(/Minimum time\s*3:00/);
  await expect(panel(page)).toContainText(/Task distance\s*29\s*km\s*17–41/);
  await expect(panel(page)).toContainText(/Required\s*10\s*km\/h\s*6–14/);

  await app.emit({ topic: 'task', value: taskTo(1, aat) });
  await emitValues({
    remainingDistance: { meters: 18_400, stale: false },
    predictedFinish: { time: localTime(16, 8), durationSeconds: 11_280, stale: false },
    lastStart: localTime(13),
    timing: taskTimingFixture({
      elapsedSeconds: 9_000,
      speedMetersPerSecond: 27.2,
      lastHourSpeedMetersPerSecond: 28.9,
    }),
  });
  await expect(panel(page)).toContainText('Next: Area 1');
  await expect(panel(page)).toContainText(/Time left\s*0:30/);
  await expect(panel(page)).toContainText(/Remaining\s*18\s*km/);
  await expect(panel(page)).toContainText(/Required\s*37\s*km\/h/);
  await expect(panel(page)).toContainText(/Task speed\s*98\s*km\/h/);
  await expect(panel(page)).toContainText(/Last 60 min\s*104\s*km\/h/);
  await expect(panel(page)).toContainText(/Finish\s*4:08\s*PM\s*\+0:08/);

  let reached = [localTime(13), localTime(14), localTime(15, 54)];
  await app.emit({ topic: 'task', value: taskTo(null, { ...aat, progress: { reached } }) });
  await emitValues({
    distanceMeters: 33_400,
    lastStart: localTime(13),
    timing: taskTimingFixture({ elapsedSeconds: 10_440, speedMetersPerSecond: 3.1 }),
  });
  await expect(panel(page)).toContainText(/Task speed\s*11\s*km\/h/);
  await expect(panel(page)).toContainText(/Duration\s*2:54:00\s*0:06 too early/);
  await expect(panel(page)).toContainText(/Task distance\s*33\s*km/);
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
  await page.clock.install();
  await openTask(app, waypoint('Elsewhere', 51));
  await openFromMenu(page);
  await expect(panel(page)).toBeVisible();
  // The arrows ignore a tap directly after the panel opens.
  await passTapLock(page);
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
