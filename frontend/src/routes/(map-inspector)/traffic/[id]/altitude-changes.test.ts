import type { TrafficAltitudeSample } from '#lib/map/traffic-trail.js';

import { readFileSync } from 'node:fs';

import { describe, expect, it } from 'vitest';

import { altitudeChanges } from './altitude-changes';

/** Returns one altitude per second for legs with a duration in seconds and a climb in m/s. */
function flight(...legs: [seconds: number, climb: number][]): TrafficAltitudeSample[] {
  let altitudeMeters = 1000;
  let samples = [{ milliseconds: 0, altitudeMeters, sourceChanges: 0 }];
  for (let [seconds, climb] of legs) {
    for (let second = 0; second < seconds; second++) {
      altitudeMeters += climb;
      samples.push({ milliseconds: samples.length * 1000, altitudeMeters, sourceChanges: 0 });
    }
  }
  return samples;
}

/** Returns the start and the end in seconds and the change in meters of each climb and glide. */
function read(samples: TrafficAltitudeSample[]) {
  return altitudeChanges(samples).map(({ from, to, meters }) => [from / 1000, to / 1000, meters]);
}

/** Removes the altitudes between two times in seconds. */
function without(samples: TrafficAltitudeSample[], from: number, to: number) {
  return samples.filter(
    ({ milliseconds }) => milliseconds <= from * 1000 || milliseconds >= to * 1000,
  );
}

it('finds the climbs and the glides', () => {
  expect(read(flight([100, -1], [100, 2], [150, -1]))).toEqual([
    [0, 100, -100],
    [100, 200, 200],
    [200, 350, -150],
  ]);
});

it('has no climbs and glides without altitudes', () => {
  expect(altitudeChanges([])).toEqual([]);
});

it('does not count level flight before and after a climb', () => {
  expect(read(flight([200, 0.25], [100, 2], [200, 0.25]))).toEqual([[200, 300, 200]]);
});

describe('the tolerance of 50 m', () => {
  it('keeps a glide with a short pull-up in one piece', () => {
    expect(read(flight([100, -1], [10, 4], [100, -1]))).toEqual([[0, 210, -160]]);
    expect(read(flight([100, -1], [25, 4], [100, -1]))).toEqual([
      [0, 100, -100],
      [100, 125, 100],
      [125, 225, -100],
    ]);
  });

  it('hides a climb until it is more than 50 m ahead of a climb of 0.3 m/s', () => {
    expect(read(flight([40, 1.5]))).toEqual([]);
    expect(read(flight([42, 1.5]))).toEqual([[0, 42, 63]]);
  });
});

it('ignores a climb that is shorter than 20 seconds', () => {
  expect(read(flight([19, 5]))).toEqual([]);
  expect(read(flight([20, 5]))).toEqual([[0, 20, 100]]);
});

it.each([
  [0, 1, 200],
  [100, 0, 200],
  [200, 0, 199],
])('ignores a wrong altitude after %i seconds', (second, from, to) => {
  for (let error of [-200, 200]) {
    let samples = flight([200, 1]);
    samples[second]!.altitudeMeters += error;

    expect(read(samples)).toEqual([[from, to, to - from]]);
  }
});

it('keeps the top of a climb with one altitude each 30 seconds', () => {
  let samples = flight([300, 3], [300, -2]).filter((_, index) => index % 30 === 0);

  expect(read(samples)).toEqual([
    [0, 300, 900],
    [300, 600, -600],
  ]);
});

it('continues a climb after up to 60 seconds without an altitude', () => {
  expect(read(without(flight([260, 1]), 100, 160))).toEqual([[0, 260, 260]]);
  expect(read(without(flight([260, 1]), 100, 161))).toEqual([
    [0, 100, 100],
    [161, 260, 99],
  ]);
});

it('ends a climb at a change of the altitude source', () => {
  let samples = flight([200, 1]);
  for (let sample of samples.slice(100)) {
    sample.altitudeMeters += 80;
    sample.sourceChanges = 1;
  }

  expect(read(samples)).toEqual([
    [0, 99, 99],
    [100, 200, 100],
  ]);
});

describe('recorded altitudes', () => {
  function readTestdata(name: string): string[] {
    let path = `${import.meta.dirname}/../../../../../../testdata/${name}`;
    return readFileSync(path, 'latin1').split(/\r?\n/);
  }

  /** Returns the seconds of the day in a time such as `134749`. */
  function parseTime(time: string): number {
    let [hours, minutes, seconds] = [0, 2, 4].map((index) => Number(time.slice(index, index + 2)));
    return hours! * 3600 + minutes! * 60 + seconds!;
  }

  function format(samples: TrafficAltitudeSample[]): string {
    let start = samples[0]!.milliseconds;
    let time = (milliseconds: number) => {
      let seconds = Math.round((milliseconds - start) / 1000);
      return `${Math.floor(seconds / 60)}:${`${seconds % 60}`.padStart(2, '0')}`;
    };
    return altitudeChanges(samples)
      .map(({ from, to, meters }) => {
        let climb = (meters / (to - from)) * 1000;
        return `${time(from)} to ${time(to)}: ${meters.toFixed(0)} m, ${climb.toFixed(1)} m/s`;
      })
      .join('\n');
  }

  it('of a glider have its climbs and glides', () => {
    let samples = readTestdata('weglide_1141558.igc')
      .filter((line) => line.startsWith('B'))
      .map((line) => ({
        milliseconds: parseTime(line.slice(1, 7)) * 1000,
        altitudeMeters: Number(line.slice(25, 30)),
        sourceChanges: 0,
      }));

    expect(format(samples.slice(0, 3600))).toMatchInlineSnapshot(`
      "1:13 to 2:20: 420 m, 6.3 m/s
      2:22 to 2:58: -93 m, -2.6 m/s
      2:58 to 16:48: 566 m, 0.7 m/s
      17:06 to 20:51: -213 m, -0.9 m/s
      20:53 to 23:43: 105 m, 0.6 m/s
      24:02 to 24:42: -120 m, -3.0 m/s
      24:45 to 28:12: 337 m, 1.6 m/s
      28:14 to 30:33: -197 m, -1.4 m/s
      30:33 to 34:13: 277 m, 1.3 m/s
      34:31 to 36:32: -250 m, -2.1 m/s
      36:34 to 38:33: 129 m, 1.1 m/s
      38:59 to 40:59: -143 m, -1.2 m/s
      41:00 to 43:52: 162 m, 0.9 m/s
      43:52 to 45:29: -148 m, -1.5 m/s
      46:05 to 57:12: 1046 m, 1.6 m/s
      57:13 to 60:00: -204 m, -1.2 m/s"
    `);
  });

  it('of a FLARM target have no climb at a wrong altitude', () => {
    let seconds = 0;
    let ownAltitude = 0;
    let samples: TrafficAltitudeSample[] = [];
    for (let line of readTestdata('flight_1.nmea')) {
      let fields = line.split(',');
      if (fields[0] === '$GPGGA') {
        seconds = parseTime(fields[1]!);
        ownAltitude = Number(fields[9]);
      }
      if (!seconds || fields[0] !== '$PFLAA' || !fields[6]!.startsWith('39103C')) continue;
      let altitudeMeters = ownAltitude + Number(fields[4]);
      samples.push({ milliseconds: seconds * 1000, altitudeMeters, sourceChanges: 0 });
    }

    expect(format(samples)).toMatchInlineSnapshot(`
      "0:01 to 4:50: 739 m, 2.6 m/s
      6:01 to 7:04: 152 m, 2.4 m/s
      7:06 to 7:58: -123 m, -2.4 m/s"
    `);
  });
});
