import { describe, expect, it } from 'vitest';

import { pointProgressText } from './progress';
import { localTime, publishedTaskFixture } from './task.fixture';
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
