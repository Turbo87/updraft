import type { PastWeatherImage } from '#lib/client/index.js';

import { expect, it } from 'vitest';

import { selectableTimes, shownImage } from './images';

const MINUTE = 60_000;

/** Returns 12 past images at full 10 minutes and the newest image. */
function images(newestMinute: number): PastWeatherImage[] {
  let last = Math.ceil(newestMinute / 10) * 10 - 10;
  let minutes = Array.from({ length: 12 }, (_, index) => last - (11 - index) * 10);
  return [...minutes, newestMinute].map((minute) => ({
    unixMilliseconds: minute * MINUTE,
    tiles: [],
    gaps: null,
  }));
}

function minutes(times: number[]): number[] {
  return times.map((time) => time / MINUTE);
}

it('has a position every 10 minutes up to the newest image of all layers', () => {
  let times = selectableTimes([images(1000), images(1015)]);
  let expected = [900, 910, 920, 930, 940, 950, 960, 970, 980, 990, 1000, 1010, 1015];
  expect(minutes(times)).toEqual(expected);
});

it('has the positions of the only layer with images', () => {
  expect(selectableTimes([images(1000)])).toHaveLength(13);
  expect(selectableTimes([[], images(1000)])).toHaveLength(13);
  expect(selectableTimes([[]])).toEqual([]);
  expect(selectableTimes([])).toEqual([]);
});

it('has equal steps when one layer has no new images', () => {
  let times = selectableTimes([images(1000), images(985)]);
  expect(minutes(times)).toEqual([
    880, 890, 900, 910, 920, 930, 940, 950, 960, 970, 980, 990, 1000,
  ]);
});

it.each([
  [null, 1000],
  [1010, 1000],
  [990, 990],
  [700, 880],
])('shows the image of the minute %s at %s', (selected, expected) => {
  let time = selected === null ? null : selected * MINUTE;
  expect(shownImage(images(1000), time)?.unixMilliseconds).toBe(expected * MINUTE);
});
