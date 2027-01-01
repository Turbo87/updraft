import { expect, it } from 'vitest';

import {
  formatMinimumTime,
  minimumTimeDifferenceText,
  parseMinimumTime,
  timeLeftText,
} from './minimum-time';

it('formats the time as hours and minutes', () => {
  expect([15, 65, 180, 720].map(formatMinimumTime)).toEqual(['0:15', '1:05', '3:00', '12:00']);
});

it('reads one or two digits as hours, and more digits as hours and minutes', () => {
  let texts = ['3', '12', '3:00', '2:30', '230', '0230', '1200', '0:15', '015', ' 3 '];
  expect(texts.map(parseMinimumTime)).toEqual([180, 720, 180, 150, 150, 150, 720, 15, 15, 180]);
});

it('rejects other texts and times outside of the limits', () => {
  for (let text of [
    '',
    '0',
    '0:14',
    '12:01',
    '13',
    '2:60',
    '260',
    '2:5',
    '2,5',
    '-3',
    '12345',
    'h',
  ])
    expect(parseMinimumTime(text), text).toBeNull();
});

it('rounds the time left up and the time after the minimum time down', () => {
  let texts = [0, 1, 60, 10_739, 10_740, 10_799, 10_800, 10_859, 10_860, 11_520, 14_400];
  expect(texts.map((seconds) => timeLeftText(180, seconds))).toEqual([
    '3:00',
    '3:00',
    '2:59',
    '0:02',
    '0:01',
    '0:01',
    '+0:00',
    '+0:00',
    '+0:01',
    '+0:12',
    '+1:00',
  ]);
});

it('drops the seconds of the difference from the minimum time', () => {
  let durations = [6_900, 10_140, 10_740, 10_741, 10_800, 10_859, 10_860, 11_280, 14_400];
  expect(durations.map((seconds) => minimumTimeDifferenceText(180, seconds))).toEqual([
    '−1:05',
    '−0:11',
    '−0:01',
    '+0:00',
    '+0:00',
    '+0:00',
    '+0:01',
    '+0:08',
    '+1:00',
  ]);
});
