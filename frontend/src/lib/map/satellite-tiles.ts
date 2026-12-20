import type { Coordinates } from 'maplibre-gl';

/** The number of satellite tiles around the world, at zoom level 7. */
const COLUMNS = 2 ** 7;

/** Returns the corners of a satellite tile, clockwise from the north-west corner. */
export function tileCorners(x: number, y: number): Coordinates {
  let [west, east] = [longitude(x), longitude(x + 1)];
  let [north, south] = [latitude(y), latitude(y + 1)];
  return [
    [west, north],
    [east, north],
    [east, south],
    [west, south],
  ];
}

function longitude(x: number): number {
  return (x / COLUMNS) * 360 - 180;
}

function latitude(y: number): number {
  return (Math.atan(Math.sinh(Math.PI * (1 - (2 * y) / COLUMNS))) * 180) / Math.PI;
}
