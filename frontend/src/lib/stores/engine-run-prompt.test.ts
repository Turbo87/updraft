import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';
import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun.js';

import { afterEach, beforeEach, expect, it, vi } from 'vitest';

import { engineRunFixture } from '#lib/engine-run.fixture.js';
import { EngineRunPromptStore } from './engine-run-prompt.svelte';

const REPLAY: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: 0,
  seek: null,
  playback: 'playing',
  speed: 1,
};
const RUNNING = engineRunFixture(1_000, null);

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

function publish(store: EngineRunPromptStore, ...value: TrailEngineRun[]): void {
  store.apply({ topic: 'trailEngineRuns', value });
}

function publishRemoved(store: EngineRunPromptStore, ...value: number[]): void {
  store.apply({ topic: 'removedEngineRuns', value });
}

/** Returns a store that asks about `RUNNING`. */
function askingStore(): EngineRunPromptStore {
  let store = new EngineRunPromptStore();
  publish(store);
  publish(store, RUNNING);
  expect(store.current).toMatchObject({ run: RUNNING, removed: false });
  return store;
}

it('asks about a new engine run for 1 minute, also after the engine stops', () => {
  let store = askingStore();
  vi.advanceTimersByTime(30_000);
  let stopped = engineRunFixture(1_000, 40_000);
  publish(store, stopped);
  expect(store.current).toMatchObject({ run: stopped, removed: false });
  vi.advanceTimersByTime(29_999);
  expect(store.current).not.toBeNull();
  vi.advanceTimersByTime(1);
  expect(store.current).toBeNull();
});

it('does not ask again after the answer', () => {
  let store = askingStore();
  store.close();
  expect(store.current).toBeNull();
  publish(store, engineRunFixture(1_000, 40_000));
  expect(store.current).toBeNull();
});

it('offers the undo for 10 seconds after a removal', () => {
  let store = askingStore();
  vi.advanceTimersByTime(55_000);
  publishRemoved(store, RUNNING.start);
  expect(store.current).toMatchObject({ run: RUNNING, removed: true });
  vi.advanceTimersByTime(9_999);
  expect(store.current).not.toBeNull();
  vi.advanceTimersByTime(1);
  expect(store.current).toBeNull();
});

it('asks again for 1 minute after the undo', () => {
  let store = askingStore();
  publishRemoved(store, RUNNING.start);
  vi.advanceTimersByTime(9_000);
  publishRemoved(store);
  expect(store.current).toMatchObject({ run: RUNNING, removed: false });
  vi.advanceTimersByTime(59_999);
  expect(store.current).not.toBeNull();
  vi.advanceTimersByTime(1);
  expect(store.current).toBeNull();
});

it('asks about the next engine run after a removal', () => {
  let store = askingStore();
  publishRemoved(store, RUNNING.start);
  let next = engineRunFixture(80_000, null);
  publish(store, engineRunFixture(1_000, 40_000), next);
  expect(store.current).toMatchObject({ run: next, removed: false });
  vi.advanceTimersByTime(59_999);
  expect(store.current).not.toBeNull();
});

it('asks only while the engine runs in free flight', () => {
  let store = new EngineRunPromptStore();
  publish(store);
  // After a change to an aircraft with an engine, the list has the earlier runs.
  let stopped = engineRunFixture(1_000, 40_000);
  publish(store, stopped);
  expect(store.current).toBeNull();
  let launch = engineRunFixture(80_000, null, { isInFreeFlight: false });
  publish(store, stopped, launch);
  expect(store.current).toBeNull();
  // The release is sometimes confirmed later than the engine run.
  publish(store, stopped, { ...launch, isInFreeFlight: true });
  expect(store.current).toMatchObject({ run: { start: 80_000 } });
});

it('closes when the engine run disappears', () => {
  let store = askingStore();
  publish(store);
  expect(store.current).toBeNull();
});

it('takes the engine run of the first topic and of the topic after `clear()` as known', () => {
  let store = new EngineRunPromptStore();
  publish(store, RUNNING);
  publish(store, RUNNING);
  expect(store.current).toBeNull();

  store = askingStore();
  store.clear();
  expect(store.current).toBeNull();
  publish(store, engineRunFixture(80_000, null));
  expect(store.current).toBeNull();
});

it('does not ask during a replay', () => {
  let store = new EngineRunPromptStore();
  store.apply({ topic: 'replay', value: REPLAY });
  publish(store);
  publish(store, RUNNING);
  expect(store.current).toBeNull();
});
