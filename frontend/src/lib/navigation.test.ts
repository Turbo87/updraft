import { expect, it } from 'vitest';

import { navigationLabel } from './navigation';

it('shows the ID of a traffic target without a name', () => {
  let label = (id: string) => navigationLabel({ target: { type: 'traffic', id }, traffic: null });
  expect(label('ABC123')).toBe('ABC123');
  expect(label('random:ABC123')).toBe('random:ABC123');
});
