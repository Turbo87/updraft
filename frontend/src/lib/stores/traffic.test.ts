import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';

import { describe, expect, it, vi } from 'vitest';

import { gpsFixture, instrumentsFixture } from '#lib/instruments.fixture.js';
import { settingsFixture } from '#lib/settings.fixture.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import { TrafficStore } from './traffic.svelte';

function setReplayClock(store: TrafficStore, seconds: number) {
  store.apply({
    topic: 'replay',
    value: {
      fileName: 'Flight.igc',
      unixMilliseconds: 1_783_168_772_000 + seconds * 1000,
      seek: null,
      playback: 'playing',
      speed: 50,
    },
  });
}

describe('TrafficStore', () => {
  it('starts uninitialized without targets', () => {
    let store = new TrafficStore();

    expect(store.initialized).toBe(false);
    expect(store.current).toEqual(new Map());
  });

  it('replaces all targets in the same map on a snapshot', () => {
    let store = new TrafficStore();
    let current = store.current;
    let first = trafficTarget('000001');
    let second = trafficTarget('000002');

    store.apply({ topic: 'traffic', value: { type: 'snapshot', value: [first] } });

    expect(store.initialized).toBe(true);

    store.apply({ topic: 'traffic', value: { type: 'snapshot', value: [second] } });

    expect(store.current).toBe(current);
    expect(store.current).toEqual(new Map([['000002', second]]));
  });

  it('inserts a new target on a delta', () => {
    let store = new TrafficStore();
    let first = trafficTarget('000001');
    let second = trafficTarget('000002');

    store.apply({ topic: 'traffic', value: { type: 'snapshot', value: [first] } });
    store.apply({
      topic: 'traffic',
      value: { type: 'delta', value: { upserts: [second], removed: [] } },
    });

    expect(store.current).toEqual(
      new Map([
        ['000001', first],
        ['000002', second],
      ]),
    );
  });

  it('replaces a complete existing target on a delta', () => {
    let store = new TrafficStore();
    let first = trafficTarget('000001');
    let replacement = trafficTarget('000001', {
      position: { latitudeDegrees: 50.824, longitudeDegrees: 6.187 },
      altitudeMslMeters: null,
      trackDegrees: null,
      stale: true,
    });

    store.apply({ topic: 'traffic', value: { type: 'snapshot', value: [first] } });
    store.apply({
      topic: 'traffic',
      value: { type: 'delta', value: { upserts: [replacement], removed: [] } },
    });

    expect(store.current).toEqual(new Map([['000001', replacement]]));
  });

  it('applies all delta upserts before removals', () => {
    let store = new TrafficStore();
    let removedAfterUpsert = trafficTarget('000001');

    store.apply({
      topic: 'traffic',
      value: {
        type: 'delta',
        value: {
          upserts: [removedAfterUpsert],
          removed: [removedAfterUpsert.id],
        },
      },
    });

    expect(store.current).toEqual(new Map());
  });

  it('ignores non-traffic topics', () => {
    let store = new TrafficStore();
    let initial = store.current;

    store.apply({ topic: 'settings', value: settingsFixture({ locale: 'de' }) });

    expect(store.current).toBe(initial);
    expect(store.initialized).toBe(false);
  });

  it('notifies subscribers after applying an update', () => {
    let store = new TrafficStore();
    let subscriber = vi.fn();
    let update = { type: 'snapshot' as const, value: [trafficTarget('000001')] };
    store.subscribe(subscriber);

    store.apply({ topic: 'traffic', value: update });

    expect(subscriber).toHaveBeenCalledOnce();
    expect(subscriber).toHaveBeenCalledWith(update, store.current);
    expect(subscriber.mock.calls[0][1]).toBe(store.current);
  });

  it('starts a new trail for the same target in another mode with an earlier clock', () => {
    let store = new TrafficStore();
    let report = (seconds: number) => {
      let position = { latitudeDegrees: 50 + seconds / 1000, longitudeDegrees: 6 };
      let target = trafficTarget('ABC123', { position, positionTimeMilliseconds: seconds * 1000 });
      store.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
      return store.trails.featureCollection([target], 'smoothed20s', performance.now()).features;
    };
    report(1000);
    expect(report(1001)).toHaveLength(1);

    store.clearHistory();

    expect(report(0)).toHaveLength(0);
    expect(report(1)).toHaveLength(1);
  });

  it('fades the trails with the clock of a replay', () => {
    let store = new TrafficStore();
    let opacity = () => {
      let trails = store.trails.featureCollection(
        store.current.values(),
        'smoothed20s',
        store.now(),
      );
      return trails.features.map(({ properties }) => properties.opacity);
    };

    for (let seconds of [0, 1]) {
      setReplayClock(store, seconds);
      let target = trafficTarget('ABC123', { positionTimeMilliseconds: seconds * 1000 });
      store.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
    }
    expect(opacity()).toEqual([1]);

    setReplayClock(store, 179);
    expect(opacity()).toEqual([0.25]);
    setReplayClock(store, 182);
    expect(opacity()).toEqual([]);
  });

  it('has no age for a target from before a seek until it reports again', () => {
    let store = new TrafficStore();
    let target = trafficTarget('ABC123');
    let age = () => store.positionAgeSeconds(target, store.now());
    setReplayClock(store, 100);
    store.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
    setReplayClock(store, 130);
    expect(age()).toBe(30);
    expect(store.isFromBeforeSeek(target)).toBe(false);

    store.clearHistory();
    setReplayClock(store, 10);
    store.apply({ topic: 'traffic', value: { type: 'snapshot', value: [] } });
    expect(age()).toBeNull();
    expect(store.isFromBeforeSeek(target)).toBe(true);

    target = { ...target };
    store.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
    expect(age()).toBe(0);
    expect(store.isFromBeforeSeek(target)).toBe(false);
  });

  it('keeps the current altitudes of the ownship until it clears the history', () => {
    let store = new TrafficStore();
    let fly = (seconds: number, overrides: Partial<GpsInstruments>) => {
      setReplayClock(store, seconds);
      let gps = gpsFixture(overrides);
      store.apply({ topic: 'instruments', value: instrumentsFixture({ gps }) });
    };
    setReplayClock(store, 5);
    let target = trafficTarget('ABC123', { positionTimeMilliseconds: 5000 });
    store.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });

    fly(6, { altitudeMeters: 1010 });
    fly(8, { altitudeMeters: 1010, stale: true });
    fly(10, { altitudeMeters: null });
    fly(12, { altitudeMeters: 1020 });

    expect(store.trails.ownshipAltitudes).toEqual([
      { milliseconds: 6000, altitudeMeters: 1010 },
      { milliseconds: 12_000, altitudeMeters: 1020 },
    ]);
    store.clearHistory();
    expect(store.trails.ownshipAltitudes).toEqual([]);
  });

  it('stops notifications after unsubscribe', () => {
    let store = new TrafficStore();
    let subscriber = vi.fn();
    let unsubscribe = store.subscribe(subscriber);
    unsubscribe();

    store.apply({
      topic: 'traffic',
      value: { type: 'snapshot', value: [trafficTarget('000001')] },
    });

    expect(subscriber).not.toHaveBeenCalled();
  });
});
