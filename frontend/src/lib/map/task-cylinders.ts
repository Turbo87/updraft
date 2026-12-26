import type { Position } from 'geojson';

import { circleRing } from '#lib/geographic-position.js';

// The display uses a spherical approximation. Crossing detection uses WGS84 in the core.
export function taskCylinder(center: Position): Position[] {
  return circleRing(center, 500, 64);
}
