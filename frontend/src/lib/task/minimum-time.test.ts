import { expect, it } from 'vitest';

import { formatMinimumTime, parseMinimumTime } from './minimum-time';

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
