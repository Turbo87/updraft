import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';

import { describe, expect, it } from 'vitest';

import {
  elapsedTimeText,
  hasResult,
  pointProgressText,
  reachedInFlight,
  reachedPointText,
  requiredSpeedText,
  skippedPoints,
  startProblemTexts,
  taskSpeedText,
  tooLowText,
} from './progress';
import {
  localTime,
  publishedTaskFixture,
  taskTimingFixture,
  taskValuesFixture,
} from './task.fixture';
import { zoneRole } from './zones';

const TARGET = { type: 'mapPosition', latitudeDegrees: 51, longitudeDegrees: 7 } as const;
const IDS = [10, 11, 12, 13];

/** Returns a task with four points. `reached` has the hour at which the glider reached each one. */
function taskWith(reached: (number | null)[], target: number | null) {
  return publishedTaskFixture({
    points: IDS.map((id) => ({ id, target: TARGET })),
    target,
    progress: { reached: reached.map((hours) => (hours === null ? null : localTime(hours))) },
  });
}

/** Returns the texts of all points of `taskWith()`. */
function texts(reached: (number | null)[], target: number | null) {
  let task = taskWith(reached, target);
  return IDS.map((id, index) => pointProgressText(task, id, zoneRole(index, IDS.length)));
}

describe('pointProgressText', () => {
  it('has no text before the first start', () => {
    expect(texts([null, null, null, null], 10)).toEqual([null, null, null, null]);
  });

  it('tells which points the pilot skipped', () => {
    expect(texts([1, null, null, null], 13)).toEqual([
      '1:00:00 AM',
      'Not reached',
      'Not reached',
      null,
    ]);
  });

  it('has no text for a skipped point that is the next one again', () => {
    expect(texts([1, null, 3, null], 11)).toEqual(['1:00:00 AM', null, '3:00:00 AM', null]);
  });

  it('keeps the texts of the earlier attempt while the start is the next point', () => {
    expect(texts([1, null, 3, null], 10)).toEqual([
      '1:00:00 AM',
      'Not reached',
      '3:00:00 AM',
      null,
    ]);
  });

  it('forgets a skipped point after the last reached one when the pilot selects the start', () => {
    expect(texts([1, null, null, null], 10)).toEqual(['1:00:00 AM', null, null, null]);
  });

  it('tells after the finish which points the glider did not reach', () => {
    expect(texts([1, null, 3, 4], null)).toEqual([
      '1:00:00 AM',
      'Not reached',
      '3:00:00 AM',
      '4:00:00 AM',
    ]);
  });

  it('shows the time of a reached area that is still the next point', () => {
    expect(texts([1, 2, null, null], 11)).toEqual(['1:00:00 AM', '2:00:00 AM', null, null]);
  });

  it('tells that the task has no start', () => {
    expect(texts([null, null, null, null], 11)).toEqual(['No start', null, null, null]);
    expect(texts([null, 2, null, null], 12)).toEqual(['No start', '2:00:00 AM', null, null]);
  });

  it('has no text for a new point and for a point with another role', () => {
    let task = taskWith([1, null, 3, 4], null);
    expect(pointProgressText(task, 14, 'turnpoint')).toBeNull();
    expect(pointProgressText(task, 10, 'turnpoint')).toBeNull();
    expect(pointProgressText(task, 11, 'start')).toBeNull();
    expect(pointProgressText(task, 13, 'turnpoint')).toBeNull();
  });
});

describe('reachedInFlight', () => {
  /** Returns the point that counts between two states of `taskWith()`, with other values in the second one. */
  function reached(
    before: (number | null)[],
    after: (number | null)[],
    changes: Partial<PublishedTask> = {},
  ) {
    let values = taskValuesFixture({
      belowMinimumFinishHeightMeters: after.at(-1) ? 30 : null,
      timing: taskTimingFixture({ speedMetersPerSecond: 27.2 }),
    });
    return reachedInFlight(taskWith(before, 11), { ...taskWith(after, 12), ...changes }, values);
  }

  it('returns a turnpoint and the finish', () => {
    expect(reached([1, null, null, null], [1, 2, null, null])).toEqual({
      index: 1,
      count: 4,
      ruleSet: 'racing',
      time: localTime(2),
      taskSpeed: 27.2,
      belowMinimumMeters: null,
    });
    expect(reached([1, 2, 3, null], [1, 2, 3, 4])).toEqual({
      index: 3,
      count: 4,
      ruleSet: 'racing',
      time: localTime(4),
      taskSpeed: 27.2,
      belowMinimumMeters: 30,
    });
  });

  it('returns only the last one of several points', () => {
    expect(reached([1, 2, null, null], [1, 2, 4, 4])).toMatchObject({ index: 3 });
  });

  it('returns a point that the glider reaches again', () => {
    expect(reached([1, 2, 3, null], [1, 4, null, null])).toMatchObject({ index: 1 });
  });

  it('returns no start and no unchanged point', () => {
    expect(reached([1, null, null, null], [2, null, null, null])).toBeNull();
    expect(reached([1, 2, null, null], [1, 2, null, null])).toBeNull();
    expect(reached([null, 2, 3, null], [4, null, null, null])).toBeNull();
  });

  it('returns no point after a change by the pilot', () => {
    let points = IDS.map((id) => ({ id, target: { ...TARGET, latitudeDegrees: 52 } }));
    let changes: Partial<PublishedTask>[] = [
      { id: '00000000-0000-4000-8000-000000000002' },
      { points },
      { rules: { ruleSet: 'fai', minimumMinutes: 180 } },
      { actions: [{ type: 'acceptStart', utc: localTime(1).unixMilliseconds }] },
    ];
    for (let change of changes) {
      expect(reached([1, null, null, null], [1, 2, null, null], change)).toBeNull();
    }
  });
});

describe('reachedPointText', () => {
  let values = { count: 4, ruleSet: 'racing' as const, taskSpeed: 27.2, belowMinimumMeters: null };
  let turnpoint = { ...values, index: 1, time: localTime(14, 3, 27) };
  let finish = { ...values, index: 3, time: localTime(16, 20, 41) };

  it('names a turnpoint', () => {
    expect(reachedPointText(turnpoint, 'km/h')).toBe('Turnpoint 1 reached');
  });

  it('names an area of an AAT', () => {
    expect(reachedPointText({ ...turnpoint, ruleSet: 'aat' }, 'km/h')).toBe('Area 1 reached');
  });

  it('gives the time without seconds and the speed at the finish', () => {
    expect(reachedPointText(finish, 'km/h')).toBe('Finish 4:20 PM · 98 km/h');
    expect(reachedPointText(finish, 'kt')).toBe('Finish 4:20 PM · 53 kt');
  });

  it('gives only the time at the finish without a speed', () => {
    expect(reachedPointText({ ...finish, taskSpeed: null }, 'km/h')).toBe('Finish 4:20 PM');
  });
});

it('tells how much the glider was too low in the altitude unit', () => {
  expect(tooLowText(30.4, 'm')).toBe('30\u00a0m too low');
  expect(tooLowText(30.48, 'ft')).toBe('100\u00a0ft too low');
  // Each height below the minimum has a warning, so it must not tell 0 m.
  expect(tooLowText(0.2, 'm')).toBe('1\u00a0m too low');
});

it('tells how much a start was above its limits', () => {
  let problems = (height: number | null, speed: number | null) =>
    taskValuesFixture({
      aboveMaximumStartHeightMeters: height,
      aboveMaximumStartSpeedMetersPerSecond: speed,
    });
  expect(startProblemTexts(problems(null, null), 'm', 'km/h')).toEqual([]);
  expect(startProblemTexts(problems(30.4, null), 'm', 'km/h')).toEqual(['30\u00a0m too high']);
  let both = ['100\u00a0ft too high', '6\u00a0kt too fast'];
  expect(startProblemTexts(problems(30.48, 3.3), 'ft', 'kt')).toEqual(both);
  // Each start above a limit has a problem, so it must not tell 0.
  let small = ['1\u00a0m too high', '1\u00a0km/h too fast'];
  expect(startProblemTexts(problems(0.2, 0.1), 'm', 'km/h')).toEqual(small);
});

it('has a result after the finish, also while the finish is selected again', () => {
  expect(hasResult(taskWith([1, 2, 3, 4], null))).toBe(true);
  expect(hasResult(taskWith([1, 2, 3, 4], 13))).toBe(true);
  expect(hasResult(taskWith([1, 2, 3, null], 13))).toBe(false);
  // The pilot goes back to an area after a finish that was too early.
  expect(hasResult(taskWith([1, 2, 3, 4], 12))).toBe(false);
  expect(hasResult(publishedTaskFixture())).toBe(false);
});

it('returns the skipped points', () => {
  expect(skippedPoints(taskWith([1, null, null, 4], null))).toEqual([1, 2]);
  expect(skippedPoints(taskWith([null, 2, null, null], 12))).toEqual([0]);
  expect(skippedPoints(taskWith([null, null, null, null], 10))).toEqual([]);
});

it('gives the elapsed time in hours', () => {
  expect(elapsedTimeText(14_016)).toBe('3:53:36');
  expect(elapsedTimeText(14_016, 'short')).toBe('3:53');
  expect(elapsedTimeText(5)).toBe('0:00:05');
  expect(elapsedTimeText(3_659, 'short')).toBe('1:00');
});

it('gives a negative speed with a minus sign, but no negative zero', () => {
  expect(taskSpeedText(-2, 'km/h')).toBe('−7');
  expect(taskSpeedText(-0.1, 'km/h')).toBe('0');
});

it('gives the speed for a distance in the time left', () => {
  expect(requiredSpeedText(236_200, 5_521, 'km/h')).toBe('154');
  expect(requiredSpeedText(236_200, 5_521, 'kt')).toBe('83');
  expect(requiredSpeedText(0, 60, 'km/h')).toBe('0');
});

it('gives no required speed without time left and with more than three digits', () => {
  expect(requiredSpeedText(236_200, 0, 'km/h')).toBeNull();
  expect(requiredSpeedText(0, 0, 'km/h')).toBeNull();
  expect(requiredSpeedText(236_200, -720, 'km/h')).toBeNull();
  // The limit is for the shown number, so 999.5 is too high.
  expect(requiredSpeedText(999_400, 3_600, 'km/h')).toBe('999');
  expect(requiredSpeedText(999_500, 3_600, 'km/h')).toBeNull();
  expect(requiredSpeedText(999_500, 3_600, 'kt')).toBe('540');
});
