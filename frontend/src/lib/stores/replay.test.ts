import { afterEach, describe, expect, it, vi } from 'vitest';

import { FakeClient } from '#lib/client/fake.js';
import { ReplayStore } from './replay.svelte';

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
    expect(store.opening).toEqual({ fileName: 'Flight.igc', failed: false });

    client.replayOpening!.resolve(true);
    await open;
    expect(store.opening).toBeNull();
  });

  it('keeps the error of an unusable file until the pilot closes it', async () => {
    let { client, store } = setup();
    let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    let open = store.open();
    client.replayOpening!.onReading('Broken.igc');

    let error = new Error('unusable');
    client.replayOpening!.reject(error);
    await open;
    expect(store.opening).toEqual({ fileName: 'Broken.igc', failed: true });
    expect(warn).toHaveBeenCalledExactlyOnceWith('Could not open the replay', error);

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

    expect(store.opening).toEqual({ fileName: 'Second.igc', failed: false });
  });
});
