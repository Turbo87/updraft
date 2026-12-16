import { describe, expect, it } from 'vitest';

import { takeoffMassFixture } from '#lib/load.fixture.js';
import { barSegments } from './mass-parts.js';

describe('barSegments()', () => {
  it('joins both persons and all tanks', () => {
    let { items } = takeoffMassFixture([
      { part: { type: 'secondPerson' }, kilograms: 70 },
      { part: { type: 'baggage' }, kilograms: 5 },
      { part: { type: 'water', tank: 'Wing' }, kilograms: 150 },
      { part: { type: 'water', tank: 'Tail' }, kilograms: 4 },
    ]);
    expect(barSegments(items).map(({ kilograms }) => kilograms)).toEqual([262.5, 155, 5, 154]);
  });
});
