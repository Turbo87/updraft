import type { OtherTask } from '#lib/protocol/generated/OtherTask.js';

import { afterEach, expect, it } from 'vitest';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { AAT_RULES, AAT_ZONES, RACING_RULES, RACING_ZONES } from '#lib/task/zones.fixture.js';
import { byLastEdit, dayText, taskTitle, turnpointsText } from './task-list';
import { AACHEN, FREE_POINT, MARBURG, PADERBORN } from './task.fixture';

afterEach(() => applyLocaleSetting('en'));

function listed(
  ...targets: (typeof AACHEN | typeof MARBURG | typeof PADERBORN | typeof FREE_POINT)[]
) {
  let points = targets.map((target, id) => ({ id, target }));
  return { points, rules: RACING_RULES, zones: RACING_ZONES };
}

it('gives the distance and the shape of a task', () => {
  let triangle = listed(AACHEN, MARBURG, PADERBORN, AACHEN);
  expect(taskTitle(triangle, 'km')).toBe('480\u00a0km · Triangle');
  expect(taskTitle(triangle, 'nm')).toBe('259\u00a0nm · Triangle');
  let aat = { ...listed(AACHEN, MARBURG, AACHEN), rules: AAT_RULES, zones: AAT_ZONES };
  expect(taskTitle(aat, 'km')).toBe('331–411\u00a0km · 1 area');
  expect(taskTitle(listed(AACHEN), 'km')).toBe('Aachen Merzbrück');
});

it('names the turnpoints, or the start and the finish without a turnpoint', () => {
  let text = (...targets: Parameters<typeof listed>) => turnpointsText(listed(...targets));
  expect(text(AACHEN, MARBURG, FREE_POINT, AACHEN)).toBe('Marburg Schönstadt, Free point');
  expect(text(AACHEN, MARBURG)).toBe('Aachen Merzbrück, Marburg Schönstadt');
  expect(text(AACHEN)).toBeNull();
});

it('puts the last edited task first and tasks without a time last', () => {
  let task = (id: string, editedAt?: number): OtherTask => ({
    ...listed(AACHEN),
    id,
    nextId: 1,
    editedAt,
  });
  let tasks = [task('unknown'), task('old', 1), task('new', 3), task('middle', 2)];
  expect(byLastEdit(tasks).map(({ id }) => id)).toEqual(['new', 'middle', 'old', 'unknown']);
});

it('gives the local day', () => {
  let at = (...values: [number, number, number, number, number]) => new Date(...values).getTime();
  let now = at(2026, 2, 1, 12, 0);
  for (let [time, text] of [
    [at(2026, 2, 1, 0, 0), 'Today'],
    [at(2026, 1, 28, 23, 59), 'Yesterday'],
    [at(2026, 1, 28, 0, 0), 'Yesterday'],
    [at(2026, 1, 27, 23, 59), 'Feb 27'],
    [at(2025, 11, 31, 12, 0), 'Dec 31, 2025'],
  ] as const) {
    expect(dayText(time, now)).toBe(text);
  }
  applyLocaleSetting('de');
  expect(dayText(at(2026, 1, 27, 12, 0), now)).toBe('27. Feb.');
});
