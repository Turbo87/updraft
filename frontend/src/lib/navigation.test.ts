import { expect, it } from 'vitest';

import { navigationLabel } from './navigation';

it('shows the name of a traffic target, or its ID without a name', () => {
  let target = { type: 'traffic' as const, id: 'random:ABC123' };
  expect(navigationLabel({ target, trafficName: 'AB' })).toBe('AB');
  expect(navigationLabel({ target })).toBe('RANDOM ABC123');
});
