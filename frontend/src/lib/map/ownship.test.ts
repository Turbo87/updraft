import { expect, it } from 'vitest';

import { positionCoordinates } from './ownship';

it('orders coordinates as longitude then latitude for GeoJSON', () => {
  let position = { latitudeDegrees: 50.823, longitudeDegrees: 6.186 };
  expect(positionCoordinates(position)).toEqual([6.186, 50.823]);
});
