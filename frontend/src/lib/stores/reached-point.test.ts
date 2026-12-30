import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';

import { afterEach, beforeEach, expect, it, vi } from 'vitest';

import {
  localTime,
  publishedTaskFixture,
  taskTimingFixture,
  taskValuesFixture,
} from '#lib/task/task.fixture.js';
import { ReachedPointStore } from './reached-point.svelte';

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

/** Publishes a task with three points. `reached` has the hour at which the glider reached each one. */
function publish(store: ReachedPointStore, ...reached: (number | null)[]): void {
  let target = { type: 'mapPosition', latitudeDegrees: 51, longitudeDegrees: 7 } as const;
  let value: PublishedTask = publishedTaskFixture({
    points: reached.map((_, id) => ({ id, target })),
    progress: { reached: reached.map((hours) => (hours === null ? null : localTime(hours))) },
  });
  store.apply({ topic: 'task', value });
}

it('has a reached point for 10 seconds', () => {
  let store = new ReachedPointStore();
  publish(store, 1, null, null);
  expect(store.current).toBeNull();
  publish(store, 1, 2, null);
  expect(store.current).toMatchObject({ index: 1, count: 3, time: localTime(2), taskSpeed: null });
  vi.advanceTimersByTime(9_999);
  expect(store.current).not.toBeNull();
  vi.advanceTimersByTime(1);
  expect(store.current).toBeNull();
});

it('has the task speed and the height at the finish from before the task topic', () => {
  let store = new ReachedPointStore();
  let timing = taskTimingFixture({ elapsedSeconds: 7_200, speedMetersPerSecond: 27.2 });
  publish(store, 1, 2, null);
  let value = taskValuesFixture({ timing, belowMinimumFinishHeightMeters: 30 });
  store.apply({ topic: 'taskValues', value });
  publish(store, 1, 2, 3);
  expect(store.current).toMatchObject({ index: 2, taskSpeed: 27.2, belowMinimumMeters: 30 });
  // The pilot selects an earlier point again.
  store.apply({ topic: 'taskValues', value: taskValuesFixture() });
  expect(store.current).toMatchObject({ index: 2, taskSpeed: 27.2, belowMinimumMeters: 30 });
});

it('starts the time again for the next point', () => {
  let store = new ReachedPointStore();
  publish(store, 1, null, null);
  publish(store, 1, 2, null);
  vi.advanceTimersByTime(8_000);
  publish(store, 1, 2, 3);
  vi.advanceTimersByTime(8_000);
  expect(store.current).toMatchObject({ index: 2 });
  vi.advanceTimersByTime(2_000);
  expect(store.current).toBeNull();
});

it('keeps the point when only another value of the task changes', () => {
  let store = new ReachedPointStore();
  publish(store, 1, null, null);
  publish(store, 1, 2, null);
  publish(store, 1, 2, null);
  expect(store.current).toMatchObject({ index: 1 });
});

it('takes the points of the first task and of the task after `clear()` as known', () => {
  let store = new ReachedPointStore();
  publish(store, 1, 2, null);
  expect(store.current).toBeNull();
  publish(store, 1, 2, 3);
  store.clear();
  expect(store.current).toBeNull();
  publish(store, 1, 4, null);
  expect(store.current).toBeNull();
});
