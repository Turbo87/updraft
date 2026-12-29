import { afterEach, describe, expect, it } from 'vitest';

import { applyLocaleSetting } from '#lib/i18n.svelte.js';
import { TASK_ID } from '#lib/task/task.fixture.js';
import { AAT_RULES, AAT_ZONES, RACING_RULES, RACING_ZONES } from '#lib/task/zones.fixture.js';
import { dayText, listedTasks, listRows, routeText, taskTitle, turnpointsText } from './task-list';
import {
  AACHEN,
  FREE_POINT,
  MARBURG,
  otherTaskFixture,
  PADERBORN,
  taskFixture,
} from './task.fixture';

afterEach(() => applyLocaleSetting('en'));

function listed(
  ...targets: (typeof AACHEN | typeof MARBURG | typeof PADERBORN | typeof FREE_POINT)[]
) {
  let points = targets.map((target, id) => ({ id, target }));
  return { id: 'listed', points, rules: RACING_RULES, zones: RACING_ZONES };
}

it('gives the distance and the shape of a task', () => {
  let triangle = listed(AACHEN, MARBURG, PADERBORN, AACHEN);
  expect(routeText(triangle, 'km')).toBe('475\u00a0km · Triangle');
  expect(routeText(triangle, 'nm')).toBe('257\u00a0nm · Triangle');
  let aat = { ...listed(AACHEN, MARBURG, AACHEN), rules: AAT_RULES, zones: AAT_ZONES };
  expect(routeText(aat, 'km')).toBe('326–406\u00a0km · 1 area');
  expect(routeText(listed(AACHEN), 'km')).toBe('Aachen Merzbrück');
});

it('uses the distance and the shape as the title only without a name', () => {
  let task = listed(AACHEN, MARBURG, PADERBORN, AACHEN);
  expect(taskTitle(task, 'km')).toBe(routeText(task, 'km'));
  expect(taskTitle({ ...task, name: 'Task A' }, 'km')).toBe('Task A');
});

it('names the turnpoints, or the start and the finish without a turnpoint', () => {
  let text = (...targets: Parameters<typeof listed>) => turnpointsText(listed(...targets));
  expect(text(AACHEN, MARBURG, FREE_POINT, AACHEN)).toBe('Marburg Schönstadt, Free point');
  expect(text(AACHEN, MARBURG)).toBe('Aachen Merzbrück, Marburg Schönstadt');
  expect(text(AACHEN)).toBeNull();
});

it('has the open task only once while another task opens', () => {
  let others = ['first', TASK_ID].map((id) => otherTaskFixture([AACHEN], { id }));
  let { task, taskEditor } = taskFixture([MARBURG]);
  let tasks = listedTasks(task, taskEditor, others);
  expect(tasks.map(({ id }) => id)).toEqual([TASK_ID, 'first']);
  expect(tasks[0].points).toEqual(task.points);
});

it('does not have an empty open task', () => {
  let { task, taskEditor } = taskFixture([]);
  expect(listedTasks(task, taskEditor, [])).toEqual([]);
});

describe('listRows', () => {
  let task = (id: string, editedAt?: number) => ({ ...listed(AACHEN), id, editedAt });
  let rows = (...args: Parameters<typeof listRows>) =>
    listRows(...args).map(({ task, removed }) => (removed ? `${task.id} removed` : task.id));

  it('puts the open task first, then the last edited one, and tasks without a time last', () => {
    let tasks = [task('unknown'), task('old', 1), task('new', 3), task('open'), task('middle', 2)];
    expect(rows(tasks, 'open', [])).toEqual(['open', 'new', 'middle', 'old', 'unknown']);
  });

  it('keeps the place of each removed task', () => {
    let tasks = [task('open'), task('new', 4), task('old', 1)];
    let removed = [
      { task: task('unknown'), wasOpen: false },
      { task: task('middle', 2), wasOpen: false },
      { task: task('later', 3), wasOpen: false },
    ];
    expect(rows(tasks, 'open', removed)).toEqual([
      'open',
      'new',
      'later removed',
      'middle removed',
      'old',
      'unknown removed',
    ]);
  });

  it('keeps the row of the removed open task as the first one', () => {
    let removed = [{ task: task('was open', 1), wasOpen: true }];
    expect(rows([task('new', 4)], 'empty', removed)).toEqual(['was open removed', 'new']);
  });

  it('shows a task as removed only while the core does not have it', () => {
    let removed = [{ task: task('other', 1), wasOpen: false }];
    expect(rows([task('open'), task('other', 1)], 'open', removed)).toEqual(['open', 'other']);
  });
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
