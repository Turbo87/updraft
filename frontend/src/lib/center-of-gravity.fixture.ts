import type { CenterOfGravity } from '#lib/protocol/generated/CenterOfGravity.js';
import type { CenterOfGravityPoint } from '#lib/protocol/generated/CenterOfGravityPoint.js';
import type { CenterOfGravityStatus } from '#lib/protocol/generated/CenterOfGravityStatus.js';

import { JS3_LIMITS } from './aircraft.fixture.js';

type Known = Extract<CenterOfGravity, { type: 'known' }>;

type Values = Partial<Known> & {
  /** The status of the current point. */
  status?: CenterOfGravityStatus;
  /** The status after the water dump. */
  endStatus?: CenterOfGravityStatus;
  pathStatus?: CenterOfGravityStatus | null;
};

/** Returns a point with the aft limit of 398 mm and the aft 25 % as the caution zone. */
function point(kilograms: number, armMeters: number, forwardMeters = 0.27): CenterOfGravityPoint {
  let aftMeters = 0.398;
  let cautionMeters = aftMeters - (aftMeters - forwardMeters) / 4;
  let range = { forwardMeters, cautionMeters, aftMeters };
  return { kilograms, armMeters, range, status: armMeters < cautionMeters ? 'within' : 'caution' };
}

/**
 * Returns the center of gravity of a JS3 with full water tanks. The tail tank is empty first, so a
 * dump moves the center of gravity forward and then aft, into the caution zone.
 */
export function centerOfGravityFixture({
  status = 'within',
  endStatus = 'caution',
  pathStatus = null,
  ...values
}: Values = {}): Known {
  let current = { ...point(560, 0.34, 0.306), status };
  let end = { ...point(400, 0.394), status: endStatus };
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
    limits: JS3_LIMITS,
    dump: { path, end, pathStatus },
    ...values,
  };
}
