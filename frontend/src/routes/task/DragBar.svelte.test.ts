import { expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';

import '../../app.css';

import { AAT_ZONES, RACING_ZONES } from '#lib/task/zones.fixture.js';
import DragBar from './DragBar.svelte';
import {
  AACHEN,
  FREE_POINT,
  MARBURG,
  PADERBORN,
  taskFixture,
  waypointFeature,
} from './task.fixture';

const POINTS = taskFixture([AACHEN, MARBURG, PADERBORN]).taskEditor.points;

function barProps(id: number, points = POINTS) {
  let covered = { bottom: 100, left: 0 };
  let waypoints = [AACHEN, MARBURG, PADERBORN].map(waypointFeature);
  let rest = { ruleSet: 'racing' as const, zones: RACING_ZONES, distanceUnit: 'km' as const };
  return { points, id, y: 400, problem: null, waypoints, covered, ...rest };
}

function bar() {
  return document.querySelector<HTMLElement>('.bar')!;
}

/** The texts of the place, of each leg, and of the shape with the total distance. */
function texts() {
  let elements = [...bar().querySelectorAll('.place, p')];
  return elements.map(({ textContent }) => textContent.replace(/\s+/g, ' ').trim());
}

it('shows the name, the legs beside the point, and the shape with the total distance', async () => {
  let { rerender } = await render(DragBar, barProps(1));
  expect(texts()).toEqual([
    '1 Marburg Schönstadt',
    'from S 185 km · 69 %',
    'to F 85 km · 31 %',
    '1 turnpoint 271 km',
  ]);

  await rerender(barProps(0));
  expect(texts()).toEqual(['S Aachen Merzbrück', 'to 1 185 km · 69 %', '1 turnpoint 271 km']);
  await rerender({ ...barProps(0), ruleSet: 'aat', zones: AAT_ZONES });
  expect(texts()).toEqual(['S Aachen Merzbrück', 'to 1 185 km · 69 %', '1 area 244–301 km']);
  await rerender(barProps(0, POINTS.slice(0, 1)));
  expect(texts()).toEqual(['S Aachen Merzbrück']);
});

it('shows where a free point is', async () => {
  let { points } = taskFixture([AACHEN, FREE_POINT]).taskEditor;
  await render(DragBar, barProps(1, points));
  expect(texts()[0]).toBe('F Free point 17 km · 323° from Marburg Schönstadt');
});

it('shows a problem instead of the name', async () => {
  await render(DragBar, { ...barProps(1), problem: 'The next point is here' });
  expect(texts()[0]).toBe('1 The next point is here');
});

it('goes to the bottom only while the point is near the top', async () => {
  let { rerender } = await render(DragBar, barProps(1));
  let top = () => bar().getBoundingClientRect().top;
  // The bar has a space of 8 pixels at the edge, and of 32 pixels to the middle of the point.
  let limit = 8 + bar().offsetHeight + 32;
  let bottom = window.innerHeight - 100 - 8 - bar().getBoundingClientRect().height;

  for (let [y, place] of [
    [limit, 8],
    [limit - 1, bottom],
    [limit + 11, bottom],
    [limit + 12, 8],
    [limit, 8],
  ]) {
    await rerender({ y });
    expect(top()).toBeCloseTo(place, 3);
  }
});
