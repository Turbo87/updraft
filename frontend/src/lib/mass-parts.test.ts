import { describe, expect, it } from 'vitest';

import { takeoffMassFixture } from '#lib/load.fixture.js';
import { barSegments } from './mass-parts.js';

describe('barSegments()', () => {
  it('joins the parts with the same color', () => {
    let { items } = takeoffMassFixture([
      { part: { type: 'equipment', name: 'Fin battery' }, kilograms: 2.7 },
      { part: { type: 'trimBallast', name: 'Nose' }, kilograms: 5 },
      { part: { type: 'secondPerson' }, kilograms: 70 },
      { part: { type: 'baggage' }, kilograms: 5 },
      { part: { type: 'fuel' }, kilograms: 15.2 },
      { part: { type: 'water', tank: 'Wing' }, kilograms: 150 },
      { part: { type: 'water', tank: 'Tail' }, kilograms: 4 },
    ]);
    expect(barSegments(items).map(({ kilograms }) => kilograms)).toEqual([
      262.5, 7.7, 155, 5, 15.2, 154,
    ]);
  });
});
