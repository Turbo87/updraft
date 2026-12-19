import type { ReplayStatus } from '#lib/protocol/generated/ReplayStatus.js';

import { afterEach, describe, expect, it, vi } from 'vitest';

import { FakeClient } from '#lib/client/fake.js';
import { replayProfileFixture } from '#lib/replay/profile.fixture.js';
import { ReplayStore } from './replay.svelte';

const REPLAY: ReplayStatus = {
  fileName: 'Flight.igc',
  unixMilliseconds: 0,
  seek: null,
  playback: 'playing',
  speed: 1,
};

afterEach(() => vi.restoreAllMocks());

function setup() {
  let client = new FakeClient();
  return { client, store: new ReplayStore(client) };
}

describe('ReplayStore', () => {
  it('shows the opening after the selection of a file until the replay is ready', async () => {
    let { client, store } = setup();

    let open = store.open();
    expect(store.opening).toBeNull();
    client.replayOpening!.onReading('Flight.igc');
    expect(store.opening).toEqual({ fileName: 'Flight.igc', error: null });

    client.replayOpening!.resolve(true);
    await open;
    expect(store.opening).toBeNull();
  });

  it('opens a debug recording without the file picker', async () => {
    let { client, store } = setup();
    let name = '2026-12-09T14-03-27Z.pcapng.gz';

    let open = store.openDebugRecording(name);
    expect(store.opening).toEqual({ fileName: name, error: null });
    expect(client.replayCommands).toEqual([['replayDebugRecording', name]]);

    client.replayOpening!.resolve(true);
    await open;
    expect(store.opening).toBeNull();
  });

  it('keeps the error of an unusable file until the pilot closes it', async () => {
    let { client, store } = setup();
    let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    let open = store.open();
    client.replayOpening!.onReading('Broken.igc');

    client.replayOpening!.reject('noData');
    await open;
    expect(store.opening).toEqual({ fileName: 'Broken.igc', error: 'noData' });
    expect(warn).toHaveBeenCalledExactlyOnceWith('Could not open the replay', 'noData');

    await store.cancelOpening();
    expect(store.opening).toBeNull();
  });

  it('ignores the result of an earlier opening', async () => {
    let { client, store } = setup();
    let first = store.open();
    let { onReading, resolve } = client.replayOpening!;
    void store.open();
    client.replayOpening!.onReading('Second.igc');

    onReading('First.igc');
    resolve(false);
    await first;

    expect(store.opening).toEqual({ fileName: 'Second.igc', error: null });
  });

  it('loads the profile of a replay and drops it in normal mode', async () => {
    let { store } = setup();
    store.apply({ topic: 'replay', value: REPLAY });

    let load = store.loadProfile();
    expect(store.profile).toBeNull();
    await load;
    expect(store.profile).toEqual(replayProfileFixture());

    store.apply({ topic: 'replay', value: null });
    await store.loadProfile();
    expect(store.profile).toBeNull();
  });

  it('ignores a profile that arrives after the end of its replay', async () => {
    let { store } = setup();
    store.apply({ topic: 'replay', value: REPLAY });
    let load = store.loadProfile();

    store.apply({ topic: 'replay', value: null });
    await store.loadProfile();
    await load;

    expect(store.profile).toBeNull();
  });

  it('keeps the replay without a profile after a failed request', async () => {
    let { client, store } = setup();
    let error = new Error('unavailable');
    vi.spyOn(client, 'getReplayProfile').mockRejectedValue(error);
    let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    store.apply({ topic: 'replay', value: REPLAY });

    await store.loadProfile();

    expect(store.profile).toBeNull();
    expect(warn).toHaveBeenCalledExactlyOnceWith('Could not load the replay profile', error);
  });
});
