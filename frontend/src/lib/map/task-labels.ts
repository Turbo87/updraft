import type { Feature, FeatureCollection, Point, Position } from 'geojson';
import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { MercatorCoordinate } from 'maplibre-gl';

import { areAtSamePlace } from '#lib/navigation-target.js';
import { navigationLabel } from '#lib/navigation.js';
import { formatLegLength, legBetween, taskLegs, totalDistance } from '#lib/task/legs.js';
import { pointSymbol } from '#lib/task/points.js';
import { routeCoordinates } from './task-route';
import { pixelsPerMeter } from './trail';

/** The radius of the circle of a task point without its white edge, in CSS pixels. */
export const POINT_CIRCLE_RADIUS = 15;
export const POINT_CIRCLE_EDGE = 3;

/** The points below this distance in CSS pixels share one circle. Otherwise, one would hide the other. */
const SHARED_CIRCLE_DISTANCE = 20;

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
 * The point with the ID `draggedId` shares a circle only with points at the same place, so that its
 * circle follows the finger past the others.
 */
export function pointGroups(
  points: TaskPoint[],
  zoom: number,
  draggedId: number | null = null,
): number[][] {
  let route = routeCoordinates(points);
  let step = circleZoom(zoom);
  let groups: number[][] = [];
  for (let [index, position] of route.entries()) {
    let distance = SHARED_CIRCLE_DISTANCE / pixelsPerMeter(position[1], step);
    let group = groups.find(([first]) => {
      let pair = [points[first], points[index]];
      if (pair.some(({ id }) => id === draggedId)) {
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
 * names of their waypoints. The circle of the point with the ID `draggedId` has the property `dragged`.
 */
export function pointLabels(
  points: TaskPoint[],
  zoom: number,
  draggedId: number | null = null,
): FeatureCollection<Point> {
  let route = routeCoordinates(points);
  let circles = pointGroups(points, zoom, draggedId).map((group) => {
    let symbols = group.map((index) => pointSymbol(index, points.length));
    let names = group
      .map((index) => points[index].target)
      .filter(({ type }) => type === 'waypoint')
      .map((target) => navigationLabel({ target }));
    let dragged = group.some((index) => points[index].id === draggedId);
    return pointFeature(route[group[0]], {
      symbol: symbols.join('/'),
      name: [...new Set(names)].join(' / '),
      ...(dragged && { dragged }),
    });
  });
  return { type: 'FeatureCollection', features: circles };
}

/**
 * Returns a text in the middle of each leg. The property `text` has the length of the leg and its share
 * of the total distance.
 */
export function legLabels(points: TaskPoint[], unit: DistanceUnit): FeatureCollection<Point> {
  let route = routeCoordinates(points);
  let legs = taskLegs(points);
  let total = totalDistance(legs);
  let labels = legs.flatMap((leg, index) => {
    if (leg.distanceMeters === 0) return [];
    let position = middle(route[index], route[index + 1]);
    return [pointFeature(position, { text: formatLegLength(leg, total, unit) })];
  });
  return { type: 'FeatureCollection', features: labels };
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
