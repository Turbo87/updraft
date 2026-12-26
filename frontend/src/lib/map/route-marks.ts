import type * as GeoJSON from 'geojson';
import type { WeglideFlight } from '#lib/client/index.js';
import type { FittedPoint, FittedRoute, MapArea } from './flight-route';

/** The text size of the labels, in CSS pixels. */
export const LABEL_SIZE = 14;
/** MapLibre breaks a longer line of a label. The width is in CSS pixels. */
export const MAX_LABEL_WIDTH = 112;
/** The height of a line, in CSS pixels. */
export const LABEL_LINE_HEIGHT = 16;
/** The average width of a character in the bold font. */
const CHARACTER_WIDTH = 7.5;

const MINUTE_MILLISECONDS = 60 * 1000;
/** A shorter flight has a mark each half hour. */
const MIN_HOURLY_MILLISECONDS = 150 * MINUTE_MILLISECONDS;

/** The smallest distances between the marks, in CSS pixels. */
const MIN_DISTANCE = { hourToTakeoff: 20, hourToGlider: 32, arrowToMark: 14, arrowToGlider: 40 };
/** The route at this distance on both sides of an arrow gives its direction, in CSS pixels. */
const ARROW_REACH = 12;
/** The distance between both sides is smaller at a sharp turn, where an arrow is not clear. */
const MIN_ARROW_SPAN = 21;

/** A box around its center. */
type Box = { x: number; y: number; width: number; height: number };

/**
 * The space for the ring of the glider, for the distance above it, and for the traffic label below
 * it. The numbers are CSS pixels from the glider.
 */
const GLIDER_BOXES: Box[] = [
  { x: 0, y: 0, width: 56, height: 56 },
  { x: 0, y: -39, width: 110, height: 24 },
  { x: 0, y: 32, width: 90, height: 18 },
];
/** The distance of a label from its mark, in CSS pixels. */
const LABEL_GAPS = { takeoff: [10], hour: [7] };
/** The takeoff also has places outside of the ring and the labels of a glider at this distance. */
const RETURNED_GAPS = [10, 32, 44];
const RETURNED_DISTANCE = 60;
/** MapLibre hides a label with less space to the next one, in CSS pixels. */
const LABEL_PADDING = 2;
/** A label can cover this part of the margin beside the map area, in CSS pixels. */
const MAX_OVERHANG = 20;

export type Takeoff = Pick<WeglideFlight, 'takeoffUnixMilliseconds' | 'airfield'>;

/** The places of a label around its mark, as the anchor of the text and a direction. */
const LABEL_PLACES = [
  { anchor: 'left', x: 1, y: 0 },
  { anchor: 'right', x: -1, y: 0 },
  { anchor: 'top', x: 0, y: 1 },
  { anchor: 'bottom', x: 0, y: -1 },
  // The corners are less clear, so they are only better when the label covers less of the route.
  { anchor: 'top-left', x: 0.7, y: 0.7 },
  { anchor: 'top-right', x: -0.7, y: 0.7 },
  { anchor: 'bottom-left', x: 0.7, y: -0.7 },
  { anchor: 'bottom-right', x: -0.7, y: -0.7 },
] as const;

type LabelProperties = {
  kind: 'takeoff' | 'hour';
  text: string;
  anchor: (typeof LABEL_PLACES)[number]['anchor'];
  /** The distance of the text from the mark to the right and to the bottom, in text sizes. */
  offset: [number, number];
};
type ArrowProperties = {
  kind: 'arrow';
  /** The direction of the flight, clockwise from north. */
  degrees: number;
};
export type RouteMarks = GeoJSON.FeatureCollection<
  GeoJSON.Point,
  LabelProperties | ArrowProperties
>;

/** A mark with a label, at the index of its point on the route. */
type Mark = { kind: LabelProperties['kind']; index: number; text: string };

/**
 * Returns the takeoff, the full hours in the time zone of the device, and an arrow between two of
 * them. A short flight has a mark each half hour.
 *
 * Each label is in the place around its mark where it covers the least of the route. The takeoff is
 * more important than the hours, so only an hour without a free place has no mark.
 */
export function routeMarks(
  { points, area }: FittedRoute,
  takeoff: Takeoff | null,
  locale: string,
): RouteMarks {
  let marks = [...takeoffMark(takeoff, locale), ...hourMarks(points, takeoff, locale)];
  let stops = [...new Set([0, ...marks.map(({ index }) => index), points.length - 1])];
  let arrows = stops.slice(1).flatMap((to, i) => arrowBetween(points, stops[i]!, to) ?? []);

  let glider = points.at(-1)!;
  let taken = [
    ...GLIDER_BOXES.map((box) => ({ ...box, x: glider.x + box.x, y: glider.y + box.y })),
    ...arrows.map(({ point }) => markBox(point)),
  ];
  let line = visiblePoints(points);
  let features: RouteMarks['features'] = arrows.map(({ point, degrees }) =>
    feature(point, { kind: 'arrow', degrees }),
  );
  for (let mark of marks) {
    let { kind, index, text } = mark;
    let point = points[index]!;
    let isHour = kind === 'hour';
    let otherMarks = marks.filter((other) => other !== mark);
    let obstacles = [...taken, ...otherMarks.map(({ index }) => markBox(points[index]!))];
    let returned = !isHour && distance(point, glider) < RETURNED_DISTANCE;
    let gaps = returned ? RETURNED_GAPS : LABEL_GAPS[kind];
    let { anchor, offset, box, free } = placeLabel(point, text, gaps, { line, obstacles, area });
    // The label of the takeoff can be above the circle.
    let hidden = taken.some((other) => overlaps(other, markBox(point)));
    if (isHour && (!free || hidden)) continue;
    taken.push(box);
    features.push(feature(point, { kind, text, anchor, offset }));
  }
  return { type: 'FeatureCollection', features };
}

type Surroundings = { line: FittedPoint[]; obstacles: Box[]; area: MapArea };

/** Returns the best place of a label. It is `free` in the map area without an obstacle. */
function placeLabel(
  point: FittedPoint,
  text: string,
  gaps: number[],
  { line, obstacles, area }: Surroundings,
) {
  let { width, height } = labelSize(text);
  let places = gaps.flatMap((gap, step) =>
    LABEL_PLACES.map(({ anchor, x, y }) => {
      let box = {
        x: point.x + x * gap + (Math.sign(x) * width) / 2,
        y: point.y + y * gap + (Math.sign(y) * height) / 2,
        width: width + 2 * LABEL_PADDING,
        height: height + 2 * LABEL_PADDING,
      };
      let outside =
        Math.abs(box.x - area.width / 2) + width / 2 > area.width / 2 + MAX_OVERHANG ||
        Math.abs(box.y - area.height / 2) + height / 2 > area.height / 2 + MAX_OVERHANG;
      let free = !outside && !obstacles.some((obstacle) => overlaps(box, obstacle));
      let covered = line.filter(({ x, y }) => overlaps(box, { x, y, width: 4, height: 4 }));
      let cost = covered.length + 1000 * step + (free ? 0 : 10_000) + (outside ? 100_000 : 0);
      let offset: [number, number] = [(x * gap) / LABEL_SIZE, (y * gap) / LABEL_SIZE];
      return { anchor, offset, box, free, cost };
    }),
  );
  return places.reduce((best, place) => (place.cost < best.cost ? place : best));
}

/**
 * Omits the points with almost the same place in the map area. Otherwise, the time on the ground and
 * the slow parts of the flight would count more than others.
 */
function visiblePoints(points: FittedPoint[]): FittedPoint[] {
  let visible = [points[0]!];
  for (let point of points) if (distance(visible.at(-1)!, point) > 3) visible.push(point);
  return visible;
}

function takeoffMark(takeoff: Takeoff | null, locale: string): Mark[] {
  if (!takeoff) return [];
  let time = timeFormat(locale).format(takeoff.takeoffUnixMilliseconds);
  let text = takeoff.airfield ? `${takeoff.airfield}\n${time}` : time;
  return [{ kind: 'takeoff', index: 0, text }];
}

function hourMarks(points: FittedPoint[], takeoff: Takeoff | null, locale: string): Mark[] {
  let [start, end] = [points[0]!, points.at(-1)!];
  let from = takeoff?.takeoffUnixMilliseconds ?? start.milliseconds;
  let minutes = end.milliseconds - from > MIN_HOURLY_MILLISECONDS ? 60 : 30;
  // Some time zones have a difference of 30 or 45 minutes, so the local time gives the full hours.
  let first = new Date(from);
  first.setMinutes((Math.floor(first.getMinutes() / minutes) + 1) * minutes, 0, 0);

  let format = timeFormat(locale);
  let marks: Mark[] = [];
  let index = 0;
  let time = first.getTime();
  for (; time < end.milliseconds; time += minutes * MINUTE_MILLISECONDS) {
    while (points[index]!.milliseconds < time) index += 1;
    let point = points[index]!;
    if (point.inGap || distance(point, end) < MIN_DISTANCE.hourToGlider) continue;
    if (takeoff && distance(point, start) < MIN_DISTANCE.hourToTakeoff) continue;
    marks.push({ kind: 'hour', index, text: format.format(time) });
  }
  return marks;
}

function timeFormat(locale: string): Intl.DateTimeFormat {
  return new Intl.DateTimeFormat(locale, { timeStyle: 'short' });
}

/** Returns an arrow near the middle between two marks, or `null` without a good place for it. */
function arrowBetween(points: FittedPoint[], from: number, to: number) {
  let toGlider = to === points.length - 1;
  for (let share of [0.5, 0.65, 0.35]) {
    let index = Math.round(from + share * (to - from));
    let point = points[index]!;
    if (point.inGap) continue;
    if (distance(point, points[from]!) < MIN_DISTANCE.arrowToMark) continue;
    let minDistance = toGlider ? MIN_DISTANCE.arrowToGlider : MIN_DISTANCE.arrowToMark;
    if (distance(point, points[to]!) < minDistance) continue;

    let isAway = (other: FittedPoint) => distance(point, other) > ARROW_REACH;
    let before = points.slice(0, index).findLast(isAway);
    let after = points.slice(index).find(isAway);
    if (!before || !after || distance(before, after) < MIN_ARROW_SPAN) continue;
    let radians = Math.atan2(after.x - before.x, before.y - after.y);
    return { point, degrees: ((radians * 180) / Math.PI + 360) % 360 };
  }
  return null;
}

/** Estimates the size of a label in CSS pixels. */
function labelSize(text: string): { width: number; height: number } {
  let widths = text.split('\n').map((line) => line.length * CHARACTER_WIDTH);
  let lines = widths.reduce((sum, width) => sum + Math.ceil(width / MAX_LABEL_WIDTH), 0);
  return {
    width: Math.min(MAX_LABEL_WIDTH, Math.max(...widths)),
    height: lines * LABEL_LINE_HEIGHT,
  };
}

function feature(
  { coordinates }: FittedPoint,
  properties: LabelProperties | ArrowProperties,
): RouteMarks['features'][number] {
  return { type: 'Feature', properties, geometry: { type: 'Point', coordinates } };
}

function distance(a: FittedPoint, b: FittedPoint): number {
  return Math.hypot(a.x - b.x, a.y - b.y);
}

/** Returns the space for the circle or the arrow at a point. */
function markBox({ x, y }: FittedPoint): Box {
  return { x, y, width: 10, height: 10 };
}

function overlaps(a: Box, b: Box): boolean {
  return (
    Math.abs(a.x - b.x) < (a.width + b.width) / 2 && Math.abs(a.y - b.y) < (a.height + b.height) / 2
  );
}
