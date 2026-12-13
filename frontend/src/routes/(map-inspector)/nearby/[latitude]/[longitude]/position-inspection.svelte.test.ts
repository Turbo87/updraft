import type { PositionInspection, UpdraftClient } from '#lib/client/index.js';
import type { Instruments } from '#lib/protocol/generated/Instruments.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';

import { flushSync } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { FakeClient } from '#lib/client/fake.js';
import { EMPTY_DERIVED_INSTRUMENTS, EMPTY_INSTRUMENTS } from '#lib/stores/instruments.svelte.js';
import { PositionInspector } from './position-inspection.svelte';

let dispose: (() => void) | undefined;
afterEach(() => {
  dispose?.();
  dispose = undefined;
  vi.restoreAllMocks();
});

const POSITION_A: LatLon = { latitudeDegrees: 50, longitudeDegrees: 6 };
const POSITION_B: LatLon = { latitudeDegrees: 51, longitudeDegrees: 7 };

function instruments(latitudeDegrees: number, altitudeMslMeters: number): Instruments {
  return {
    ...EMPTY_INSTRUMENTS,
    gps: {
      position: { latitudeDegrees, longitudeDegrees: 6 },
      altitudeMeters: null,
      groundSpeedMetersPerSecond: null,
      trackDegrees: null,
      turnRateDegreesPerSecond: null,
      fixTime: null,
      stale: false,
    },
    derived: {
      ...EMPTY_DERIVED_INSTRUMENTS,
      altitude: { altitudeMslMeters, stale: false },
    },
  };
}

function inspection(terrainElevationMeters: number): PositionInspection {
  return { terrainElevationMeters, glide: null };
}

/** Holds each request open until the test resolves or rejects it. */
function setup(position: LatLon | null = POSITION_A) {
  let client = new FakeClient();
  let requests: {
    position: LatLon;
    resolve: (value: PositionInspection) => void;
    reject: (error: unknown) => void;
  }[] = [];
  vi.spyOn(client as UpdraftClient, 'inspectPosition').mockImplementation(
    (position) => new Promise((resolve, reject) => requests.push({ position, resolve, reject })),
  );
  let inputs = $state({ position, instruments: instruments(49, 1000) });
  let inspector!: PositionInspector;
  dispose = $effect.root(() => {
    inspector = new PositionInspector({
      client,
      position: () => inputs.position,
      instruments: () => inputs.instruments,
    });
  });
  flushSync();
  return { requests, inputs, inspector };
}

/** Waits until the pending promise callbacks ran. */
async function settle() {
  await new Promise((resolve) => setTimeout(resolve));
}

describe('PositionInspector', () => {
  it('inspects the selected position', async () => {
    let { requests, inspector } = setup();

    expect(requests.map((request) => request.position)).toEqual([POSITION_A]);
    expect(inspector.current).toBeUndefined();

    requests[0].resolve(inspection(642));
    await settle();
    expect(inspector.current).toEqual(inspection(642));
  });

  it('does not inspect without a position', () => {
    let { requests, inspector } = setup(null);

    expect(requests).toEqual([]);
    expect(inspector.current).toBeUndefined();
  });

  it('inspects again when the ownship position or altitude changes', async () => {
    let { requests, inputs } = setup();
    requests[0].resolve(inspection(642));
    await settle();

    inputs.instruments = instruments(49.1, 1000);
    flushSync();
    await settle();
    expect(requests).toHaveLength(2);
    requests[1].resolve(inspection(642));
    await settle();

    inputs.instruments = instruments(49.1, 990);
    flushSync();
    await settle();
    expect(requests).toHaveLength(3);
    requests[2].resolve(inspection(642));
    await settle();

    inputs.instruments = {
      ...instruments(49.1, 990),
      trueAirspeed: { metersPerSecond: 30, stale: false },
    };
    flushSync();
    await settle();
    expect(requests).toHaveLength(3);
  });

  it('sends one request after a running request for all changes during it', async () => {
    let { requests, inputs, inspector } = setup();

    inputs.instruments = instruments(49.1, 1000);
    flushSync();
    inputs.instruments = instruments(49.2, 1000);
    flushSync();
    await settle();
    expect(requests).toHaveLength(1);

    requests[0].resolve(inspection(642));
    await settle();
    expect(inspector.current).toEqual(inspection(642));
    expect(requests).toHaveLength(2);

    requests[1].resolve(inspection(643));
    await settle();
    expect(inspector.current).toEqual(inspection(643));
    expect(requests).toHaveLength(2);
  });

  it('forgets the values of the previous position', async () => {
    let { requests, inputs, inspector } = setup();
    requests[0].resolve(inspection(642));
    await settle();

    inputs.position = POSITION_B;
    flushSync();
    expect(inspector.current).toBeUndefined();
    expect(requests.map((request) => request.position)).toEqual([POSITION_A, POSITION_B]);

    requests[1].resolve(inspection(300));
    await settle();
    expect(inspector.current).toEqual(inspection(300));
  });

  it('ignores a response for the previous position', async () => {
    let { requests, inputs, inspector } = setup();

    inputs.position = POSITION_B;
    flushSync();
    requests[0].resolve(inspection(642));
    await settle();
    expect(inspector.current).toBeUndefined();

    requests[1].resolve(inspection(300));
    await settle();
    expect(inspector.current).toEqual(inspection(300));
  });

  it('has no values after a failed first request and keeps values after a later failure', async () => {
    let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    let { requests, inputs, inspector } = setup();
    let error = new Error('driver stopped');

    requests[0].reject(error);
    await settle();
    expect(inspector.current).toEqual({ terrainElevationMeters: null, glide: null });
    expect(warn).toHaveBeenCalledExactlyOnceWith('Failed to inspect the selected position', error);

    inputs.instruments = instruments(49.1, 1000);
    flushSync();
    await settle();
    requests[1].resolve(inspection(642));
    await settle();
    inputs.instruments = instruments(49.2, 1000);
    flushSync();
    await settle();
    requests[2].reject(error);
    await settle();
    expect(inspector.current).toEqual(inspection(642));
    expect(warn).toHaveBeenCalledTimes(2);
  });
});
