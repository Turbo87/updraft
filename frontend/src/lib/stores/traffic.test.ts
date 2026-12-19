import { describe, expect, it, vi } from 'vitest';

import { metricUnits } from '#lib/settings.fixture.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import { TrafficStore } from './traffic.svelte';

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

    store.apply({
      topic: 'settings',
      value: {
        locale: 'de',
        arrivalReserve: 200,
        climbAverageMethod: 'normalizedEma',
        hillshadeDirection: 'fixed',
        trailColorMode: 'relativeVario',
        trailLength: 60,
        trailDriftCompensation: false,
        relativeAltitudeDistance: 10_000,
        trafficTrailMode: 'vario',
        ognTraffic: true,
        ownshipDeadReckoning: true,
        debugRecording: false,
        energyCompensation: true,
        flarmPositionCorrection: true,
        units: metricUnits,
      },
    });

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

    store.clearTrails();

    expect(report(0)).toHaveLength(0);
    expect(report(1)).toHaveLength(1);
  });

  it('fades the trails with the clock of a replay', () => {
    let store = new TrafficStore();
    let clock = (seconds: number) =>
      store.apply({
        topic: 'replay',
        value: {
          fileName: 'Flight.igc',
          unixMilliseconds: 1_783_168_772_000 + seconds * 1000,
          playback: 'playing',
          speed: 50,
        },
      });
    let opacity = () => {
      let trails = store.trails.featureCollection(
        store.current.values(),
        'smoothed20s',
        store.now(),
      );
      return trails.features.map(({ properties }) => properties.opacity);
    };

    for (let seconds of [0, 1]) {
      clock(seconds);
      let target = trafficTarget('ABC123', { positionTimeMilliseconds: seconds * 1000 });
      store.apply({ topic: 'traffic', value: { type: 'snapshot', value: [target] } });
    }
    expect(opacity()).toEqual([1]);

    clock(179);
    expect(opacity()).toEqual([0.25]);
    clock(182);
    expect(opacity()).toEqual([]);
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
