import type { CenterOfGravity } from '#lib/protocol/generated/CenterOfGravity.js';
import type { CenterOfGravityPoint } from '#lib/protocol/generated/CenterOfGravityPoint.js';

import { JS3_LIMITS } from './aircraft.fixture.js';

type Known = Extract<CenterOfGravity, { type: 'known' }>;

/** Returns a point with limits from 270 to 398 mm. */
function point(kilograms: number, armMeters: number, forwardMeters = 0.27): CenterOfGravityPoint {
  return { kilograms, armMeters, range: { forwardMeters, aftMeters: 0.398 } };
}

/**
 * Returns the center of gravity of a JS3 with full water tanks. The tail tank is empty first, so a
 * dump moves the center of gravity forward and then aft.
 */
export function centerOfGravityFixture(values: Partial<Known> = {}): Known {
  let current = point(560, 0.34, 0.306);
  let end = point(400, 0.394);
  let path = [
    current,
    point(540, 0.3245, 0.3015),
    point(520, 0.3195, 0.297),
    point(480, 0.341, 0.288),
    point(440, 0.366, 0.279),
    end,
  ];
  return {
    type: 'known',
    current,
    problem: null,
    limits: JS3_LIMITS,
    dump: { path, end, problem: null },
    ...values,
  };
}
