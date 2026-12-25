import type { BuddyColor } from '#lib/protocol/generated/BuddyColor.js';

import { expect, it } from 'vitest';

import { trafficRecord } from '#lib/traffic.fixture.js';
import { quickColors } from './quick-colors';

const ID = 'ABC123';

function buddy(buddyColor: BuddyColor) {
  return trafficRecord({ buddyColor });
}

it('starts with the first colors of the dialog without any buddies', () => {
  expect(quickColors({}, ID, null)).toEqual(['green', 'blue', 'yellow', 'violet']);
});

it('shows the own color and then the colors of the most buddies', () => {
  let records = {
    [ID]: buddy('grey'),
    DD0001: buddy('cyan'),
    DD0002: buddy('white'),
    DD0003: buddy('white'),
  };

  expect(quickColors(records, ID, 'grey')).toEqual(['grey', 'white', 'cyan', 'green']);
  expect(quickColors(records, ID, 'white')).toEqual(['white', 'cyan', 'green', 'blue']);
});

it('counts neither removed buddies nor the aircraft itself', () => {
  let records = {
    [ID]: buddy('red'),
    DD0001: trafficRecord({ lastBuddyColor: 'peach' }),
  };

  expect(quickColors(records, ID, 'pink')).toEqual(['pink', 'green', 'blue', 'yellow']);
});
