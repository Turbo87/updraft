import type { Position } from 'geojson';
import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { ScreenArea } from './distance-circles';

import { distance as turfDistance } from '@turf/distance';
import { MercatorCoordinate } from 'maplibre-gl';
import { expect, it } from 'vitest';

import { circleOffsets, labelPosition, visibleDistances } from './distance-circles';

const POSITION = { latitudeDegrees: 50, longitudeDegrees: 6 };
const CENTER = MercatorCoordinate.fromLngLat([6, 50]);

/** The left, top, right, and bottom side of a rectangle on the screen. */
type Rectangle = [number, number, number, number];
type Camera = {
  x?: number;
  y?: number;
  zoom?: number;
  bearing?: number;
  size?: [number, number];
  covered?: Rectangle[];
};

/**
 * Returns the distances of the visible circles, and the places of their labels on the screen by the
 * distances.
 *
 * The map has no tilt, and it shows the ownship `x` and `y` pixels from its middle. The default is a
 * phone in portrait that follows the ownship.
 */
function circles(camera: Camera = {}, unit: DistanceUnit = 'km') {
  let { x = 0, y = 0, zoom = 11, bearing = 0, size = [390, 600], covered = [] } = camera;
  let worldSize = 512 * 2 ** zoom;
  let [cos, sin] = [Math.cos((bearing * Math.PI) / 180), Math.sin((bearing * Math.PI) / 180)];
  let origin = { x: size[0] / 2 + x, y: size[1] / 2 + y };

  function unproject(left: number, top: number): Position {
    let [dx, dy] = [(left - origin.x) / worldSize, (top - origin.y) / worldSize];
    let place = new MercatorCoordinate(
      CENTER.x + dx * cos - dy * sin,
      CENTER.y + dx * sin + dy * cos,
    );
    return place.toLngLat().toArray();
  }

  function label(distance: number) {
    let offsets = circleOffsets(POSITION.latitudeDegrees, distance, unit, bearing);
    let pointAt = (index: number) => {
      let [dx, dy] = [offsets[2 * index] * worldSize, offsets[2 * index + 1] * worldSize];
      return { x: origin.x + dx * cos + dy * sin, y: origin.y - dx * sin + dy * cos, scale: 1 };
    };
    let area = { left: 30, top: 20, right: size[0] - 30, bottom: size[1] - 20 };
    return labelPosition(pointAt, { area, covered: covered.map(screenArea) });
  }

  let corners = [0, size[0]].flatMap((x) => [0, size[1]].map((y) => unproject(x, y)));
  let distances = visibleDistances(POSITION, unit, zoom, corners);
  let labels = new Map(distances.map((distance) => [distance, label(distance)]));
  return { distances, labels };
}

function screenArea([left, top, right, bottom]: Rectangle): ScreenArea {
  return { left, top, right, bottom };
}

it.each<[number, DistanceUnit, number[]]>([
  [4, 'km', [200, 500]],
  [8, 'km', [20, 50]],
  [10, 'km', [5, 10]],
  [10, 'nm', [2, 5]],
  [10, 'mi', [2, 5, 10]],
  [14, 'km', [0.5, 1]],
  [18, 'km', []],
])('shows the circles that the map has space for at zoom %s in %s', (zoom, unit, expected) => {
  expect(circles({ zoom }, unit).distances).toEqual(expected);
});

it('shows a circle from a radius of 60 pixels', () => {
  // At 50° north, 2 km are 60 pixels at this zoom.
  let zoom = 10.56;
  expect(circles({ zoom }).distances).toContain(2);
  expect(circles({ zoom: zoom - 0.01 }).distances).not.toContain(2);
});

it('returns a closed circle at the distance from the ownship', () => {
  let offsets = circleOffsets(POSITION.latitudeDegrees, 2, 'nm', 90);
  expect(offsets).toHaveLength(2 * 181);
  expect(offsets.slice(-2)).toEqual(offsets.slice(0, 2));
  // The first point is in the east.
  expect(offsets[0]).toBeGreaterThan(0);
  for (let index = 0; index < offsets.length; index += 2) {
    let place = new MercatorCoordinate(CENTER.x + offsets[index], CENTER.y + offsets[index + 1]);
    let point = place.toLngLat().toArray();
    expect(turfDistance([6, 50], point, { units: 'meters' })).toBeCloseTo(3704, 2);
  }
});

it.each([0, 60, 200])(
  'puts the label at the top of the circle with a bearing of %s°',
  (bearing) => {
    let { x, y } = circles({ bearing }).labels.get(5)!;
    expect(x).toBeCloseTo(195, 0);
    expect(y).toBeCloseTo(300 - 203.6, 0);
  },
);

it('moves the label along the circle when its top is not visible', () => {
  // The radius is 203.6 pixels, and the label can be 80 pixels above the ownship.
  let { x, y } = circles({ size: [700, 200] }).labels.get(5)!;
  expect(y).toBeCloseTo(20, 1);
  expect(x).toBeCloseTo(350 - Math.sqrt(203.6 ** 2 - 80 ** 2), 0);
});

it.each<{ covered: Rectangle[]; x: number }>([
  { covered: [[150, 80, 200, 110]], x: 200 },
  { covered: [[180, 80, 250, 110]], x: 180 },
  // The second area starts inside the first one.
  {
    covered: [
      [200, 80, 260, 110],
      [100, 80, 210, 110],
    ],
    x: 260,
  },
])('moves the label along the circle out of the areas $covered', ({ covered, x }) => {
  // The top of the circle is at 195, 96.
  let label = circles({ covered }).labels.get(5)!;
  expect(label.x).toBeCloseTo(x, 1);
  expect(label.y).toBeCloseTo(300 - Math.sqrt(203.6 ** 2 - (x - 195) ** 2), 0);
});

it('finds the visible part in the lower half of a circle', () => {
  // The ownship is 100 pixels above the map.
  let { x, y } = circles({ y: -400 }).labels.get(5)!;
  expect(y).toBeCloseTo(20, 1);
  expect(x).toBeCloseTo(195 - Math.sqrt(203.6 ** 2 - 120 ** 2), 0);
});

it('keeps the label in the visible part of a circle around an ownship outside the map', () => {
  // The circle of 100 km is about 16,300 pixels away and nearly straight on the map.
  let { labels } = circles({ x: -32_600, y: 10, zoom: 14 });
  let labeled = [...labels].filter(([, label]) => label !== null);
  expect(labeled.map(([distance]) => distance)).toEqual([100]);
  let { x, y } = labels.get(100)!;
  expect(x).toBeGreaterThan(30);
  expect(x).toBeLessThan(360);
  expect(y).toBeCloseTo(20, 1);
});

it('shows a circle without a label when only its edge is on the map', () => {
  // The right end of the circle of 5 km is 10 pixels from the left side of the map.
  let { distances, labels } = circles({ x: -195 - 203.6 + 10 });
  expect(distances).toContain(5);
  expect(labels.get(5)).toBeNull();
});

it('shows no label for a circle that passes a corner of the label area', () => {
  // One straight part of this circle is longer than the map, and both of its ends are outside.
  let { distances, labels } = circles({ x: -11_774, y: 11_879, zoom: 14 });
  expect(distances).toContain(50);
  expect(labels.get(50)).toBeNull();
});

it('puts no label at a part of the circle that is behind the camera', () => {
  let area = { left: 0, top: 0, right: 100, bottom: 100 };
  // Only the point opposite of the first one is in front of the camera, and a line needs two.
  let pointAt = (index: number) => (index === 90 ? { x: 50, y: 50, scale: 1 } : null);
  expect(labelPosition(pointAt, { area, covered: [] })).toBeNull();
});
