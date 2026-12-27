import type {
  StoredFlightTrack,
  UpdraftClient,
  WeglideFlightTrack,
  WeglideGlider,
} from '#lib/client/index.js';
import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { RadioId } from '#lib/protocol/generated/RadioId.js';

import { flushSync } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';

import { FakeClient } from '#lib/client/fake.js';
import { TrafficStore } from '#lib/stores/traffic.svelte.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import {
  weglideFlight,
  weglideFlightTrack,
  weglideGlider,
  weglidePilot,
  weglideTrackPoint,
} from '#lib/weglide.fixture.js';
import { WeglideData } from './weglide-data.svelte';

let dispose: (() => void) | undefined;

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval', 'performance'] });
});

afterEach(() => {
  dispose?.();
  dispose = undefined;
  vi.useRealTimers();
  vi.restoreAllMocks();
});

function positionAt(latitudeDegrees: number): LatLon {
  return { latitudeDegrees, longitudeDegrees: 6 };
}

/** Holds each request open until the test resolves or rejects it. */
function setup(
  start: { radioId?: RadioId | null; position?: LatLon } = { position: positionAt(50) },
  storedTrack: StoredFlightTrack | null = null,
) {
  let client: UpdraftClient = new FakeClient();
  let requests: [RadioId, number][] = [];
  let responses: PromiseWithResolvers<WeglideGlider | null>[] = [];
  vi.spyOn(client, 'loadWeglideGlider').mockImplementation((radioId, { latitudeDegrees }) => {
    let response = Promise.withResolvers<WeglideGlider | null>();
    requests.push([radioId, latitudeDegrees]);
    responses.push(response);
    return response.promise;
  });
  let loadPicture = vi.spyOn(client, 'loadWeglidePicture');
  let loadTrack = vi.spyOn(client, 'loadWeglideFlightTrack');
  let loadStoredTrack = vi.spyOn(client, 'storedWeglideFlightTrack');
  loadStoredTrack.mockResolvedValue(storedTrack);
  let traffic = new TrafficStore();
  type State = { radioId: RadioId | null; position: LatLon | undefined };
  let inputs = $state.raw<State>({ radioId: 'DD1234', position: undefined, ...start });
  let data!: WeglideData;
  dispose = $effect.root(() => {
    data = new WeglideData({
      client: () => client,
      traffic: () => traffic,
      radioId: () => inputs.radioId,
      position: () => inputs.position,
    });
  });
  flushSync();
  return {
    requests,
    data,
    loadPicture,
    loadTrack,
    loadStoredTrack,
    traffic,
    change(changes: Partial<State>) {
      inputs = { ...inputs, ...changes };
      flushSync();
    },
    /** Answers the request with this index, or the last one. */
    async respond(glider: WeglideGlider | null, index = responses.length - 1) {
      responses[index]!.resolve(glider);
      await settle();
    },
    async fail() {
      responses.at(-1)!.reject('Could not load the glider from WeGlide');
      await settle();
    },
  };
}

/** Waits until the pending promise callbacks ran. */
async function settle() {
  await new Promise((resolve) => setTimeout(resolve));
}

it('loads the glider and then its picture', async () => {
  let { data, requests, respond } = setup();
  expect(requests).toEqual([['DD1234', 50]]);
  expect(data).toMatchObject({ loading: true, glider: null, picture: null });

  let glider = weglideGlider();
  await respond(glider);
  expect(data).toMatchObject({ loading: false, glider, picture: glider.pilot!.picture });
});

it('refreshes each minute with the last position and keeps the picture', async () => {
  let { data, requests, loadPicture, respond, change } = setup();
  await respond(weglideGlider());

  change({ position: positionAt(51) });
  vi.advanceTimersByTime(59_000);
  expect(requests).toEqual([['DD1234', 50]]);
  vi.advanceTimersByTime(1_000);
  expect(requests).toEqual([
    ['DD1234', 50],
    ['DD1234', 51],
  ]);
  expect(data.loading).toBe(false);

  await respond(weglideGlider({ flight: weglideFlight({ distanceMeters: 300_000 }) }));
  expect(data.glider?.flight?.distanceMeters).toBe(300_000);
  expect(loadPicture).toHaveBeenCalledOnce();
});

it('has no glider after an answer without data and after a failure', async () => {
  let { data, respond, fail } = setup();
  await respond(null);
  expect(data).toMatchObject({ loading: false, glider: null });

  vi.advanceTimersByTime(60_000);
  await fail();
  expect(data).toMatchObject({ loading: false, glider: null });
});

it('keeps the glider when a refresh gives no data', async () => {
  let { data, respond, fail } = setup();
  let glider = weglideGlider();
  await respond(glider);

  vi.advanceTimersByTime(60_000);
  await respond(null);
  expect(data.glider).toEqual(glider);

  vi.advanceTimersByTime(60_000);
  await fail();
  expect(data.glider).toEqual(glider);
});

it('tries to load the picture again after a failure', async () => {
  let { data, loadPicture, respond } = setup();
  loadPicture.mockRejectedValueOnce('Could not load the profile picture from WeGlide');
  let glider = weglideGlider();
  await respond(glider);
  expect(data).toMatchObject({ glider, picture: null });

  vi.advanceTimersByTime(60_000);
  await respond(glider);
  expect(data.picture).toBe(glider.pilot!.picture);
});

it('does not show the picture of the previous pilot', async () => {
  let { data, respond } = setup();
  await respond(weglideGlider());

  vi.advanceTimersByTime(60_000);
  await respond(weglideGlider({ pilot: weglidePilot({ name: 'Jane Doe', picture: null }) }));
  expect(data.picture).toBeNull();
});

it('loads no picture for a pilot without one', async () => {
  let { data, loadPicture, respond } = setup();
  await respond(weglideGlider({ pilot: weglidePilot({ picture: null }) }));

  expect(data.picture).toBeNull();
  expect(loadPicture).not.toHaveBeenCalled();
});

it('waits for the first position of the target', () => {
  let { data, requests, change } = setup({});
  expect(requests).toEqual([]);
  expect(data.loading).toBe(true);

  change({ position: positionAt(50) });
  expect(requests).toEqual([['DD1234', 50]]);
});

it('forgets the data of the previous target and ignores its late answer', async () => {
  let { data, requests, respond, change } = setup();
  await respond(weglideGlider());
  vi.advanceTimersByTime(60_000);

  change({ radioId: 'DD5678' });
  expect(data).toMatchObject({ loading: true, glider: null, picture: null });
  expect(requests.at(-1)).toEqual(['DD5678', 50]);

  await respond(weglideGlider(), 1);
  expect(data).toMatchObject({ loading: true, glider: null, picture: null });
});

it('sends no request without a radio ID and stops when it goes away', async () => {
  let { data, requests, respond, change } = setup({ radioId: null, position: positionAt(50) });
  vi.advanceTimersByTime(60_000);
  expect(requests).toEqual([]);
  expect(data.loading).toBe(false);

  change({ radioId: 'DD1234' });
  await respond(weglideGlider());
  change({ radioId: null });
  vi.advanceTimersByTime(60_000);
  expect(data).toMatchObject({ loading: false, glider: null, picture: null });
  expect(requests).toHaveLength(1);
});

it('stops when the details close', async () => {
  let { requests, respond } = setup();
  await respond(weglideGlider());

  dispose!();
  vi.advanceTimersByTime(60_000);
  expect(requests).toHaveLength(1);
});

/** Reports a position of a target now, on the clock of the core. */
function report(traffic: TrafficStore, id: string, positionTimeMilliseconds: number) {
  let target = trafficTarget(id, { positionTimeMilliseconds });
  let value = { upserts: [target], removed: [] };
  traffic.apply({ topic: 'traffic', value: { type: 'delta', value } });
}

it('loads the flight track and continues it with the reports of the target', async () => {
  let { data, loadTrack, traffic, respond, change } = setup({});
  loadTrack.mockResolvedValue(weglideFlightTrack());
  // The recorded positions end 60 seconds before this report.
  report(traffic, 'DD1234', 5_000_000);
  change({ position: positionAt(50) });
  await respond(weglideGlider());
  expect(loadTrack).toHaveBeenCalledExactlyOnceWith('DD1234');
  let track = data.flightTrack!;
  let kinds = () => track.liveLines.features.map(({ properties }) => properties.kind);
  expect(kinds()).toEqual(['gap']);

  report(traffic, 'DD5678', 5_001_000);
  expect(kinds()).toEqual(['gap']);
  report(traffic, 'DD1234', 5_002_000);
  expect(kinds()).toEqual(['gap', 'line']);

  vi.advanceTimersByTime(60_000);
  await respond(weglideGlider());
  expect(data.flightTrack).toBe(track);
  expect(loadTrack).toHaveBeenCalledOnce();

  dispose!();
  report(traffic, 'DD1234', 5_100_000);
  expect(kinds()).toEqual(['gap', 'line']);
});

it('tries to load the flight track again each minute', async () => {
  let { data, loadTrack, respond } = setup();
  loadTrack.mockRejectedValueOnce('Could not load the flight track from WeGlide');
  await respond(null);
  expect(data.flightTrack).toBeNull();

  vi.advanceTimersByTime(60_000);
  await settle();
  expect(data.flightTrack).toBeNull();

  loadTrack.mockResolvedValue(weglideFlightTrack());
  vi.advanceTimersByTime(60_000);
  await settle();
  expect(data.flightTrack).not.toBeNull();
});

/** Returns the number of positions in the track. */
function trackLength(data: WeglideData): number {
  return data.flightTrack!.coordinates.length;
}

const LONGER_TRACK = weglideFlightTrack({
  parts: [[weglideTrackPoint(0), weglideTrackPoint(50, 1200), weglideTrackPoint(100, 1200)]],
});

it('loads an open flight track again when the answer is 5 minutes old', async () => {
  let { data, loadTrack, respond } = setup();
  await settle();
  let first = Promise.withResolvers<WeglideFlightTrack | null>();
  loadTrack.mockReturnValueOnce(first.promise);
  vi.advanceTimersByTime(60_000);
  vi.advanceTimersByTime(1_000);
  first.resolve(weglideFlightTrack());
  await respond(weglideGlider());
  loadTrack.mockClear();
  let track = data.flightTrack!;
  let response = Promise.withResolvers<WeglideFlightTrack | null>();
  loadTrack.mockReturnValue(response.promise);

  // The answer is one second younger than the request, so the fifth check is too early.
  vi.advanceTimersByTime(5 * 60_000 - 1_000);
  expect(loadTrack).not.toHaveBeenCalled();
  vi.advanceTimersByTime(60_000);
  expect(loadTrack).toHaveBeenCalledExactlyOnceWith('DD1234');
  // The old track stays until the new one arrives.
  expect(trackLength(data)).toBe(2);

  response.resolve(LONGER_TRACK);
  await settle();
  // Another object would make the map draw all layers again.
  expect(data.flightTrack).toBe(track);
  expect(trackLength(data)).toBe(3);

  loadTrack.mockClear();
  vi.advanceTimersByTime(4 * 60_000);
  expect(loadTrack).not.toHaveBeenCalled();
});

it('gives the current time on the clock of the core to each flight track', async () => {
  let { data, loadTrack, traffic, respond } = setup();
  loadTrack.mockResolvedValue(weglideFlightTrack());
  report(traffic, 'DD1234', 5_000_000);
  vi.advanceTimersByTime(60_000);
  await respond(weglideGlider());
  let start = () => data.flightTrack!.recordedAltitudes[0]![0]!.milliseconds;
  expect(start()).toBe(5_060_000 - 160_000);

  loadTrack.mockResolvedValue(weglideFlightTrack({ serverUnixMilliseconds: 400_000 }));
  vi.advanceTimersByTime(5 * 60_000);
  await settle();
  expect(start()).toBe(5_360_000 - 400_000);
});

it('loads the flight track of the next target at once', async () => {
  let { data, loadTrack, respond, change } = setup();
  loadTrack.mockResolvedValue(weglideFlightTrack());
  vi.advanceTimersByTime(60_000);
  await respond(weglideGlider());
  expect(data.flightTrack).not.toBeNull();

  change({ radioId: 'DD5678' });
  await respond(weglideGlider());
  expect(loadTrack).toHaveBeenLastCalledWith('DD5678');
  expect(data.flightTrack).not.toBeNull();
});

it('keeps the flight track and asks again after a minute when a reload fails', async () => {
  let { data, loadTrack, respond } = setup();
  loadTrack.mockResolvedValue(weglideFlightTrack());
  vi.advanceTimersByTime(60_000);
  await respond(weglideGlider());

  loadTrack.mockRejectedValueOnce('Could not load the flight track from WeGlide');
  vi.advanceTimersByTime(5 * 60_000);
  await settle();
  expect(trackLength(data)).toBe(2);

  loadTrack.mockResolvedValue(LONGER_TRACK);
  vi.advanceTimersByTime(60_000);
  await settle();
  expect(trackLength(data)).toBe(3);
});

it('removes the flight track and asks again after a minute when WeGlide has no positions', async () => {
  let { data, loadTrack, respond } = setup();
  loadTrack.mockResolvedValue(weglideFlightTrack());
  vi.advanceTimersByTime(60_000);
  await respond(weglideGlider());

  loadTrack.mockResolvedValueOnce(null);
  vi.advanceTimersByTime(5 * 60_000);
  await settle();
  expect(data.flightTrack).toBeNull();

  vi.advanceTimersByTime(60_000);
  await settle();
  expect(data.flightTrack).not.toBeNull();
});

it('has no flight track for a glider that did not take off', async () => {
  let { data, loadTrack, respond } = setup();
  loadTrack.mockResolvedValue(weglideFlightTrack());
  await respond(weglideGlider({ flight: null }));
  vi.advanceTimersByTime(60_000);
  await settle();
  expect(data.flightTrack).toBeNull();

  await respond(weglideGlider());
  expect(data.flightTrack).not.toBeNull();
});

it('waits with the flight track until it knows whether the glider took off', async () => {
  let { data, loadTrack, respond, change } = setup({});
  loadTrack.mockResolvedValue(weglideFlightTrack());
  change({ position: positionAt(50) });
  await settle();
  expect(data.flightTrack).toBeNull();

  // WeGlide does not find each glider in the area.
  await respond(null);
  expect(data.flightTrack).not.toBeNull();
});

it('ignores a late flight track of the previous target', async () => {
  let { data, loadTrack, respond, change } = setup();
  let late = Promise.withResolvers<WeglideFlightTrack | null>();
  loadTrack.mockReturnValueOnce(late.promise);
  vi.advanceTimersByTime(60_000);

  change({ radioId: 'DD5678' });
  late.resolve(weglideFlightTrack());
  await respond(null);
  expect(data.flightTrack).toBeNull();
});

it('shows a stored flight track at once and replaces it with a new one', async () => {
  let stored = { ageMilliseconds: 5 * 60_000, track: weglideFlightTrack() };
  let { data, loadTrack, respond } = setup(undefined, stored);
  let response = Promise.withResolvers<WeglideFlightTrack | null>();
  loadTrack.mockReturnValue(response.promise);
  await settle();
  // The first answer about the takeoff is still missing.
  expect(data.loading).toBe(true);
  let track = data.flightTrack!;
  expect(trackLength(data)).toBe(2);
  expect(loadTrack).toHaveBeenCalledExactlyOnceWith('DD1234');

  response.resolve(LONGER_TRACK);
  await settle();
  expect(data.flightTrack).toBe(track);
  expect(trackLength(data)).toBe(3);
  await respond(weglideGlider());
  expect(data.flightTrack).toBe(track);
});

it('loads no flight track while the stored one is younger than 5 minutes', async () => {
  let stored = { ageMilliseconds: 3 * 60_000 + 1, track: weglideFlightTrack() };
  let { data, loadTrack } = setup(undefined, stored);
  await settle();
  expect(data.flightTrack).not.toBeNull();
  vi.advanceTimersByTime(60_000);
  expect(loadTrack).not.toHaveBeenCalled();

  vi.advanceTimersByTime(60_000);
  expect(loadTrack).toHaveBeenCalledExactlyOnceWith('DD1234');
});

it('loads a flight track again when the stored one is from the future', async () => {
  let stored = { ageMilliseconds: -1, track: weglideFlightTrack() };
  let { data, loadTrack } = setup(undefined, stored);
  loadTrack.mockResolvedValue(LONGER_TRACK);
  await settle();
  expect(loadTrack).toHaveBeenCalledExactlyOnceWith('DD1234');
  expect(trackLength(data)).toBe(3);
});

it('keeps an old stored flight track when the request fails', async () => {
  let stored = { ageMilliseconds: 60 * 60_000, track: weglideFlightTrack() };
  let { data, loadTrack, respond } = setup(undefined, stored);
  loadTrack.mockRejectedValue('No network');
  await respond(null);
  expect(loadTrack).toHaveBeenCalledOnce();
  expect(data.flightTrack).not.toBeNull();
});

it('hides a stored flight track when the glider did not take off', async () => {
  let stored = { ageMilliseconds: 0, track: weglideFlightTrack() };
  let { data, respond } = setup(undefined, stored);
  await settle();
  expect(data.flightTrack).not.toBeNull();

  await respond(weglideGlider({ flight: null }));
  expect(data.flightTrack).toBeNull();
});

it('loads the flight track when the stored one is not available', async () => {
  let { loadTrack, loadStoredTrack, change } = setup({});
  loadStoredTrack.mockRejectedValue('Not available in a replay');
  change({ position: positionAt(50) });
  await settle();
  expect(loadTrack).toHaveBeenCalledExactlyOnceWith('DD1234');
});

it('forgets the stored flight track of the previous target', async () => {
  let stored = { ageMilliseconds: 0, track: weglideFlightTrack() };
  let { data, loadTrack, loadStoredTrack, change } = setup(undefined, stored);
  await settle();
  let late = Promise.withResolvers<StoredFlightTrack | null>();
  loadStoredTrack.mockReturnValueOnce(late.promise);
  change({ radioId: 'DD5678' });
  expect(loadStoredTrack).toHaveBeenLastCalledWith('DD5678');
  expect(data.flightTrack).toBeNull();

  loadStoredTrack.mockResolvedValue(null);
  loadTrack.mockResolvedValue(weglideFlightTrack());
  change({ radioId: 'DD9ABC' });
  late.resolve(stored);
  await settle();
  // The new track of this target waits for the answer about the takeoff.
  expect(loadTrack).toHaveBeenCalledExactlyOnceWith('DD9ABC');
  expect(data.flightTrack).toBeNull();
});

it('does not notify the readers of the flight track when the glider refreshes', async () => {
  let { data, loadTrack, respond } = setup();
  loadTrack.mockResolvedValue(weglideFlightTrack());
  vi.advanceTimersByTime(60_000);
  await respond(weglideGlider());
  let read = vi.fn();
  let stop = $effect.root(() => {
    $effect(() => read(data.flightTrack));
  });
  flushSync();

  vi.advanceTimersByTime(60_000);
  await respond(weglideGlider());
  flushSync();
  expect(read).toHaveBeenCalledOnce();
  stop();
});
