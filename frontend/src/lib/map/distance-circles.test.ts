import type { Position } from 'geojson';
import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { MapView } from './distance-circles';

import { distance } from '@turf/distance';
import { MercatorCoordinate } from 'maplibre-gl';
import { expect, it } from 'vitest';

import { circleLabels, circleLines, distanceCircles } from './distance-circles';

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
 * A map without tilt that shows the ownship `x` and `y` pixels from its middle. The default is a phone
 * in portrait that follows the ownship.
 */
function mapView(camera: Camera = {}) {
  let { x = 0, y = 0, zoom = 11, bearing = 0, size = [390, 600], covered = [] } = camera;
  let worldSize = 512 * 2 ** zoom;
  let [cos, sin] = [Math.cos((bearing * Math.PI) / 180), Math.sin((bearing * Math.PI) / 180)];
  let origin = { x: size[0] / 2 + x, y: size[1] / 2 + y };

  function unproject([left, top]: Position): [number, number] {
    let [dx, dy] = [(left - origin.x) / worldSize, (top - origin.y) / worldSize];
    let place = new MercatorCoordinate(
      CENTER.x + dx * cos - dy * sin,
      CENTER.y + dx * sin + dy * cos,
    );
    return place.toLngLat().toArray();
  }

  function project([longitude, latitude]: Position): Position {
    let place = MercatorCoordinate.fromLngLat([longitude, latitude]);
    let [dx, dy] = [(place.x - CENTER.x) * worldSize, (place.y - CENTER.y) * worldSize];
    return [origin.x + dx * cos + dy * sin, origin.y - dx * sin + dy * cos];
  }

  function area([left, top, right, bottom]: Rectangle): [number, number][] {
    let corners = [
      [left, top],
      [right, top],
      [right, bottom],
      [left, bottom],
    ];
    return corners.map(unproject);
  }

  let view: MapView = {
    zoom,
    bearingDegrees: bearing,
    corners: area([0, 0, ...size]),
    labelArea: area([30, 20, size[0] - 30, size[1] - 20]),
    covered: covered.map(area),
  };
  return { view, project };
}

/** Returns the distances of the circles, and the places of their labels by the texts. */
function circles(view: MapView, unit: DistanceUnit = 'km', position = POSITION) {
  let circles = distanceCircles(position, unit, view);
  let labels = circleLabels(circles, unit).features.map(({ geometry, properties }) => {
    return [properties?.text, geometry.coordinates];
  });
  return {
    distances: circles.map(({ distance }) => distance),
    labels: Object.fromEntries(labels) as Record<string, Position>,
  };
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
  expect(circles(mapView({ zoom }).view, unit).distances).toEqual(expected);
});

it('shows a circle from a radius of 60 pixels', () => {
  // At 50° north, 2 km are 60 pixels at this zoom.
  let zoom = 10.56;
  expect(circles(mapView({ zoom }).view).distances).toContain(2);
  expect(circles(mapView({ zoom: zoom - 0.01 }).view).distances).not.toContain(2);
});

it('draws a closed circle at the distance from the ownship', () => {
  let ring = circleLines(POSITION, 'nm', [2]).features[0].geometry.coordinates;
  expect(ring.at(-1)).toEqual(ring[0]);
  for (let point of ring)
    expect(distance([6, 50], point, { units: 'meters' })).toBeCloseTo(3704, 5);
});

it.each([0, 60, 200])(
  'puts the label at the top of the circle with a bearing of %s°',
  (bearing) => {
    let { view, project } = mapView({ bearing });
    let [x, y] = project(circles(view).labels['5 km']);
    expect(x).toBeCloseTo(195, 0);
    expect(y).toBeCloseTo(300 - 203.6, 0);
  },
);

it('moves the label along the circle when its top is not visible', () => {
  // The radius is 203.6 pixels, and the label can be 80 pixels above the ownship.
  let { view, project } = mapView({ size: [700, 200] });
  let [x, y] = project(circles(view).labels['5 km']);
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
  let { view, project } = mapView({ covered });
  let label = project(circles(view).labels['5 km']);
  expect(label[0]).toBeCloseTo(x, 1);
  expect(label[1]).toBeCloseTo(300 - Math.sqrt(203.6 ** 2 - (x - 195) ** 2), 0);
});

it('finds the visible part in the lower half of a circle', () => {
  // The ownship is 100 pixels above the map.
  let { view, project } = mapView({ y: -400 });
  let [x, y] = project(circles(view).labels['5 km']);
  expect(y).toBeCloseTo(20, 1);
  expect(x).toBeCloseTo(195 - Math.sqrt(203.6 ** 2 - 120 ** 2), 0);
});

it('keeps the label in the visible part of a circle around an ownship outside the map', () => {
  // The circle of 100 km is about 16,300 pixels away and nearly straight on the map.
  let { view, project } = mapView({ x: -32_600, y: 10, zoom: 14 });
  let { labels } = circles(view);
  expect(Object.keys(labels)).toEqual(['100 km']);
  let [x, y] = project(labels['100 km']);
  expect(x).toBeGreaterThan(30);
  expect(x).toBeLessThan(360);
  expect(y).toBeCloseTo(20, 1);
});

it('shows a circle without a label when only its edge is on the map', () => {
  // The right end of the circle of 5 km is 10 pixels from the left side of the map.
  let { distances, labels } = circles(mapView({ x: -195 - 203.6 + 10 }).view);
  expect(distances).toContain(5);
  expect(labels).not.toHaveProperty('5 km');
});

it('shows no label for a circle that passes a corner of the label area', () => {
  // One straight part of this circle is longer than the map, and both of its ends are outside.
  let { distances, labels } = circles(mapView({ x: -11_774, y: 11_879, zoom: 14 }).view);
  expect(distances).toContain(50);
  expect(labels).not.toHaveProperty('50 km');
});

it('puts the label on the side of the antimeridian that the map shows', () => {
  let { view } = mapView();
  let across = (positions: [number, number][]) =>
    positions.map(([longitude, latitude]): [number, number] => [longitude - 186, latitude]);
  let shifted = { ...view, corners: across(view.corners), labelArea: across(view.labelArea) };
  let { labels } = circles(shifted, 'km', { ...POSITION, longitudeDegrees: 180 });
  expect(labels['5 km'][0]).toBeCloseTo(-180, 6);
});
