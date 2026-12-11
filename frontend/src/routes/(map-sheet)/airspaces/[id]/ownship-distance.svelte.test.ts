import type { AirspaceDistance, UpdraftClient } from '#lib/client/index.js';
import type { Instruments } from '#lib/protocol/generated/Instruments.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { flushSync } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { FakeClient } from '#lib/client/fake.js';
import { EMPTY_INSTRUMENTS } from '#lib/stores/instruments.svelte.js';
import { OwnshipDistance } from './ownship-distance.svelte';

let dispose: (() => void) | undefined;
afterEach(() => {
  dispose?.();
  dispose = undefined;
  vi.restoreAllMocks();
});

function instruments(latitudeDegrees: number, stale = false): Instruments {
  return {
    ...EMPTY_INSTRUMENTS,
    gps: {
      position: { latitudeDegrees, longitudeDegrees: 6 },
      altitudeMeters: null,
      groundSpeedMetersPerSecond: null,
      trackDegrees: null,
      turnRateDegreesPerSecond: null,
      fixTime: null,
      stale,
    },
  };
}

function outside(distanceMeters: number): AirspaceDistance {
  return { inside: false, distanceMeters };
}

/** Holds each request open until the test resolves or rejects it. */
function setup(initial: Instruments = instruments(50)) {
  let client = new FakeClient();
  let requests: {
    id: string;
    position: LatLon;
    resolve: (value: AirspaceDistance | null) => void;
    reject: (error: unknown) => void;
  }[] = [];
  vi.spyOn(client as UpdraftClient, 'airspaceDistance').mockImplementation(
    (id, position) =>
      new Promise((resolve, reject) => requests.push({ id, position, resolve, reject })),
  );
  let inputs = $state<{ id: string | null; instruments: Instruments }>({
    id: '1:0:0',
    instruments: initial,
  });
  let distance!: OwnshipDistance;
  dispose = $effect.root(() => {
    distance = new OwnshipDistance({
      client,
      id: () => inputs.id,
      instruments: () => inputs.instruments,
    });
  });
  flushSync();
  return { requests, inputs, distance };
}

/** Waits until the pending promise callbacks ran. */
async function settle() {
  await new Promise((resolve) => setTimeout(resolve));
}

/** Changes the instruments and waits for the resulting request. */
async function update(inputs: { instruments: Instruments }, value: Instruments) {
  inputs.instruments = value;
  flushSync();
  await settle();
}

describe('OwnshipDistance', () => {
  it('measures the distance from the GPS position to the airspace', async () => {
    let { requests, distance } = setup();

    expect(requests.map(({ id, position }) => [id, position])).toEqual([
      ['1:0:0', { latitudeDegrees: 50, longitudeDegrees: 6 }],
    ]);
    expect(distance.current).toBeNull();

    requests[0].resolve(outside(3210));
    await settle();
    expect(distance.current).toEqual({ meters: 3210, stale: false });
  });

  it('has a distance of 0 inside the airspace', async () => {
    let { requests, distance } = setup();

    requests[0].resolve({ inside: true, distanceMeters: 800 });
    await settle();
    expect(distance.current).toEqual({ meters: 0, stale: false });
  });

  it('has no distance without a GPS position', async () => {
    let { requests, inputs, distance } = setup(EMPTY_INSTRUMENTS);
    expect(requests).toEqual([]);
    expect(distance.current).toBeNull();

    await update(inputs, instruments(50));
    requests[0].resolve(outside(3210));
    await settle();
    expect(distance.current).toEqual({ meters: 3210, stale: false });

    await update(inputs, EMPTY_INSTRUMENTS);
    expect(distance.current).toBeNull();
    expect(requests).toHaveLength(1);
  });

  it('has no distance without an airspace ID', async () => {
    let { requests, inputs, distance } = setup();
    requests[0].resolve(outside(3210));
    await settle();

    inputs.id = null;
    flushSync();
    await update(inputs, instruments(50.1));
    expect(distance.current).toBeNull();
    expect(requests).toHaveLength(1);
  });

  it('has no distance for an airspace that the backend does not find', async () => {
    let { requests, distance } = setup();

    requests[0].resolve(null);
    await settle();
    expect(distance.current).toBeNull();
  });

  it('marks the distance stale while the GPS position is stale', async () => {
    let { requests, inputs, distance } = setup();
    requests[0].resolve(outside(3210));
    await settle();

    await update(inputs, instruments(50, true));
    expect(distance.current).toEqual({ meters: 3210, stale: true });
    expect(requests).toHaveLength(1);
  });

  it('measures again when the GPS position changes', async () => {
    let { requests, inputs, distance } = setup();
    requests[0].resolve(outside(3210));
    await settle();

    await update(inputs, instruments(50.1));
    expect(requests.map(({ position }) => position.latitudeDegrees)).toEqual([50, 50.1]);
    expect(distance.current).toEqual({ meters: 3210, stale: false });

    requests[1].resolve(outside(2100));
    await settle();
    expect(distance.current).toEqual({ meters: 2100, stale: false });
  });

  it('sends one request after a running request for all changes during it', async () => {
    let { requests, inputs, distance } = setup();

    await update(inputs, instruments(50.1));
    await update(inputs, instruments(50.2));
    expect(requests).toHaveLength(1);

    requests[0].resolve(outside(3210));
    await settle();
    expect(requests.map(({ position }) => position.latitudeDegrees)).toEqual([50, 50.2]);

    requests[1].resolve(outside(1000));
    await settle();
    expect(distance.current).toEqual({ meters: 1000, stale: false });
    expect(requests).toHaveLength(2);
  });

  it('forgets the distance of the previous airspace', async () => {
    let { requests, inputs, distance } = setup();
    requests[0].resolve(outside(3210));
    await settle();

    inputs.id = '1:0:1';
    flushSync();
    expect(distance.current).toBeNull();
    expect(requests.map(({ id }) => id)).toEqual(['1:0:0', '1:0:1']);
  });

  it('ignores a response for the previous airspace', async () => {
    let { requests, inputs, distance } = setup();

    inputs.id = '1:0:1';
    flushSync();
    requests[0].resolve(outside(3210));
    await settle();
    expect(distance.current).toBeNull();

    requests[1].resolve(outside(500));
    await settle();
    expect(distance.current).toEqual({ meters: 500, stale: false });
  });

  it('has no distance after a failed request', async () => {
    let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    let { requests, inputs, distance } = setup();
    requests[0].resolve(outside(3210));
    await settle();

    await update(inputs, instruments(50.1));
    let error = new Error('driver stopped');
    requests[1].reject(error);
    await settle();
    expect(distance.current).toBeNull();
    expect(warn).toHaveBeenCalledExactlyOnceWith('Failed to measure the airspace distance', error);
  });
});
