import type { Feature, FeatureCollection, Point, Position } from 'geojson';
import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { MercatorCoordinate } from 'maplibre-gl';

import { areAtSamePlace } from '#lib/navigation-target.js';
import { navigationLabel } from '#lib/navigation.js';
import { formatLegLength, legBetween, taskLegs, totalDistance } from '#lib/task/legs.js';
import { pointSymbol } from '#lib/task/points.js';
import { screenDistances } from './hit-radius';
import { routeCoordinates } from './task-route';
import { pixelsPerMeter } from './trail';

/** The radius of the circle of a task point without its white edge, in CSS pixels. */
export const POINT_CIRCLE_RADIUS = 15;
export const POINT_CIRCLE_EDGE = 3;

/** The radius of the dot of a leg without its edge, in CSS pixels. */
export const LEG_DOT_RADIUS = 8;
export const LEG_DOT_EDGE = 3;

/** The points below this distance in CSS pixels share one circle. Otherwise, one would hide the other. */
const SHARED_CIRCLE_DISTANCE = 20;

/** The dot of a leg does not show below this distance from a circle, in CSS pixels. It would touch it. */
const DOT_DISTANCE = 32;

/** Rounds a map zoom, so that a zoom gesture does not change the circles in each frame. */
export function circleZoom(zoom: number): number {
  return Math.round(zoom * 4) / 4;
}

/**
 * Groups the task points that share one circle at a map zoom, such as the start and the finish of a
 * closed task.
 *
 * Each group has the indexes of its points in the order of the task. The circle is at the first one.
 * The groups are in the order of their first points. They depend only on the `circleZoom()`, so that a
 * tap always finds the circles that the map shows.
 *
 * The point with the ID `markedId` shares a circle only with points at the same place, so that its
 * circle follows the finger past the others.
 */
export function pointGroups(
  points: TaskPoint[],
  zoom: number,
  markedId: number | null = null,
): number[][] {
  let route = routeCoordinates(points);
  let step = circleZoom(zoom);
  let groups: number[][] = [];
  for (let [index, position] of route.entries()) {
    let distance = SHARED_CIRCLE_DISTANCE / pixelsPerMeter(position[1], step);
    let group = groups.find(([first]) => {
      let pair = [points[first], points[index]];
      if (pair.some(({ id }) => id === markedId)) {
        return areAtSamePlace(pair[0].target, pair[1].target);
      }
      return legBetween(route[first], position).distanceMeters < distance;
    });
    if (group) group.push(index);
    else groups.push([index]);
  }
  return groups;
}

/**
 * Returns the circles of the task points at a map zoom.
 *
 * The property `symbol` has the roles of all points of the circle, such as `S/F`, and `name` has the
 * names of their waypoints. A free point has no name on the map. The circle of the point with the ID
 * `markedId` has the property `marked`.
 */
export function pointLabels(
  points: TaskPoint[],
  zoom: number,
  markedId: number | null = null,
): FeatureCollection<Point> {
  let route = routeCoordinates(points);
  let circles = pointGroups(points, zoom, markedId).map((group) => {
    let symbols = group.map((index) => pointSymbol(index, points.length));
    let names = group
      .map((index) => points[index].target)
      .filter(({ type }) => type === 'waypoint')
      .map((target) => navigationLabel({ target }));
    let marked = group.some((index) => points[index].id === markedId);
    return pointFeature(route[group[0]], {
      symbol: symbols.join('/'),
      name: [...new Set(names)].join(' / '),
      ...(marked && { marked }),
    });
  });
  return { type: 'FeatureCollection', features: circles };
}

/**
 * Returns a text in the middle of each leg. The property `text` has the length of the leg and its share
 * of the total distance. A leg between two points at the same place has no text.
 */
export function legLabels(
  points: TaskPoint[],
  zones: RuleSetZones,
  unit: DistanceUnit,
): FeatureCollection<Point> {
  let route = routeCoordinates(points);
  let legs = taskLegs(points, zones);
  let total = totalDistance(legs);
  let labels = legs.flatMap((leg, index) => {
    if (areAtSamePlace(points[index].target, points[index + 1].target)) return [];
    let position = middle(route[index], route[index + 1]);
    return [pointFeature(position, { text: formatLegLength(leg, total, unit) })];
  });
  return { type: 'FeatureCollection', features: labels };
}

/**
 * Returns the places of the dots that insert a point into a leg, in the middle of the legs. `leg` is
 * the index of the first point of the leg.
 *
 * A leg has no dot when the dot would touch a circle. When dots are nearly at the same place, only that
 * of the last leg shows, for example in the middle of an out-and-return task. As `pointGroups()`, the
 * dots depend only on the `circleZoom()`.
 */
export function legDots(points: TaskPoint[], zoom: number): { leg: number; position: Position }[] {
  let route = routeCoordinates(points);
  let circles = pointGroups(points, zoom).map(([first]) => route[first]);
  let areApart = (position: Position, others: Position[], distance: number) => {
    let pixels = screenDistances(position, circleZoom(zoom));
    return others.every((other) => pixels(other) >= distance);
  };
  let middles = route.slice(1).map((to, leg) => ({ leg, position: middle(route[leg], to) }));
  let dots = middles.filter(({ position }) => areApart(position, circles, DOT_DISTANCE));
  return dots.filter(({ position }, index) => {
    let later = dots.slice(index + 1).map((dot) => dot.position);
    return areApart(position, later, SHARED_CIRCLE_DISTANCE);
  });
}

/** Returns the `legDots()` as features without properties. */
export function legDotFeatures(points: TaskPoint[], zoom: number): FeatureCollection<Point> {
  let features = legDots(points, zoom).map(({ position }) => pointFeature(position, {}));
  return { type: 'FeatureCollection', features };
}

function pointFeature(
  coordinates: Position,
  properties: Record<string, string | boolean>,
): Feature<Point> {
  return { type: 'Feature', geometry: { type: 'Point', coordinates }, properties };
}

/** Returns the middle of the line that the map draws between two positions. */
function middle(from: [number, number], to: [number, number]): Position {
  let [a, b] = [from, to].map((position) => MercatorCoordinate.fromLngLat(position));
  return new MercatorCoordinate((a.x + b.x) / 2, (a.y + b.y) / 2).toLngLat().toArray();
}
