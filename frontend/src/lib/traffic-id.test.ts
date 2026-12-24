import { expect, it } from 'vitest';

import { formatTrafficId } from './traffic-id';

it('formats a canonical traffic ID for display', () => {
  expect(formatTrafficId('ABC123')).toBe('ABC123');
  expect(formatTrafficId('random:ABC123')).toBe('RANDOM ABC123');
});
