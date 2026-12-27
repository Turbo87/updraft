import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';

import { Geodesic } from 'geographiclib-geodesic';
import { describe, expect, it, onTestFinished } from 'vitest';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { shapeText, taskShape, triangleShape } from './shape';

type Place = [east: number, north: number];

/** Returns task points at these places, in kilometers from a place in Germany. */
function task(...places: Place[]): TaskPoint[] {
  return places.map(([east, north], id) => {
    let bearing = (Math.atan2(east, north) * 180) / Math.PI;
    let { lat2, lon2 } = Geodesic.WGS84.Direct(51, 9, bearing, Math.hypot(east, north) * 1000);
    let position = { latitudeDegrees: lat2!, longitudeDegrees: lon2! };
    return {
      id,
      target: { type: 'waypoint', name: `Point ${id}`, elevationMeters: 0, ...position },
    };
  });
}

/** Returns the shape of a racing task that starts and ends at the first place. */
function closedShape(...places: Place[]) {
  return taskShape(task(...places, places[0]), 'racing');
}

describe('taskShape()', () => {
  it('finds the shape of a task with up to two turnpoints', () => {
    expect(taskShape(task([0, 0], [100, 0]), 'racing')).toBe('goalFlight');
    expect(closedShape([0, 0], [100, 0])).toBe('outAndReturn');
    expect(closedShape([0, 0], [100, 0], [50, 80])).toBe('faiTriangle');
    expect(closedShape([0, 0], [100, 0], [50, 20])).toBe('triangle');
  });

  it('has no name for an open task with turnpoints and for more than three turnpoints', () => {
    expect(taskShape(task([0, 0], [100, 0], [50, 80]), 'racing')).toBe('other');
    expect(taskShape(task([0, 0], [100, 0], [50, 80], [1, 0]), 'racing')).toBe('other');
    expect(closedShape([0, 0], [100, 0], [120, 50], [50, 80], [-20, 50])).toBe('other');
    // Two laps of a triangle.
    let lap: Place[] = [
      [0, 0],
      [100, 0],
      [50, 80],
    ];
    expect(closedShape(...lap, ...lap)).toBe('other');
  });

  it('counts points at the same place that follow each other as one', () => {
    expect(closedShape([0, 0], [0, 0], [100, 0])).toBe('outAndReturn');
    expect(closedShape([0, 0], [100, 0], [100, 0], [50, 80])).toBe('faiTriangle');
    expect(closedShape([0, 0], [0, 0])).toBe('other');
  });

  it('is a triangle when the start is on a leg, with a detour of up to 3 %', () => {
    // The start is beside the middle of a leg of 100 km. A detour of 3 % is 12.3 km beside it.
    let beside = (distance: number) => closedShape([50, -distance], [100, 0], [50, 20], [0, 0]);
    expect(beside(0)).toBe('triangle');
    expect(beside(12.2)).toBe('triangle');
    expect(beside(12.5)).toBe('quadrilateral');
    expect(beside(-12.2)).toBe('triangle');
    expect(beside(-12.5)).toBe('other');
    expect(closedShape([50, 0], [100, 0], [50, 80], [0, 0])).toBe('faiTriangle');
    // The start is also the first turnpoint.
    expect(closedShape([0, 0], [100, 0], [50, 80], [0, 0])).toBe('faiTriangle');
  });

  it('is a quadrilateral when each corner points outwards', () => {
    expect(closedShape([0, 0], [100, 0], [100, 100], [0, 100])).toBe('quadrilateral');
    expect(closedShape([0, 100], [100, 100], [100, 0], [0, 0])).toBe('quadrilateral');
    expect(closedShape([0, 0], [100, 0], [55, 55], [0, 100])).toBe('quadrilateral');
    // A boomerang, with the inner corner at a turnpoint and at the start.
    expect(closedShape([0, 0], [100, 0], [45, 45], [0, 100])).toBe('other');
    expect(closedShape([50, 15], [100, 0], [50, 30], [0, 0])).toBe('other');
    // The route crosses itself.
    expect(closedShape([0, 0], [100, 100], [100, 60], [0, 30])).toBe('other');
    // A turnpoint that is used two times.
    expect(closedShape([0, 0], [100, 0], [150, 50], [100, 0])).toBe('other');
  });

  it('is a triangle for each start when the turnpoints meet a rule and make no quadrilateral', () => {
    expect(closedShape([50, 30], [100, 0], [50, 80], [0, 0])).toBe('faiTriangle');
    expect(closedShape([50, 30], [220, 0], [70, 118], [0, 0])).toBe('dmstTriangle');
    expect(closedShape([50, -30], [100, 0], [50, 80], [0, 0])).toBe('quadrilateral');
  });

  it('accepts a quadrilateral of the DMSt with an inner corner', () => {
    // Two triangles with legs of 28 %, 29 %, and 43 % share a leg, which ends at the inner corner.
    let [inner, left, top, right]: Place[] = [
      [0, 0],
      [-97, -15],
      [0, 100],
      [97, -15],
    ];
    let shapes = (...places: Place[]) =>
      (['dmst', 'racing', 'fai', 'grandPrix'] as const).map((ruleSet) =>
        taskShape(task(...places, places[0]), ruleSet),
      );
    expect(shapes(top, left, inner, right)).toEqual(['quadrilateral', 'other', 'other', 'other']);
    // The other rules see the start beside a triangle between the turnpoints.
    let triangle = 'faiTriangle';
    expect(shapes(left, inner, right, top)).toEqual([
      'quadrilateral',
      triangle,
      triangle,
      triangle,
    ]);
    // One of the triangles has a leg of 22 %.
    expect(shapes(top, left, inner, [60, 0])[0]).toBe('other');
    // The start is near a leg of the triangle between the turnpoints.
    expect(shapes(inner, right, top, left)[0]).toBe('faiTriangle');
  });

  it('does not accept two triangles of the DMSt that cover each other', () => {
    // The triangles share the leg from the start to the second turnpoint, on the same side of it.
    let points = task([0, 0], [50, 60], [100, 0], [50, 87], [0, 0]);
    expect(taskShape(points, 'dmst')).toBe('other');
  });
});

describe('triangleShape()', () => {
  it('needs a shortest leg of at least 28 %', () => {
    expect(triangleShape([28, 28, 44])).toBe('faiTriangle');
    expect(triangleShape([34_000, 28_000, 38_000])).toBe('faiTriangle');
    expect(triangleShape([34_000, 27_999, 38_001])).toBe('triangle');
    expect(triangleShape([0, 0, 0])).toBe('triangle');
  });

  it('accepts 25 % to 45 % from 500 km for the DMSt and from 750 km for the FAI', () => {
    let sides = (total: number, ...parts: number[]) => parts.map((part) => part * total * 10);
    expect(triangleShape(sides(499.9, 25, 30, 45))).toBe('triangle');
    expect(triangleShape(sides(500, 25, 30, 45))).toBe('dmstTriangle');
    expect(triangleShape(sides(749.9, 25, 30, 45))).toBe('dmstTriangle');
    expect(triangleShape(sides(750, 25, 30, 45))).toBe('faiTriangle');
    for (let total of [500, 750]) {
      expect(triangleShape(sides(total, 24.9, 35.1, 40))).toBe('triangle');
      expect(triangleShape(sides(total, 27, 27.9, 45.1))).toBe('triangle');
    }
  });
});

describe('shapeText()', () => {
  let START: Place = [0, 0];
  let TURNPOINTS: Place[] = [
    [100, 0],
    [120, 50],
    [50, 80],
    [-20, 50],
  ];

  it('counts the turnpoints of a task without a shape', () => {
    expect(shapeText(task(START, TURNPOINTS[0], TURNPOINTS[1]), 'racing')).toBe('1 turnpoint');
    expect(shapeText(task(START, ...TURNPOINTS, START), 'racing')).toBe('4 turnpoints');
  });

  it('counts the areas of an AAT', () => {
    expect(shapeText(task(START, [100, 0]), 'aat')).toBe('No areas');
    expect(shapeText(task(START, [100, 0], START), 'aat')).toBe('1 area');
    expect(shapeText(task(START, [100, 0], [50, 80], START), 'aat')).toBe('2 areas');
  });

  it('names each shape in the language of the app', () => {
    onTestFinished(() => applyLocaleSetting('en'));
    let tasks = [
      task(START, [100, 0]),
      task(START, [100, 0], START),
      task(START, [100, 0], [50, 20], START),
      task(START, [100, 0], [50, 80], START),
      task(START, [220, 0], [70, 118], START),
      task(START, [100, 0], [100, 100], [0, 100], START),
    ];
    let texts = () => tasks.map((points) => shapeText(points, 'dmst'));
    expect(texts()).toEqual([
      'Goal flight',
      'Out and return',
      'Triangle',
      'FAI triangle',
      'DMSt triangle',
      'Quadrilateral',
    ]);
    applyLocaleSetting('de');
    expect(shapeText(tasks[3], 'dmst')).toBe('FAI-Dreieck');
  });
});
