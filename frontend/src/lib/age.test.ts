import { expect, it } from 'vitest';

import { formatAge } from './age';

it.each([
  [0, '0 s'],
  [59.9, '59 s'],
  [60, '1 min'],
  [3599, '59 min'],
  [3600, '1 h'],
  [7300, '2 h'],
])('formats an age of %s seconds', (seconds, expected) => {
  expect(formatAge(seconds)).toBe(expected);
});
