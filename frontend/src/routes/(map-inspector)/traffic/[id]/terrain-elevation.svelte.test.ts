import type { PositionInspection, UpdraftClient } from '#lib/client/index.js';
import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';

import { flushSync } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

import { FakeClient } from '#lib/client/fake.js';
import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import { TerrainElevation } from './terrain-elevation.svelte';

let dispose: (() => void) | undefined;

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['performance', 'setInterval', 'clearInterval'] });
});

afterEach(() => {
  dispose?.();
  dispose = undefined;
  vi.useRealTimers();
  vi.restoreAllMocks();
});

function targetAt(latitudeDegrees: number): PublishedTrafficTarget {
  return trafficTarget('ABC123', { position: { latitudeDegrees, longitudeDegrees: 6 } });
}

/** Holds each request open until the test resolves or rejects it. */
function setup(target?: PublishedTrafficTarget) {
  let client = new FakeClient();
  let latitudes: number[] = [];
  let responses: PromiseWithResolvers<PositionInspection>[] = [];
  vi.spyOn(client as UpdraftClient, 'inspectPosition').mockImplementation((position) => {
    let response = Promise.withResolvers<PositionInspection>();
    latitudes.push(position.latitudeDegrees);
    responses.push(response);
    return response.promise;
  });
  let traffic = new TrafficStore();
  let inputs = $state.raw({ target });
  let terrain!: TerrainElevation;
  dispose = $effect.root(() => {
    terrain = new TerrainElevation({
      client: () => client,
      traffic: () => traffic,
      target: () => inputs.target,
    });
  });
  flushSync();
  return {
    latitudes,
    traffic,
    terrain,
    move(latitudeDegrees: number) {
      let target = targetAt(latitudeDegrees);
      traffic.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
      inputs = { target };
      flushSync();
    },
    async respond(terrainElevationMeters: number | null) {
      responses.at(-1)!.resolve({ terrainElevationMeters, glide: null });
      await settle();
    },
    async fail(error: Error) {
      responses.at(-1)!.reject(error);
      await settle();
    },
  };
}

/** Waits until the pending promise callbacks ran. */
async function settle() {
  await new Promise((resolve) => setTimeout(resolve));
}

it('finds the terrain below the target', async () => {
  let { latitudes, terrain, respond, move } = setup();
  expect(latitudes).toEqual([]);
  expect(terrain.meters).toBeNull();

  move(50);
  expect(latitudes).toEqual([50]);
  expect(terrain.meters).toBeNull();
  await respond(642);
  expect(terrain.meters).toBe(642);
});

it('asks again after 10 seconds, only for a new position', async () => {
  let { latitudes, terrain, respond, move } = setup(targetAt(50));
  await respond(642);

  vi.advanceTimersByTime(9_000);
  move(51);
  expect(latitudes).toEqual([50]);

  // The target sends no report anymore, but the terrain must belong to its last position.
  vi.advanceTimersByTime(1_000);
  expect(latitudes).toEqual([50, 51]);
  expect(terrain.meters).toBe(642);
  await respond(null);
  expect(terrain.meters).toBeNull();

  vi.advanceTimersByTime(60_000);
  expect(latitudes).toEqual([50, 51]);
});

it('waits for the response before it asks again', async () => {
  let { latitudes, respond, move } = setup(targetAt(50));

  vi.advanceTimersByTime(20_000);
  move(51);
  expect(latitudes).toEqual([50]);

  await respond(642);
  vi.advanceTimersByTime(1_000);
  expect(latitudes).toEqual([50, 51]);
});

it('counts the 10 seconds on the clock of a replay', async () => {
  let { latitudes, traffic, respond, move } = setup();
  let clock = (seconds: number) =>
    traffic.apply({
      topic: 'replay',
      value: {
        fileName: 'Flight.igc',
        unixMilliseconds: 1_783_168_772_000 + seconds * 1000,
        seek: null,
        playback: 'playing',
        speed: 50,
      },
    });
  clock(100);
  move(50);
  await respond(642);

  clock(109);
  move(51);
  expect(latitudes).toEqual([50]);
  clock(110);
  move(52);
  expect(latitudes).toEqual([50, 52]);
  await respond(642);

  // A seek back sets an earlier clock.
  clock(10);
  move(53);
  expect(latitudes).toEqual([50, 52, 53]);
});

it('does not ask for the position of a target from before a seek', async () => {
  let { latitudes, traffic, respond, move } = setup();
  move(50);
  await respond(642);
  vi.advanceTimersByTime(1_000);
  move(51);

  traffic.clearHistory();
  vi.advanceTimersByTime(20_000);
  expect(latitudes).toEqual([50]);

  // The next report must not wait for 10 seconds.
  move(52);
  expect(latitudes).toEqual([50, 52]);
});

it('has no elevation after a failure and asks again', async () => {
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
  let error = new Error('driver stopped');
  let { latitudes, terrain, respond, fail, move } = setup(targetAt(50));
  await respond(642);

  vi.advanceTimersByTime(10_000);
  move(51);
  await fail(error);
  expect(terrain.meters).toBeNull();
  expect(warn).toHaveBeenCalledExactlyOnceWith('Failed to find the terrain below traffic', error);

  vi.advanceTimersByTime(10_000);
  move(52);
  expect(latitudes).toEqual([50, 51, 52]);
});

it('ignores a failure after its end', async () => {
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
  let { fail } = setup(targetAt(50));

  dispose!();
  await fail(new Error('driver stopped'));
  expect(warn).not.toHaveBeenCalled();
});
