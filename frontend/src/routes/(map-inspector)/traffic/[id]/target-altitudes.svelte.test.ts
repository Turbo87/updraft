import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';

import { beforeEach, describe, expect, it } from 'vitest';

import { TrafficTrails } from '#lib/map/traffic-trail.js';
import { trafficTarget } from '#lib/traffic.fixture.js';
import { TargetAltitudes } from './target-altitudes.svelte';

describe('TargetAltitudes', () => {
  let trails: TrafficTrails;
  let altitudes: TargetAltitudes;
  beforeEach(() => {
    trails = new TrafficTrails();
    altitudes = new TargetAltitudes();
  });

  function receive(...seconds: number[]) {
    for (let second of seconds) apply([trafficTarget('ABC123', at(second))], []);
  }
  function at(seconds: number): Partial<PublishedTrafficTarget> {
    return { positionTimeMilliseconds: seconds * 1000 };
  }
  function apply(upserts: PublishedTrafficTarget[], removed: string[]) {
    trails.apply({ type: 'delta', value: { upserts, removed } }, 0);
    altitudes.update(trails, 'ABC123');
  }
  function seconds(): number[] {
    return altitudes.current.map(({ milliseconds }) => milliseconds / 1000);
  }

  it('keeps the altitudes of a target that leaves the traffic and returns', () => {
    receive(0, 1);
    apply([], ['ABC123']);
    expect(seconds()).toEqual([0, 1]);

    receive(5, 6);
    expect(seconds()).toEqual([0, 1, 5, 6]);

    receive(601);
    expect(seconds()).toEqual([1, 5, 6, 601]);
  });

  it('keeps the first altitude after it leaves the history', () => {
    expect(altitudes.first).toBeUndefined();

    receive(0, 1, 601, 1300);
    expect(seconds()).toEqual([1300]);
    expect(altitudes.first?.milliseconds).toBe(0);
  });

  it('is empty after the store clears the trails', () => {
    receive(100, 101);

    trails = new TrafficTrails();
    altitudes.update(trails, 'ABC123');
    expect(seconds()).toEqual([]);
    expect(altitudes.first).toBeUndefined();

    receive(50);
    expect(seconds()).toEqual([50]);
    expect(altitudes.first?.milliseconds).toBe(50_000);
  });

  it('does not change when only other traffic reports', () => {
    receive(0, 1);
    let previous = altitudes.current;

    apply([trafficTarget('DEF456', at(2))], []);
    expect(altitudes.current).toBe(previous);
  });
});
