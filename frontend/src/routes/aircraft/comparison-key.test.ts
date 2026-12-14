import { expect, it } from 'vitest';

import { comparisonKey } from './comparison-key';

it('ignores case, hyphens, spaces, and accents', () => {
  expect(comparisonKey(' d-KxXl ')).toBe('dkxxl');
  expect(comparisonKey('Glasflügel')).toBe('glasflugel');
});
