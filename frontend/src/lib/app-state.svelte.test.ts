import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';
import type { TrailSample } from '#lib/protocol/generated/TrailSample.js';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { localTime, publishedTaskFixture } from '#lib/task/task.fixture.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import { AppState } from './app-state.svelte';
import { FakeClient } from './client/fake';

const REPLAY: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: 0,
  seek: null,
  playback: 'playing',
  speed: 1,
};
const REPLAY_MODE: Topic = { topic: 'replay', value: REPLAY };
const NORMAL_MODE: Topic = { topic: 'replay', value: null };

let disconnect: (() => void) | undefined;

afterEach(() => {
  disconnect?.();
  disconnect = undefined;
  vi.restoreAllMocks();
});

function setup() {
  let client = new FakeClient();
  let state = new AppState(client);
  let showFlightView = vi.fn<() => void>();
  function connect() {
    disconnect = state.connect(showFlightView);
  }
  return { client, state, showFlightView, connect };
}

function trailSample(seconds: number): TrailSample {
  return {
    unixMilliseconds: seconds * 1000,
    position: { latitudeDegrees: 50 + seconds / 1000, longitudeDegrees: 6 },
    altitudeMslMeters: null,
    altitudeAglMeters: null,
    varioMetersPerSecond: null,
    verticalSpeedMetersPerSecond: null,
    nettoMetersPerSecond: null,
    relativeVarioMetersPerSecond: null,
    estimatedNettoMetersPerSecond: null,
    estimatedRelativeVarioMetersPerSecond: null,
  };
}

/** The recording start is the same in each call, also for different modes. */
function trail(seconds: number): Topic {
  return {
    topic: 'trail',
    value: {
      recordingStart: 0,
      sample: trailSample(seconds),
      maxAltitudeMslMeters: null,
      maxAltitudeAglMeters: null,
    },
  };
}

function trailLines(state: AppState): number {
  return state.trail.segments.featureCollection().features.length;
}

describe('a change of the mode', () => {
  it('keeps the page and the camera for the first mode', () => {
    let { client, state, showFlightView, connect } = setup();
    client.emit(REPLAY_MODE);
    state.mapState.followMode = false;

    connect();

    expect(state.modeNumber).toBe(1);
    expect(state.replay.current).toEqual(REPLAY);
    expect(state.mapState.followMode).toBe(false);
    expect(showFlightView).not.toHaveBeenCalled();
  });

  it('shows a new replay in the Flight View and follows its glider', async () => {
    let { client, state, showFlightView, connect } = setup();
    connect();
    state.mapState.followMode = false;
    showFlightView.mockImplementation(() => {
      expect(state.replay.current).toEqual(REPLAY);
      expect(state.mapState.followMode).toBe(true);
    });

    client.emitMode([REPLAY_MODE]);

    expect(showFlightView).toHaveBeenCalledOnce();
    expect(state.modeNumber).toBe(2);
    await vi.waitFor(() => expect(state.replay.profile).toEqual(client.replayProfile));
  });

  it('keeps the page when normal mode returns', () => {
    let { client, state, showFlightView, connect } = setup();
    connect();
    client.emitMode([REPLAY_MODE]);
    showFlightView.mockClear();
    state.mapState.followMode = false;

    client.emitMode([NORMAL_MODE]);

    expect(showFlightView).not.toHaveBeenCalled();
    expect(state.modeNumber).toBe(3);
    expect(state.mapState.followMode).toBe(true);
    expect(state.replay.profile).toBeNull();
  });

  it('drops the unconfirmed task edits of the previous mode', () => {
    let { client, state, connect } = setup();
    connect();
    client.emitMode([REPLAY_MODE]);
    state.taskEditor.add({ type: 'mapPosition', latitudeDegrees: 50, longitudeDegrees: 6 });
    expect(state.taskEditor.points).toHaveLength(1);

    client.emitMode([NORMAL_MODE]);

    expect(state.taskEditor.points).toEqual([]);
  });

  it('keeps the undo steps of the task until normal mode returns', async () => {
    let { client, state, connect } = setup();
    connect();
    state.taskEditor.add({ type: 'mapPosition', latitudeDegrees: 50, longitudeDegrees: 6 });
    // The core accepts the change before the replay starts.
    await new Promise((resolve) => setTimeout(resolve));

    client.emitMode([REPLAY_MODE]);
    expect(state.taskEditor.canUndo).toBe(false);
    client.emitMode([NORMAL_MODE]);
    expect(state.taskEditor.canUndo).toBe(true);
  });

  it('replaces the trails of the previous mode', async () => {
    let { client, state, connect } = setup();
    connect();
    client.setFlightRecording([0, 1, 2, 3].map(trailSample));
    client.emit(trail(3));
    await vi.waitFor(() => expect(trailLines(state)).toBe(3));
    let trafficTrails = state.traffic.trails;

    client.setFlightRecording([0, 1].map(trailSample));
    client.emitMode([REPLAY_MODE, trail(1)]);

    expect(trailLines(state)).toBe(0);
    expect(state.traffic.trails).not.toBe(trafficTrails);
    await vi.waitFor(() => expect(trailLines(state)).toBe(1));
  });
});

it('replaces only the trails after a seek', async () => {
  let { client, state, showFlightView, connect } = setup();
  connect();
  client.setFlightRecording([0, 1, 2, 3].map(trailSample));
  client.emitMode([REPLAY_MODE, trail(3)]);
  await vi.waitFor(() => expect(trailLines(state)).toBe(3));
  showFlightView.mockClear();
  state.mapState.followMode = false;
  let trafficTrails = state.traffic.trails;

  client.setFlightRecording([0, 1].map(trailSample));
  client.emitSeek([trail(1)]);

  expect(state.traffic.trails).not.toBe(trafficTrails);
  expect(state.modeNumber).toBe(2);
  expect(state.mapState.followMode).toBe(false);
  expect(showFlightView).not.toHaveBeenCalled();
  await vi.waitFor(() => expect(trailLines(state)).toBe(1));
});

it('shows a reached point only when it counts without a seek and without a new mode', () => {
  let target = { type: 'mapPosition', latitudeDegrees: 51, longitudeDegrees: 7 } as const;
  /** Returns a task whose first `count` points are reached. */
  function reached(count: number): Topic {
    let times = [0, 1, 2, 3].map((id) => (id < count ? localTime(id) : null));
    let points = times.map((_, id) => ({ id, target }));
    return {
      topic: 'task',
      value: publishedTaskFixture({ points, progress: { reached: times } }),
    };
  }
  let { client, state, connect } = setup();
  client.emit(reached(1));
  connect();
  client.emit(reached(2));
  expect(state.reachedPoint.current).toMatchObject({ index: 1 });

  client.emitSeek([reached(3)]);
  expect(state.reachedPoint.current).toBeNull();
  client.emit(reached(4));
  expect(state.reachedPoint.current).toMatchObject({ index: 3 });

  client.emitMode([REPLAY_MODE, reached(2)]);
  expect(state.reachedPoint.current).toBeNull();
});

it('separates the targets of the new time from the earlier targets after a seek', () => {
  let { client, state, connect } = setup();
  connect();
  let earlier = trafficTarget('000001');
  let current = trafficTarget('000001');
  client.emit({ topic: 'traffic', value: { type: 'snapshot', value: [earlier] } });
  expect(state.traffic.isFromBeforeSeek(earlier)).toBe(false);

  client.emitSeek([{ topic: 'traffic', value: { type: 'snapshot', value: [current] } }]);

  expect(state.traffic.isFromBeforeSeek(earlier)).toBe(true);
  expect(state.traffic.isFromBeforeSeek(current)).toBe(false);
});

it('keeps the trails and the mode for a changed topic', () => {
  let { client, state, connect } = setup();
  connect();
  let trafficTrails = state.traffic.trails;
  let target = trafficTarget('000001');

  client.emit({
    topic: 'traffic',
    value: { type: 'delta', value: { upserts: [target], removed: [] } },
  });

  expect(state.traffic.current.get('000001')).toEqual(target);
  expect(state.traffic.trails).toBe(trafficTrails);
  expect(state.modeNumber).toBe(1);
});

/** The subscriptions that report a failure to their store. */
const STATUS_SUBSCRIPTIONS = [
  ['basemaps', 'subscribeBasemaps'],
  ['terrain', 'subscribeTerrain'],
  ['enrouteCatalog', 'subscribeEnrouteCatalog'],
  ['enrouteDownloads', 'subscribeEnrouteDownloads'],
] as const;

it.each(STATUS_SUBSCRIPTIONS)('reports a failed subscription in `%s`', (store, method) => {
  let { client, state, connect } = setup();
  let subscribe = vi.spyOn(client, method);
  connect();
  expect(state[store].current).not.toBeNull();
  expect(state[store].error).toBe(false);

  // The fake client never fails, so its type has no error callback.
  let [, onError] = subscribe.mock.lastCall as unknown as [unknown, () => void];
  onError();

  expect(state[store].error).toBe(true);
});

it('ignores all updates after the end of the connection', () => {
  let { client, state, connect } = setup();
  connect();
  let { basemaps, terrain, enrouteCatalog, enrouteDownloads, debugRecording } = state;
  let before = [basemaps, terrain, enrouteCatalog, enrouteDownloads].map(({ current }) => current);

  disconnect!();
  client.emitMode([REPLAY_MODE]);
  client.emitBasemaps({ generation: 9, sources: [] });
  client.emitTerrain({ generation: 9, sources: [] });
  client.emitEnrouteCatalog({ cached: null, refreshing: true, error: false });
  client.emitEnrouteDownloads([]);
  client.emitDebugRecordingStatus({ activeFile: 'new.pcapng.gz', lastError: null });

  expect(state.modeNumber).toBe(1);
  let after = [basemaps, terrain, enrouteCatalog, enrouteDownloads].map(({ current }) => current);
  after.forEach((current, index) => expect(current).toBe(before[index]));
  expect(state.debugRecording).toBe(debugRecording);
});

it('logs a subscription that does not close', async () => {
  let { client, connect } = setup();
  let error = new Error('close failed');
  vi.spyOn(client, 'subscribeTerrain').mockReturnValue({ close: () => Promise.reject(error) });
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
  connect();

  disconnect!();
  disconnect = undefined;

  let message = 'Could not close the terrain subscription';
  await vi.waitFor(() => expect(warn).toHaveBeenCalledExactlyOnceWith(message, error));
});

it('reports the locale of the page and logs a failure', async () => {
  let { client, connect } = setup();
  let error = new Error('driver stopped');
  let setAutomaticLocale = vi.spyOn(client, 'setAutomaticLocale').mockRejectedValue(error);
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});

  connect();

  expect(setAutomaticLocale).toHaveBeenCalledExactlyOnceWith('en');
  let message = 'Could not report the locale of the page';
  await vi.waitFor(() => expect(warn).toHaveBeenCalledExactlyOnceWith(message, error));
});
