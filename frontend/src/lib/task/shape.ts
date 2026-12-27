import type { Position } from 'geojson';
import type { RuleSet } from '#lib/protocol/generated/RuleSet.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { routeCoordinates } from '#lib/map/task-route.js';
import { areAtSamePlace } from '#lib/navigation-target.js';
import { m } from '#lib/paraglide/messages.js';
import { legBetween } from './legs.js';
import { isClosed } from './points.js';

/** The part of a leg by which the way through a start on this leg can be longer. */
const START_DETOUR = 0.03;

type RacingRuleSet = Exclude<RuleSet, 'aat'>;
type TriangleShape = 'triangle' | 'dmstTriangle' | 'faiTriangle';

/** The shape of a racing task. A task without a named shape is `other`. */
export type TaskShape = TriangleShape | 'goalFlight' | 'outAndReturn' | 'quadrilateral' | 'other';

/**
 * Finds the shape of a racing task with at least two points from the places of its points.
 *
 * In a closed task with three turnpoints, the start can be a corner of a quadrilateral, or a place
 * beside a triangle between the turnpoints. It is the triangle when the start is on the leg from the last
 * to the first turnpoint, or when the task is not a quadrilateral and the triangle meets the rule of the
 * DMSt or the FAI. Both rules count only the legs between the turnpoints and do not limit the place of
 * the start.
 */
export function taskShape(points: TaskPoint[], ruleSet: RacingRuleSet): TaskShape {
  if (points.length === 2) return 'goalFlight';
  if (!isClosed(points)) return 'other';

  let places = points.filter(
    ({ target }, index) => index === 0 || !areAtSamePlace(points[index - 1].target, target),
  );
  // The finish is at the place of the start, so it is not another corner.
  let corners = routeCoordinates(places).slice(0, -1);
  if (corners.length === 2) return 'outAndReturn';
  if (corners.length === 3) return triangleShape(sideLengths(corners));
  if (corners.length !== 4) return 'other';

  let [start, first, second, third] = corners;
  let triangle = triangleShape(sideLengths([first, second, third]));
  let throughStart = distance(third, start) + distance(start, first);
  if (throughStart <= (1 + START_DETOUR) * distance(third, first)) return triangle;
  if (isConvex(corners) || (ruleSet === 'dmst' && hasTwoTriangles(corners))) return 'quadrilateral';
  return triangle === 'triangle' ? 'other' : triangle;
}

/**
 * Finds the rule that a triangle with these three sides in meters meets. A triangle that meets the
 * rule of the FAI also meets that of the DMSt.
 *
 * Both rules accept a shortest side of at least 28 % of the total. In a large triangle, it is also
 * sufficient that the shortest side has at least 25 % and the longest at most 45 %. A triangle is large
 * from 500 km for the DMSt (4.1.5.1) and from 750 km for the FAI (Sporting Code Section 3, 3.1.8).
 */
export function triangleShape(sides: number[]): TriangleShape {
  if (meetsBasicRule(sides)) return 'faiTriangle';
  if (!meetsLargeTriangleRule(sides)) return 'triangle';
  return total(sides) >= 750_000 ? 'faiTriangle' : 'dmstTriangle';
}

/** Tells whether the shortest side has at least 28 % of the total. */
function meetsBasicRule(sides: number[]): boolean {
  return total(sides) > 0 && 100 * Math.min(...sides) >= 28 * total(sides);
}

/** Tells whether a triangle meets the rule of the DMSt for triangles from 500 km. */
function meetsLargeTriangleRule(sides: number[]): boolean {
  let sum = total(sides);
  let isInRange = (side: number) => 100 * side >= 25 * sum && 100 * side <= 45 * sum;
  return sum >= 500_000 && sides.every(isInRange);
}

/** Tells whether the route turns to the same side at each corner. */
function isConvex(corners: Position[]): boolean {
  let turns = corners.map((corner, index) =>
    side(corner, corners.at(index - 1)!, corners[(index + 1) % corners.length]),
  );
  return turns.every((turn) => turn > 0) || turns.every((turn) => turn < 0);
}

/**
 * Tells whether four corners make a quadrilateral of the DMSt (4.1.5.2): two triangles that share a
 * side, do not cover each other, and meet the same rule for triangles. One of the corners can point
 * inwards.
 */
function hasTwoTriangles([start, first, second, third]: Position[]): boolean {
  let splits = [
    [start, first, second, third],
    [first, second, third, start],
  ];
  return splits.some(([a, b, c, d]) => {
    let triangles = [sideLengths([a, b, c]), sideLengths([a, c, d])];
    let isApart = side(a, c, b) * side(a, c, d) < 0;
    return (
      isApart && [meetsBasicRule, meetsLargeTriangleRule].some((rule) => triangles.every(rule))
    );
  });
}

/**
 * Tells on which side of the line from `from` to `to` another place is. The result is positive on the
 * right, negative on the left, and 0 on the line.
 */
function side(from: Position, to: Position, other: Position): number {
  let [line, bearing] = [to, other].map((place) => legBetween(from, place).bearingDegrees);
  return Math.sin(((bearing - line) * Math.PI) / 180);
}

/** Returns the lengths of the sides of a triangle in meters. */
function sideLengths([a, b, c]: Position[]): number[] {
  return [distance(a, b), distance(b, c), distance(c, a)];
}

function distance(from: Position, to: Position): number {
  return legBetween(from, to).distanceMeters;
}

function total(sides: number[]): number {
  return sides.reduce((sum, length) => sum + length, 0);
}

const SHAPE_NAMES: Record<Exclude<TaskShape, 'other'>, () => string> = {
  goalFlight: m.task_goal_flight,
  outAndReturn: m.task_out_and_return,
  triangle: m.task_triangle,
  dmstTriangle: m.task_dmst_triangle,
  faiTriangle: m.task_fai_triangle,
  quadrilateral: m.task_quadrilateral,
};

/**
 * Returns the name of the shape of a task with at least two points, such as `Triangle`. Without a named
 * shape, it returns the number of turnpoints, and for an AAT always the number of areas.
 */
export function shapeText(points: TaskPoint[], ruleSet: RuleSet): string {
  let count = points.length - 2;
  if (ruleSet === 'aat') return m.task_areas({ count });
  let shape = taskShape(points, ruleSet);
  return shape === 'other' ? m.task_turnpoints({ count }) : SHAPE_NAMES[shape]();
}
