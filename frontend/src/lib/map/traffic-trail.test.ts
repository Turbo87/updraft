import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
import type { TrafficAlarmLevel } from '#lib/protocol/generated/TrafficAlarmLevel.js';

import { describe, expect, it } from 'vitest';

import { trafficTarget } from '#lib/traffic.fixture.js';
import { targetsByDistance, TrafficTrails } from './traffic-trail';

/** The difference between the frontend clock and the core clock in the tests. */
const CLOCK_DIFFERENCE = 500_000;

/** Returns a target that flies north by 0.001 degrees per second. */
function target(
  seconds: number,
  climb = 2,
  overrides: Partial<PublishedTrafficTarget> = {},
): PublishedTrafficTarget {
  return trafficTarget('ABC123', {
    position: { latitudeDegrees: 50 + seconds / 1000, longitudeDegrees: 6 },
    positionTimeMilliseconds: seconds * 1000,
    climb: { average20s: climb, average30s: -climb, normalizedEma: climb, smoothed20s: climb },
    ...overrides,
  });
}

/** Applies each target when its position is new. */
function trailOf(...targets: PublishedTrafficTarget[]): TrafficTrails {
  let trails = new TrafficTrails();
  for (let target of targets) upsert(trails, target);
  return trails;
}

function upsert(trails: TrafficTrails, target: PublishedTrafficTarget) {
  let publishedAt = target.positionTimeMilliseconds + target.positionAgeSeconds * 1000;
  trails.apply(
    { type: 'delta', value: { upserts: [target], removed: [] } },
    publishedAt + CLOCK_DIFFERENCE,
  );
}

/** Returns the seconds of the points in each line, with the color value and the opacity. */
function lines(trails: TrafficTrails, seconds: number, method = 'smoothed20s' as const) {
  let now = seconds * 1000 + CLOCK_DIFFERENCE;
  let { features } = trails.featureCollection([target(0)], method, now);
  return features.map(({ geometry, properties }) => ({
    seconds: geometry.coordinates.map(([, latitude]) => Math.round((latitude! - 50) * 1000)),
    ...properties,
  }));
}

describe('TrafficTrails', () => {
  it('joins the positions of a target with the same color and age to one line', () => {
    let trails = trailOf(target(0), target(1), target(2));

    expect(lines(trails, 2)).toEqual([{ seconds: [0, 1, 2], vario: 2, opacity: 1 }]);
  });

  it('has no line for one position or for a target that is not requested', () => {
    let trails = trailOf(target(0));
    expect(lines(trails, 0)).toEqual([]);

    upsert(trails, target(1));
    expect(trails.featureCollection([], 'smoothed20s', CLOCK_DIFFERENCE).features).toEqual([]);
  });

  it('adds no point when the core publishes the same position again', () => {
    let repeated = target(1, 5, { stale: true, positionAgeSeconds: 5 });
    let trails = trailOf(target(0), target(1), repeated);

    expect(lines(trails, 6)).toEqual([{ seconds: [0, 1], vario: 2, opacity: 1 }]);
  });

  it('continues the line when the source changes', () => {
    let ogn = target(8, 2, { source: 'ogn', positionAgeSeconds: 3 });
    let trails = trailOf(target(0), ogn, target(12));

    expect(lines(trails, 12)).toEqual([{ seconds: [0, 8, 12], vario: 2, opacity: 1 }]);
  });

  it('has a gap after more than 20 seconds without a position', () => {
    let trails = trailOf(target(0), target(20), target(41), target(42));

    expect(lines(trails, 42).map(({ seconds }) => seconds)).toEqual([
      [0, 20],
      [41, 42],
    ]);
  });

  it('starts a new line at the last point when the color changes', () => {
    let trails = trailOf(target(0), target(1), target(2, -1.4), target(3, -1.6));

    expect(lines(trails, 3)).toEqual([
      { seconds: [0, 1], vario: 2, opacity: 1 },
      { seconds: [1, 2, 3], vario: -1.5, opacity: 1 },
    ]);
  });

  it('uses the selected climb average and has no value without a climb in thermals', () => {
    let trails = trailOf(target(0), target(1), target(2, 2, { trafficType: 'towPlane' }));
    let now = 2000 + CLOCK_DIFFERENCE;
    let { features } = trails.featureCollection([target(0)], 'average30s', now);

    expect(features.map(({ properties }) => properties.vario)).toEqual([-2, null]);
  });

  it('fades the older parts and removes them after 3 minutes', () => {
    let seconds = Array.from({ length: 19 }, (_, index) => index * 10);
    let trails = trailOf(...seconds.map((second) => target(second)));

    let faded = lines(trails, 180);
    expect(faded[0]!.seconds[0]).toBe(0);
    expect(faded.at(-1)!.opacity).toBe(1);
    let opacities = faded.map(({ opacity }) => opacity);
    expect(opacities).toEqual(opacities.toSorted((a, b) => a - b));
    expect(opacities[0]).toBe(0.25);

    // The trail also fades while no report arrives.
    expect(lines(trails, 181)[0]!.seconds[0]).toBe(10);
    expect(lines(trails, 350).flatMap((line) => line.seconds)).toEqual([170, 180]);
    expect(lines(trails, 351)).toEqual([]);
  });

  it.each([-100_000, 100_000])('corrects the age after the clocks differed by %s ms', (shift) => {
    let trails = trailOf(target(0), target(1));
    let shifted = { type: 'delta' as const, value: { upserts: [target(2)], removed: [] } };
    trails.apply(shifted, 2000 + CLOCK_DIFFERENCE + shift);
    upsert(trails, target(3));

    expect(lines(trails, 182).flatMap((line) => line.seconds)).toEqual([2, 3]);
    expect(lines(trails, 183).flatMap((line) => line.seconds)).toEqual([]);
  });

  it('removes the trail of a target that the core removes or that a snapshot omits', () => {
    let trails = trailOf(target(0), target(1));
    let now = 2000 + CLOCK_DIFFERENCE;
    trails.apply({ type: 'snapshot', value: [target(2)] }, now);
    expect(lines(trails, 2)).toHaveLength(1);

    trails.apply({ type: 'snapshot', value: [] }, now);
    expect(lines(trails, 2)).toEqual([]);

    trails = trailOf(target(0), target(1));
    trails.apply({ type: 'delta', value: { upserts: [], removed: ['ABC123'] } }, now);
    expect(lines(trails, 2)).toEqual([]);
  });

  it('returns the trails of the first 50 targets that have a trail', () => {
    let ids = Array.from({ length: 52 }, (_, index) => `${index}`);
    let trails = new TrafficTrails();
    // The first target has only one position.
    for (let id of ids) upsert(trails, target(0, 2, { id }));
    for (let id of ids.slice(1)) upsert(trails, target(1, Number(id), { id }));

    let targets = ids.map((id) => target(1, 2, { id }));
    let now = 1000 + CLOCK_DIFFERENCE;
    let { features } = trails.featureCollection(targets, 'smoothed20s', now);

    expect(features.map(({ properties }) => `${properties.vario}`)).toEqual(ids.slice(1, 51));
  });
});

describe('the altitudes', () => {
  /** Returns the seconds of the altitudes of `ABC123`. */
  function altitudeSeconds(trails: TrafficTrails): number[] {
    return trails.altitudes('ABC123').map(({ milliseconds }) => milliseconds / 1000);
  }

  it('contain the altitude source and omit positions without an altitude', () => {
    let trails = trailOf(
      target(0, 2, { altitudeMslMeters: 1000 }),
      target(1, 2, { altitudeMslMeters: null }),
      target(2, 2, { altitudeMslMeters: 1050, altitudeSourceChanges: 1, source: 'ogn' }),
    );

    expect(trails.altitudes('ABC123')).toEqual([
      { milliseconds: 0, altitudeMeters: 1000, sourceChanges: 0, source: 'direct' },
      { milliseconds: 2000, altitudeMeters: 1050, sourceChanges: 1, source: 'ogn' },
    ]);
    expect(trails.altitudes('DEF456')).toEqual([]);
  });

  it('of a target cover the 10 minutes before its last position', () => {
    let trails = trailOf(target(0), target(1), target(600));
    expect(altitudeSeconds(trails)).toEqual([0, 1, 600]);

    upsert(trails, target(601));
    expect(altitudeSeconds(trails)).toEqual([1, 600, 601]);
  });

  it('of the ownship are on the core clock and have a distance of at least 1 second', () => {
    let trails = new TrafficTrails();
    // Without traffic, the difference between the clocks is not known.
    trails.applyOwnship(900, CLOCK_DIFFERENCE);
    upsert(trails, target(1));
    for (let milliseconds of [1000, 1200, 2000, 2900, 3100]) {
      trails.applyOwnship(1000 + milliseconds / 1000, milliseconds + CLOCK_DIFFERENCE);
    }

    expect(trails.ownshipAltitudes).toEqual([
      { milliseconds: 1000, altitudeMeters: 1001 },
      { milliseconds: 2000, altitudeMeters: 1002 },
      { milliseconds: 3100, altitudeMeters: 1003.1 },
    ]);
  });

  it('of the ownship cover the 10 minutes before a last contact 1 hour ago', () => {
    let trails = trailOf(target(0));
    for (let seconds of [0, 1, 70 * 60, 70 * 60 + 1]) {
      trails.applyOwnship(1000, seconds * 1000 + CLOCK_DIFFERENCE);
    }

    let seconds = trails.ownshipAltitudes.map(({ milliseconds }) => milliseconds / 1000);
    expect(seconds).toEqual([1, 4200, 4201]);
  });
});

describe('the trails while a target is open', () => {
  /** Returns the opacity of the trail of `ABC123` while the details of `openId` are open. */
  function opacity(openId: string | undefined, alarmLevel: TrafficAlarmLevel): number {
    let trails = trailOf(target(0), target(1));
    let targets = [target(1, 2, { alarmLevel })];
    let now = 1000 + CLOCK_DIFFERENCE;
    let { features } = trails.featureCollection(targets, 'smoothed20s', now, openId);
    return features[0]!.properties.opacity;
  }

  it('dims the trails of the other targets without a warning', () => {
    expect(opacity(undefined, 'none')).toBe(1);
    expect(opacity('ABC123', 'none')).toBe(1);
    expect(opacity('DEF456', 'none')).toBe(0.35);
  });

  it.each(['low', 'important', 'urgent'] as const)(
    'does not dim the trail of a target with the warning level %s',
    (alarmLevel) => {
      expect(opacity('DEF456', alarmLevel)).toBe(1);
    },
  );
});

describe('targetsByDistance', () => {
  it('returns all targets with the closest first', () => {
    let ownship = { latitudeDegrees: 50, longitudeDegrees: 6 };
    let targets = [20, 5, 1000, 10].map((seconds) => target(seconds, 2, { id: `${seconds}` }));

    let ids = targetsByDistance(targets, ownship).map(({ id }) => id);
    expect(ids).toEqual(['5', '10', '20', '1000']);
  });
});
