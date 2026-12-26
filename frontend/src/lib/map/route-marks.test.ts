import type { FittedPoint, FittedRoute } from './flight-route';
import type { Takeoff } from './route-marks';

import { afterEach, expect, it, vi } from 'vitest';

import { LABEL_SIZE, routeMarks } from './route-marks';

afterEach(() => vi.unstubAllEnvs());

const AREA = { width: 300, height: 300 };

/** Returns the Unix time of a local time on the test day. */
function local(hour: number, minute = 0): number {
  return new Date(2026, 6, 4, hour, minute).getTime();
}

/**
 * Returns a route between places at a local time, with a point each minute. The coordinates are the
 * place in the map area.
 */
function route(...places: [time: number, x: number, y: number][]): FittedRoute {
  let points: FittedPoint[] = [];
  for (let [index, [end, toX, toY]] of places.entries()) {
    let [start, fromX, fromY] = places[index - 1] ?? [end, toX, toY];
    for (
      let time = start;
      time < end || (time === end && end === places.at(-1)![0]);
      time += 60_000
    ) {
      let share = end > start ? (time - start) / (end - start) : 0;
      let [x, y] = [fromX + share * (toX - fromX), fromY + share * (toY - fromY)];
      points.push({ milliseconds: time, coordinates: [x, y], inGap: false, x, y });
    }
  }
  return { points, zoom: 8, area: AREA };
}

const TAKEOFF: Takeoff = { takeoffUnixMilliseconds: local(12, 14), airfield: 'Unterwössen' };

/** Returns the properties and the place of each mark, with rounded numbers. */
function marks(route: FittedRoute, takeoff: Takeoff | null = TAKEOFF, locale = 'de') {
  return routeMarks(route, takeoff, locale).features.map(({ geometry, properties }) => {
    let place = geometry.coordinates.map(Math.round);
    if (properties.kind === 'arrow') return ['arrow', Math.round(properties.degrees), ...place];
    return [properties.kind, properties.text, properties.anchor, ...place];
  });
}

function hours(route: FittedRoute, takeoff: Takeoff | null = TAKEOFF): string[] {
  let { features } = routeMarks(route, takeoff, 'de');
  return features.flatMap(({ properties }) => (properties.kind === 'hour' ? properties.text : []));
}

it('marks the takeoff, the full hours, and the direction between them', () => {
  let flight = route([local(12, 14), 280, 100], [local(15, 14), 10, 100]);

  expect(marks(flight)).toEqual([
    ['arrow', 270, 246, 100],
    ['arrow', 270, 166, 100],
    ['arrow', 270, 66, 100],
    ['takeoff', 'Unterwössen\n12:14', 'top-right', 280, 100],
    ['hour', '13:00', 'bottom', 211, 100],
    ['hour', '14:00', 'top', 121, 100],
  ]);
});

it('marks each half hour of a short flight', () => {
  let flight = (end: number) => route([local(12, 14), 280, 100], [end, 10, 100]);

  expect(hours(flight(local(14, 44)))).toEqual(['12:30', '13:00', '13:30', '14:00']);
  expect(hours(flight(local(14, 45)))).toEqual(['13:00', '14:00']);
});

it('has no hours at the takeoff, at the glider, and in a gap', () => {
  let flight = route([local(12), 290, 100], [local(17, 6), 10, 100]);
  expect(hours(flight, null)).toEqual(['13:00', '14:00', '15:00', '16:00']);

  let takeoff = { ...TAKEOFF, takeoffUnixMilliseconds: local(12, 45) };
  let nearTakeoff = route(
    [local(12, 45), 290, 100],
    [local(13), 275, 100],
    [local(16, 1), 60, 100],
  );
  expect(hours(nearTakeoff, takeoff)).toEqual(['14:00', '15:00']);

  for (let point of flight.points) {
    point.inGap = point.milliseconds > local(13, 30) && point.milliseconds < local(15, 30);
  }
  expect(hours(flight, null)).toEqual(['13:00', '16:00']);
});

it('marks the full hours of a time zone with a difference of 45 minutes', () => {
  vi.stubEnv('TZ', 'Asia/Kathmandu');
  let flight = route([local(12, 14), 280, 100], [local(15, 14), 10, 100]);
  expect(hours(flight, null)).toEqual(['13:00', '14:00']);
});

it('puts the labels beside the route and inside the map area', () => {
  // The route goes north along the right edge, and then along the top to the west.
  let corner = route([local(12, 14), 290, 300], [local(14, 14), 290, 40], [local(16, 14), 20, 40]);
  let anchors = marks(corner).flatMap(([kind, text, anchor]) =>
    kind === 'arrow' ? [] : [[text, anchor]],
  );

  expect(anchors).toEqual([
    ['Unterwössen\n12:14', 'right'],
    ['13:00', 'right'],
    ['14:00', 'right'],
    ['15:00', 'top'],
  ]);
});

/** Returns the anchor and the offset of the takeoff label in pixels. */
function takeoffPlace(route: FittedRoute) {
  let places = routeMarks(route, TAKEOFF, 'de').features.flatMap(({ properties }) =>
    properties.kind === 'takeoff'
      ? [[properties.anchor, ...properties.offset.map((size) => size * LABEL_SIZE)]]
      : [],
  );
  return places[0];
}

it('puts the airfield beside the ring of a glider that came back', () => {
  let back = route([local(12, 14), 150, 100], [local(14), 150, 250], [local(16), 150, 102]);
  expect(takeoffPlace(back)).toEqual(['left', 32, 0]);
});

it('omits an hour below the label of the takeoff', () => {
  // Only the right side has space for the airfield, and the glider is there at 13:00.
  let flight = route([local(12, 14), 0, 0], [local(13), 30, 14], [local(16), 0, 200]);
  expect(takeoffPlace(flight)).toEqual(['left', 10, 0]);
  expect(hours(flight)).toEqual(['14:00', '15:00']);
});

it('omits an hour without space for its label', () => {
  let north = route([local(12), 0, 300], [local(17), 0, 100]);
  // The arrows are above and below the marks, and the map has no space beside them.
  expect(hours({ ...north, area: { ...AREA, width: 0 } }, null)).toEqual([]);
  expect(hours(north, null)).toEqual(['13:00', '14:00', '15:00']);
});

it('keeps the space that MapLibre needs between two labels', () => {
  // The text of a label is 16 pixels high.
  let close = route(
    [local(12), 50, 200],
    [local(13), 50, 150],
    [local(14), 50, 133],
    [local(17), 50, 0],
  );
  let anchors = marks({ ...close, area: { width: 50, height: 200 } }, null).flatMap(
    ([kind, text, anchor]) => (kind === 'hour' ? [[text, anchor]] : []),
  );
  expect(anchors.slice(0, 2)).toEqual([
    ['13:00', 'right'],
    ['15:00', 'right'],
  ]);
});

it('shows the time of the takeoff without an airfield, and no takeoff that is not known', () => {
  let flight = route([local(12, 14), 280, 100], [local(15, 14), 10, 100]);

  expect(marks(flight, { ...TAKEOFF, airfield: null })).toContainEqual([
    'takeoff',
    '12:14',
    'top',
    280,
    100,
  ]);
  let kinds = marks(flight, null).map(([kind]) => kind);
  expect(kinds).toEqual(['arrow', 'arrow', 'arrow', 'hour', 'hour']);
  let short = route([local(12, 1), 280, 100], [local(12, 29), 10, 100]);
  expect(marks(short, null)).toEqual([['arrow', 270, 145, 100]]);
});

it('has no arrow in a gap or at a sharp turn', () => {
  let turn = route(
    [local(12, 14), 141, 100],
    [local(12, 45), 100, 100],
    [local(12, 52), 109, 102],
    [local(13), 200, 104],
  );
  let arrows = (flight: FittedRoute) => marks(flight, null).filter(([kind]) => kind === 'arrow');
  expect(arrows(turn)).toEqual([]);

  let flight = route([local(12), 10, 100], [local(15), 280, 100]);
  expect(arrows(flight).length).toBe(3);
  for (let point of flight.points) point.inGap = point.milliseconds > local(12);
  expect(arrows(flight)).toEqual([]);
});

it('moves an arrow out of a gap in the middle', () => {
  let flight = route([local(12), 10, 100], [local(12, 29), 280, 100]);
  for (let point of flight.points) {
    point.inGap = point.milliseconds > local(12, 10) && point.milliseconds < local(12, 17);
  }
  expect(marks(flight, null)).toEqual([['arrow', 90, 187, 100]]);
});

it('uses the time format of the language', () => {
  let flight = route([local(12, 14), 280, 100], [local(15, 14), 10, 100]);
  let texts = marks(flight, TAKEOFF, 'en').map(([, text]) => text);
  expect(texts).toContainEqual(expect.stringMatching(/^Unterwössen\n12:14\sPM$/));
});
