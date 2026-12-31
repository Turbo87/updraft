import { expect, it } from 'vitest';

import { edgeDistance } from './edge-distance';

const SQUARE = [
  { x: 0, y: 0 },
  { x: 10, y: 0 },
  { x: 10, y: 10 },
  { x: 0, y: 10 },
  { x: 0, y: 0 },
];
const HOLE = SQUARE.map(({ x, y }) => ({ x: 4 + x / 5, y: 4 + y / 5 }));

it.each([
  { place: { x: 5, y: -3 }, distance: 3, name: 'beside a line' },
  { place: { x: 13, y: 14 }, distance: 5, name: 'beside a corner' },
  { place: { x: 10, y: 7 }, distance: 0, name: 'on a line' },
  { place: { x: 5, y: 3 }, distance: 1, name: 'near a hole' },
])('measures from a place $name', ({ place, distance }) => {
  expect(edgeDistance([SQUARE, HOLE], place)).toBeCloseTo(distance);
});

it('is infinite without an edge', () => {
  expect(edgeDistance([], { x: 0, y: 0 })).toBe(Infinity);
});

it('supports two equal places of a line', () => {
  expect(edgeDistance([[SQUARE[0], SQUARE[0]]], { x: 3, y: 4 })).toBe(5);
});
