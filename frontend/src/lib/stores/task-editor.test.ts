import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { TaskCommand } from '#lib/protocol/generated/TaskCommand.js';
import type { TaskId } from '#lib/protocol/generated/TaskId.js';
import type { TaskName } from '#lib/protocol/generated/TaskName.js';
import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
import type { TaskRules } from '#lib/protocol/generated/TaskRules.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

import { afterEach, expect, it, vi } from 'vitest';

import { publishedTaskFixture, TASK_ID } from '#lib/task/task.fixture.js';
import { AAT_RULES, DAEC_KEYHOLE, RACING_RULES, zoneFixture } from '#lib/task/zones.fixture.js';
import { NavigationStore } from './navigation.svelte';
import { TaskEditor } from './task-editor.svelte';

afterEach(() => {
  vi.restoreAllMocks();
});

function waypoint(name: string, latitudeDegrees = 50): NavigationTarget {
  return {
    type: 'waypoint',
    name,
    latitudeDegrees,
    longitudeDegrees: 6,
    elevationMeters: 100,
  };
}

/** Returns a point whose place depends on its ID. */
function point(id: number) {
  return { id, target: waypoint(`Point ${id}`, 40 + id) };
}

/** Creates an editor for a task that the core published with points of the given IDs. */
function setup(...ids: number[]) {
  let replies: PromiseWithResolvers<boolean>[] = [];
  function waitForReply(): Promise<boolean> {
    let reply = Promise.withResolvers<boolean>();
    replies.push(reply);
    return reply.promise;
  }
  let changeTask = vi.fn<(taskId: TaskId, command: TaskCommand) => Promise<boolean>>(waitForReply);
  let openTask = vi.fn<(taskId: TaskId) => Promise<boolean>>(waitForReply);
  let openNewTask = vi.fn<() => Promise<boolean>>(waitForReply);
  let copyTask = vi.fn<(taskId: TaskId) => Promise<boolean>>(waitForReply);
  let copyTaskAtTakeoff = vi.fn<() => Promise<boolean>>(waitForReply);
  let removeTask = vi.fn<(taskId: TaskId) => Promise<boolean>>(waitForReply);
  let undoTaskRemoval = vi.fn<(taskId: TaskId) => Promise<boolean>>(waitForReply);
  let renameTask = vi.fn<(taskId: TaskId, name: TaskName | null) => Promise<boolean>>(waitForReply);
  let navigation = new NavigationStore();
  let client = {
    changeTask,
    openTask,
    openNewTask,
    copyTask,
    copyTaskAtTakeoff,
    removeTask,
    undoTaskRemoval,
    renameTask,
  };
  let editor = new TaskEditor(client, navigation);

  function publish(...ids: number[]) {
    publishPoints(ids.map(point));
  }
  function publishPoints(points: TaskPoint[], rules: TaskRules = RACING_RULES, id = TASK_ID) {
    let topic: Topic = {
      topic: 'task',
      value: publishedTaskFixture({
        id,
        points,
        rules,
        nextId: Math.max(navigation.task.nextId, ...points.map(({ id }) => id + 1)),
      }),
    };
    navigation.apply(topic);
    editor.apply(topic);
  }
  /** Publishes another open task with points of the given IDs. */
  function publishOther(...ids: number[]) {
    publishPoints(ids.map(point), RACING_RULES, 'other');
  }
  /** Replies to the last command, and lets the editor handle the reply. */
  async function reply(error?: Error): Promise<void> {
    let { promise, reject, resolve } = replies.at(-1)!;
    if (error) reject(error);
    else resolve(true);
    await Promise.allSettled([promise]);
  }
  /** The sent commands, with the IDs of their points. */
  function sent() {
    return changeTask.mock.calls.map(([, command]) =>
      command.type === 'edit' ? command.points.map(({ id }) => id) : command,
    );
  }
  let shown = () => editor.points.map(({ id }) => id);

  publish(...ids);
  return {
    changeTask,
    copyTask,
    copyTaskAtTakeoff,
    editor,
    navigation,
    openNewTask,
    openTask,
    publish,
    publishOther,
    publishPoints,
    removeTask,
    renameTask,
    reply,
    sent,
    shown,
    undoTaskRemoval,
  };
}

it('shows fast edits at once and sends them in order', async () => {
  let { editor, navigation, publish, reply, sent, shown } = setup(0, 1);

  editor.add(point(2).target);
  editor.add(point(3).target);
  editor.move(point(3), 0);
  editor.remove(point(1));

  expect(editor.points).toEqual([point(3), point(0), point(2)]);
  expect(sent()).toEqual([[0, 1, 2]]);
  let steps = [
    [0, 1, 2],
    [0, 1, 2, 3],
    [3, 0, 1, 2],
    [3, 0, 2],
  ];
  for (let [index, step] of steps.entries()) {
    expect(sent()).toEqual(steps.slice(0, index + 1));
    publish(...step);
    await reply();
    expect(shown()).toEqual([3, 0, 2]);
  }
  expect(sent()).toEqual(steps);
  expect(editor.points).toBe(navigation.task.points);
});

it('waits for the published task when the reply arrives first', async () => {
  let { editor, publish, reply, sent, shown } = setup(0, 1);

  editor.move(point(1), 0);
  editor.move(point(1), 1);
  await reply();
  expect(sent()).toEqual([[1, 0]]);

  publish(1, 0);
  expect(sent()).toEqual([
    [1, 0],
    [0, 1],
  ]);
  expect(shown()).toEqual([0, 1]);
  await reply();
  expect(shown()).toEqual([0, 1]);

  publish(0, 1);
  publish(0);
  expect(shown()).toEqual([0]);
});

it('adds a point to a closed task before its finish', () => {
  let { editor, publishPoints, sent, shown } = setup(0, 1);
  expect(editor.closed).toBe(false);
  expect(editor.newPointIndex).toBe(2);

  publishPoints([point(0), point(1), { id: 2, target: waypoint('Other name', 40.00005) }]);
  expect(editor.closed).toBe(true);
  expect(editor.newPointIndex).toBe(2);
  editor.add(point(3).target);
  expect(shown()).toEqual([0, 1, 3, 2]);
  expect(sent()).toEqual([[0, 1, 3, 2]]);

  editor.move(point(1), 0);
  expect(editor.closed).toBe(false);
  expect(editor.newPointIndex).toBe(4);
});

it('closes a task with its start and opens it again', () => {
  let { editor, shown } = setup(0, 1);

  editor.close();
  expect(editor.points).toEqual([point(0), point(1), { ...point(0), id: 2 }]);
  expect(editor.closed).toBe(true);
  expect(editor.lastChange).toEqual({ change: 'close', by: 'edit' });

  editor.open();
  expect(shown()).toEqual([0, 1]);
  expect(editor.closed).toBe(false);
  expect(editor.lastChange).toEqual({ change: 'open', by: 'edit' });
  editor.undo();
  expect(shown()).toEqual([0, 1, 2]);
  // An ID never comes back for another point.
  editor.open();
  editor.close();
  expect(shown()).toEqual([0, 1, 3]);
});

it('does not close a task with two points at the same place', () => {
  let { editor, publishPoints, shown } = setup();

  publishPoints([point(0), { ...point(0), id: 1 }]);
  expect(editor.closed).toBe(false);
  editor.add(point(2).target);
  expect(shown()).toEqual([0, 1, 2]);
});

it('reverses the order and keeps the IDs of the points', () => {
  let { editor, sent, shown } = setup(0, 1, 2);

  editor.reverse();
  expect(shown()).toEqual([2, 1, 0]);
  expect(sent()).toEqual([[2, 1, 0]]);
});

it('sends one command for a move with a preview', async () => {
  let { editor, publish, reply, sent, shown } = setup(0, 1, 2);

  editor.remove(point(1));
  editor.previewMove(point(0), 1);
  expect(shown()).toEqual([2, 0]);
  publish(0, 2);
  await reply();
  expect(shown()).toEqual([2, 0]);
  editor.previewMove(point(0), 0);
  expect(shown()).toEqual([0, 2]);
  expect(sent()).toEqual([[0, 2]]);

  editor.move(point(0), 1);
  expect(editor.previewing).toBe(false);
  expect(shown()).toEqual([2, 0]);
  expect(sent()).toEqual([
    [0, 2],
    [2, 0],
  ]);
});

it('shows the previous order again after a canceled preview', () => {
  let { editor, sent, shown } = setup(0, 1, 2);

  editor.previewMove(point(0), 2);
  expect(editor.previewing).toBe(true);
  editor.cancelPreview();
  expect(editor.previewing).toBe(false);
  expect(shown()).toEqual([0, 1, 2]);
  expect(sent()).toEqual([]);
});

it('moves a point to another place with one command after its previews', () => {
  let { editor, changeTask } = setup(0, 1, 2);
  let beside: NavigationTarget = { type: 'mapPosition', latitudeDegrees: 49, longitudeDegrees: 7 };

  editor.previewRelocate(point(1), beside);
  expect(editor.points).toEqual([point(0), { id: 1, target: beside }, point(2)]);
  editor.previewRelocate(point(1), waypoint('Marburg'));
  let moved = [point(0), { id: 1, target: waypoint('Marburg') }, point(2)];
  expect(editor.points).toEqual(moved);
  expect(changeTask).not.toHaveBeenCalled();

  editor.relocate(point(1), waypoint('Marburg'));
  expect(editor.previewing).toBe(false);
  expect(editor.points).toEqual(moved);
  expect(changeTask.mock.calls).toEqual([
    [TASK_ID, { type: 'edit', points: moved, rules: RACING_RULES }],
  ]);
  expect(editor.lastChange).toEqual({ change: 'relocate', by: 'edit' });
  editor.undo();
  expect(editor.points).toEqual([point(0), point(1), point(2)]);
});

it('inserts a point with one command and the ID of its preview', () => {
  let { editor, sent, shown } = setup(0, 1);

  editor.previewInsert(waypoint('Marburg'), 1);
  editor.previewInsert(waypoint('Paderborn'), 1);
  let points = [point(0), { id: 2, target: waypoint('Paderborn') }, point(1)];
  expect(editor.points).toEqual(points);
  expect(sent()).toEqual([]);

  editor.insert(waypoint('Paderborn'), 1);
  expect(editor.previewing).toBe(false);
  expect(editor.points).toEqual(points);
  expect(sent()).toEqual([[0, 2, 1]]);
  expect(editor.lastChange).toEqual({ change: 'insert', by: 'edit' });
  editor.undo();
  expect(shown()).toEqual([0, 1]);
  // An ID never comes back for another point.
  editor.insert(waypoint('Marburg'), 0);
  expect(shown()).toEqual([3, 0, 1]);
});

it('replaces a waypoint, keeps the ID of its point, and can undo this', () => {
  let { editor, changeTask } = setup(0, 1, 2);
  let points = [point(0), { id: 1, target: waypoint('Marburg') }, point(2)];

  editor.replace(point(1), waypoint('Marburg'));
  expect(editor.points).toEqual(points);
  expect(editor.lastChange).toEqual({ change: 'replace', by: 'edit' });
  expect(changeTask).toHaveBeenCalledExactlyOnceWith(TASK_ID, {
    type: 'edit',
    points,
    rules: RACING_RULES,
  });

  editor.undo();
  expect(editor.points).toEqual([point(0), point(1), point(2)]);
  editor.redo();
  expect(editor.points).toEqual(points);
});

it('waits until the core publishes a replaced waypoint', async () => {
  let { editor, publish, publishPoints, reply, sent } = setup(0, 1);
  let marburg = { id: 1, target: waypoint('Marburg') };

  editor.replace(point(1), waypoint('Marburg'));
  editor.remove(point(0));
  await reply();
  // The core can publish the old points again, for example with a new target.
  publish(0, 1);
  expect(sent()).toEqual([[0, 1]]);
  expect(editor.points).toEqual([marburg]);

  publishPoints([point(0), marburg]);
  expect(sent()).toEqual([[0, 1], [1]]);
});

it('accepts a published coordinate with a rounding error', async () => {
  let { editor, navigation, publishPoints, reply } = setup(0, 1);
  let target = { ...waypoint('Marburg'), latitudeDegrees: 50.87833333333333 };
  let rounded = { ...target, latitudeDegrees: 50.87833333333334 };

  editor.replace(point(1), target);
  await reply();
  publishPoints([point(0), { id: 1, target: rounded }]);
  expect(editor.points).toBe(navigation.task.points);
});

/** Creates an editor for a task whose points all have a zone of their own. */
function setupWithZones(count: number) {
  let points = Array.from({ length: count }, (_, id) => ({ ...point(id), zone: zoneFixture() }));
  let fixture = setup();
  fixture.publishPoints(points);
  /** The IDs of the shown points that still have their zone. */
  let withZone = () => fixture.editor.points.filter(({ zone }) => zone).map(({ id }) => id);
  return { ...fixture, points, withZone };
}

it('keeps the zone of a point that gets another place', () => {
  let { editor, points } = setupWithZones(3);
  let target = waypoint('Marburg');
  let moved = [points[0], { ...points[1], target }, points[2]];

  editor.previewRelocate(point(1), target);
  expect(editor.points).toEqual(moved);
  editor.relocate(point(1), target);
  expect(editor.points).toEqual(moved);
  editor.undo();
  editor.replace(point(1), target);
  expect(editor.points).toEqual(moved);
});

it('removes the zone of a point that gets another role, until an undo', () => {
  let { changeTask, editor, points, withZone } = setupWithZones(4);

  editor.move(point(1), 0);
  expect(withZone()).toEqual([2, 3]);
  expect(changeTask.mock.lastCall).toEqual([
    TASK_ID,
    { type: 'edit', points: editor.points, rules: RACING_RULES },
  ]);
  editor.undo();
  expect(editor.points).toEqual(points);
  editor.redo();
  expect(withZone()).toEqual([2, 3]);
  editor.undo();

  editor.move(point(1), 2);
  expect(withZone()).toEqual([0, 2, 1, 3]);
  editor.undo();
  editor.reverse();
  expect(withZone()).toEqual([2, 1]);
  editor.undo();
  editor.add(point(4).target);
  expect(withZone()).toEqual([0, 1, 2]);
  editor.undo();
  editor.remove(point(3));
  expect(withZone()).toEqual([0, 1]);
  editor.undo();
  editor.insert(waypoint('Marburg'), 1);
  expect(withZone()).toEqual([0, 1, 2, 3]);
});

it('gives the finish of a closed task the zone of the rule set', () => {
  let { editor, points, withZone } = setupWithZones(2);

  editor.close();
  expect(editor.points[2]).toEqual({ id: 2, target: points[0].target });
  expect(withZone()).toEqual([0]);
  editor.open();
  editor.undo();
  editor.undo();
  expect(editor.points).toEqual(points);
});

it('brings the zone back when a drag returns the point to its role', () => {
  let { editor, points, withZone } = setupWithZones(4);

  editor.previewMove(editor.points[1], 0);
  expect(withZone()).toEqual([2, 3]);
  // The list passes the point of the last preview.
  editor.previewMove(editor.points[0], 2);
  expect(editor.points).toEqual([points[0], points[2], points[1], points[3]]);
  editor.previewInsert(waypoint('Marburg'), 4);
  expect(withZone()).toEqual([0, 1, 2]);
  editor.cancelPreview();
  expect(editor.points).toEqual(points);
});

it('waits until the core publishes the zone of a point', async () => {
  let { editor, points, publishPoints, reply, sent } = setupWithZones(2);
  let target = waypoint('Marburg');

  editor.replace(point(1), target);
  editor.remove(point(0));
  await reply();
  for (let zone of [undefined, DAEC_KEYHOLE, zoneFixture({ r1Meters: 501 })]) {
    publishPoints([points[0], { ...points[1], target, zone }]);
    expect(sent()).toHaveLength(1);
  }

  // A value can get a rounding error on its way through the core.
  let zone = zoneFixture({ r1Meters: 500.00000000000006 });
  publishPoints([points[0], { ...points[1], target, zone }]);
  expect(sent()).toEqual([[0, 1], [1]]);
});

it('changes the rule set and removes the zones of the points, until an undo', () => {
  let { changeTask, editor, points, withZone } = setupWithZones(3);
  let aat = { ...RACING_RULES, ruleSet: 'aat' } as const;

  editor.setRuleSet('aat');
  expect(editor.rules).toEqual(aat);
  expect(withZone()).toEqual([]);
  expect(changeTask.mock.calls).toEqual([
    [TASK_ID, { type: 'edit', points: editor.points, rules: aat }],
  ]);
  expect(editor.lastChange).toEqual({ change: 'ruleSet', by: 'edit' });

  editor.undo();
  expect(editor.rules).toEqual(RACING_RULES);
  expect(editor.points).toEqual(points);
  editor.redo();
  expect(editor.rules).toEqual(aat);
  expect(withZone()).toEqual([]);
});

it('keeps the zones of the points when the pilot selects the same rule set', () => {
  let { changeTask, editor, points } = setupWithZones(3);

  editor.setRuleSet('racing');
  expect(editor.points).toEqual(points);
  expect(editor.canUndo).toBe(false);
  expect(changeTask).not.toHaveBeenCalled();
});

it('changes the zone of one point and brings back the zone of the rules', () => {
  let { changeTask, editor, points } = setupWithZones(3);
  let zone = zoneFixture({ r1Meters: 3_000 });
  let zones = () => editor.points.map((point) => point.zone);
  let [first, second, third] = points.map((point) => point.zone);

  editor.setZone(points[1], zone);
  expect(zones()).toEqual([first, zone, third]);
  expect(changeTask.mock.calls).toEqual([
    [TASK_ID, { type: 'edit', points: editor.points, rules: RACING_RULES }],
  ]);
  expect(editor.lastChange).toEqual({ change: 'zone', by: 'edit' });
  // The page can pass the point from before the last change.
  editor.setZone(points[1], undefined);
  expect(zones()).toEqual([first, undefined, third]);

  editor.undo();
  expect(zones()).toEqual([first, zone, third]);
  editor.undo();
  expect(zones()).toEqual([first, second, third]);
  editor.redo();
  expect(zones()).toEqual([first, zone, third]);
  expect(editor.lastChange).toEqual({ change: 'zone', by: 'redo' });
});

it('keeps the minimum time with another rule set and has a step for each change', () => {
  let { editor, points } = setupWithZones(2);

  editor.setRuleSet('aat');
  editor.setMinimumMinutes(195);
  editor.setMinimumMinutes(210);
  expect(editor.lastChange).toEqual({ change: 'minimumTime', by: 'edit' });
  editor.setRuleSet('dmst');
  editor.setRuleSet('aat');
  expect(editor.rules).toEqual({ ruleSet: 'aat', minimumMinutes: 210 });

  for (let minutes of [210, 210, 195, 180, 180]) {
    editor.undo();
    expect(editor.rules.minimumMinutes).toBe(minutes);
  }
  expect(editor.rules).toEqual(RACING_RULES);
  expect(editor.points).toEqual(points);
  expect(editor.canUndo).toBe(false);
});

it('keeps the minimum finish height with another rule set and has a step for each change', () => {
  let { editor } = setup(0, 1);
  let height = () => editor.rules.minimumFinishHeightMeters;

  editor.setLimit('minimumFinishHeight', 550);
  expect(editor.lastChange).toEqual({ change: 'minimumFinishHeight', by: 'edit' });
  editor.setRuleSet('aat');
  expect(height()).toBe(550);
  editor.setLimit('minimumFinishHeight', null);
  expect(editor.rules).toEqual(AAT_RULES);

  editor.undo();
  expect(height()).toBe(550);
  editor.undo();
  editor.undo();
  expect(editor.rules).toEqual(RACING_RULES);
  editor.redo();
  expect(height()).toBe(550);
});

it('has a step for each limit of the start', () => {
  let { editor } = setup(0, 1);

  editor.setLimit('maximumStartHeight', 1500);
  editor.setLimit('maximumStartSpeed', 47.2);
  let limits = { maximumStartHeightMeters: 1500, maximumStartSpeedMetersPerSecond: 47.2 };
  expect(editor.rules).toEqual({ ...RACING_RULES, ...limits });
  editor.undo();
  expect(editor.rules).toEqual({ ...RACING_RULES, maximumStartHeightMeters: 1500 });
  editor.undo();
  expect(editor.rules).toEqual(RACING_RULES);
});

it('waits until the core publishes the maximum speed at the start', async () => {
  let { editor, publishPoints, reply, sent } = setup(0, 1);
  let points = [point(0), point(1)];

  editor.setLimit('maximumStartSpeed', 47.2);
  editor.setRuleSet('aat');
  await reply();
  publishPoints(points, RACING_RULES);
  expect(sent()).toHaveLength(1);
  publishPoints(points, { ...RACING_RULES, maximumStartSpeedMetersPerSecond: 47.2 });
  expect(sent()).toHaveLength(2);
});

it('waits until the core publishes the minimum finish height', async () => {
  let { editor, publishPoints, reply, sent } = setup(0, 1);
  let points = [point(0), point(1)];
  let rules = (minimumFinishHeightMeters: number) => ({
    ...RACING_RULES,
    minimumFinishHeightMeters,
  });

  editor.setLimit('minimumFinishHeight', 548.64);
  await reply();
  publishPoints(points, rules(500));
  expect(editor.rules.minimumFinishHeightMeters).toBe(548.64);
  // The value has a rounding error.
  publishPoints(points, rules(548.6400000000001));
  expect(editor.rules.minimumFinishHeightMeters).toBe(548.6400000000001);
  editor.setLimit('minimumFinishHeight', null);
  await reply();
  expect(editor.rules).toEqual(RACING_RULES);
  publishPoints(points);
  expect(sent()).toHaveLength(2);
});

it('keeps the rules when the pilot removes all points or edits them', () => {
  let { editor } = setup(0, 1);

  editor.setRuleSet('fai');
  editor.remove(point(0));
  editor.remove(point(1));
  expect(editor.rules.ruleSet).toBe('fai');
  editor.add(point(2).target);
  expect(editor.rules.ruleSet).toBe('fai');
  for (let step = 0; step < 4; step++) editor.undo();
  expect(editor.rules.ruleSet).toBe('racing');
});

it('waits until the core publishes the rules', async () => {
  let { editor, publishPoints, reply, sent } = setup(0, 1);
  let rules = { ruleSet: 'aat', minimumMinutes: 195 } as const;
  let points = [point(0), point(1)];

  editor.setRuleSet('aat');
  editor.setMinimumMinutes(195);
  editor.remove(point(0));
  await reply();
  publishPoints(points);
  expect(sent()).toHaveLength(1);
  publishPoints(points, { ...rules, minimumMinutes: 180 });
  expect(sent()).toHaveLength(2);
  await reply();
  publishPoints(points, { ...rules, minimumMinutes: 180 });
  expect(sent()).toHaveLength(2);
  publishPoints(points, rules);
  expect(sent()).toEqual([[0, 1], [0, 1], [1]]);
});

it('selects a new point after the core has it', async () => {
  let { editor, publish, reply, sent } = setup(0, 1);

  editor.add(point(2).target);
  editor.select(point(2));
  publish(0, 1, 2);
  await reply();

  expect(sent()).toEqual([[0, 1, 2], { type: 'select', id: 2 }]);
});

it('gives a new ID to a point after the removal of the last one', async () => {
  let { editor, publish, reply, sent, shown } = setup(1);

  editor.remove(point(1));
  expect(shown()).toEqual([]);
  editor.add(point(2).target);
  publish();
  await reply();

  expect(sent()).toEqual([[], [2]]);
  expect(shown()).toEqual([2]);
});

it('shows the task of the core again after a rejected command', async () => {
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
  let { editor, reply, sent, shown } = setup(0, 1);

  editor.remove(point(0));
  editor.remove(point(1));
  await reply(new Error('rejected'));

  expect(warn).toHaveBeenCalledExactlyOnceWith(
    'The task change was rejected',
    new Error('rejected'),
  );
  expect(editor.failed).toBe(true);
  expect(shown()).toEqual([0, 1]);
  expect(sent()).toEqual([[1]]);

  editor.remove(point(1));
  expect(editor.failed).toBe(false);
  expect(shown()).toEqual([0]);
  expect(sent()).toEqual([[1], [0]]);
});

it('drops the edits and ignores a late rejection in a new mode', async () => {
  let { editor, publish, reply, sent, shown } = setup(0, 1);

  editor.remove(point(0));
  editor.remove(point(1));
  editor.previewMove(point(1), 0);
  editor.changeMode({ replay: true });
  publish(5, 6);
  await reply(new Error('rejected'));

  expect(editor.failed).toBe(false);
  expect(shown()).toEqual([5, 6]);
  expect(sent()).toEqual([[1]]);
});

it('undoes and redoes each type of edit as one step', () => {
  let { editor, sent, shown } = setup(0, 1, 2);
  expect(editor.canUndo).toBe(false);
  let states = [shown()];
  for (let edit of [
    () => editor.add(point(3).target),
    () => editor.move(point(3), 0),
    () => editor.remove(point(1)),
    () => editor.reverse(),
    () => editor.remove(point(2)),
  ]) {
    edit();
    states.push(shown());
  }
  expect(states).toEqual([
    [0, 1, 2],
    [0, 1, 2, 3],
    [3, 0, 1, 2],
    [3, 0, 2],
    [2, 0, 3],
    [0, 3],
  ]);
  expect(editor.canRedo).toBe(false);

  for (let state of states.toReversed().slice(1)) {
    editor.undo();
    expect(shown()).toEqual(state);
  }
  expect(editor.canUndo).toBe(false);
  editor.undo();
  expect(shown()).toEqual([0, 1, 2]);

  for (let state of states.slice(1)) {
    editor.redo();
    expect(shown()).toEqual(state);
  }
  expect(editor.canRedo).toBe(false);
  editor.redo();
  expect(shown()).toEqual([0, 3]);
  // The other commands wait for the first one.
  expect(sent()).toEqual([[0, 1, 2, 3]]);
});

it('keeps the steps after the core published the edits', async () => {
  let { editor, publish, reply, sent, shown } = setup(0, 1);

  editor.remove(point(0));
  await reply();
  publish(1);
  editor.undo();
  await reply();
  publish(0, 1);

  expect(editor.canUndo).toBe(false);
  expect(editor.canRedo).toBe(true);
  editor.redo();
  expect(shown()).toEqual([1]);
  expect(sent()).toEqual([[1], [0, 1], [1]]);
});

it('drops the undone steps with a new edit, but not with a new next point', () => {
  let { editor } = setup(0, 1, 2);

  editor.remove(point(0));
  editor.undo();
  editor.select(point(1));
  expect(editor.canRedo).toBe(true);
  editor.reverse();
  expect(editor.canRedo).toBe(false);
});

it('gives a new ID to a point after the undo of another new point', () => {
  let { editor, shown } = setup(0, 1);

  editor.add(point(2).target);
  editor.undo();
  editor.add(point(3).target);
  expect(shown()).toEqual([0, 1, 3]);
});

it('removes only the preview with an undo', () => {
  let { editor, shown } = setup(0, 1, 2);

  editor.remove(point(2));
  editor.previewMove(point(0), 1);
  editor.undo();
  expect(editor.previewing).toBe(false);
  expect(shown()).toEqual([0, 1]);

  editor.previewMove(point(0), 1);
  editor.move(point(0), 1);
  editor.undo();
  expect(shown()).toEqual([0, 1]);
  editor.undo();
  expect(shown()).toEqual([0, 1, 2]);
});

it('returns to the steps of the last accepted edit after a rejected command', async () => {
  vi.spyOn(console, 'warn').mockImplementation(() => {});
  let { editor, publish, reply, shown } = setup(0, 1, 2);

  editor.remove(point(0));
  await reply();
  publish(1, 2);
  editor.undo();
  editor.redo();
  editor.reverse();
  await reply(new Error('rejected'));

  expect(shown()).toEqual([1, 2]);
  expect(editor.canRedo).toBe(false);
  editor.undo();
  expect(shown()).toEqual([0, 1, 2]);
  expect(editor.canUndo).toBe(false);
});

it('has separate steps for each replay and keeps the steps of normal mode', async () => {
  let { editor, publish, reply, shown } = setup(0, 1, 2);

  editor.remove(point(2));
  editor.remove(point(1));
  editor.changeMode({ replay: true });
  publish(0, 1, 2);
  // The core of normal mode gets the first command, but not the second one.
  await reply();
  expect(editor.canUndo).toBe(false);
  editor.remove(point(0));
  expect(editor.canUndo).toBe(true);
  await reply();
  publish(1, 2);

  editor.changeMode({ replay: true });
  publish(0, 1);
  expect(editor.canUndo).toBe(false);

  editor.changeMode({ replay: false });
  publish(0, 1);
  editor.undo();
  expect(shown()).toEqual([0, 1, 2]);
  expect(editor.canUndo).toBe(false);
});

it('names the last change until the core rejects a command or the mode changes', async () => {
  vi.spyOn(console, 'warn').mockImplementation(() => {});
  let { editor, reply } = setup(0, 1);
  expect(editor.lastChange).toBeNull();

  editor.reverse();
  expect(editor.lastChange).toEqual({ change: 'reverse', by: 'edit' });
  editor.undo();
  expect(editor.lastChange).toEqual({ change: 'reverse', by: 'undo' });
  editor.redo();
  expect(editor.lastChange).toEqual({ change: 'reverse', by: 'redo' });
  await reply(new Error('rejected'));
  expect(editor.lastChange).toBeNull();

  editor.remove(point(0));
  editor.changeMode({ replay: true });
  expect(editor.lastChange).toBeNull();
});

it('opens a task after the core has the earlier edits', async () => {
  let { editor, openTask, publish, publishOther, reply, sent, shown } = setup(0, 1, 2);

  editor.remove(point(0));
  editor.remove(point(1));
  editor.openTask('other');
  expect(editor.switching).toBe(true);
  await reply();
  publish(1, 2);
  await reply();
  expect(openTask).not.toHaveBeenCalled();
  publish(2);
  expect(sent()).toEqual([[1, 2], [2]]);
  expect(openTask).toHaveBeenCalledExactlyOnceWith('other');
  expect(shown()).toEqual([2]);

  publishOther(0, 1, 2);
  expect(shown()).toEqual([0, 1, 2]);
  expect(editor.switching).toBe(false);
});

it('ignores edits until the other task is open', () => {
  let { changeTask, editor, publishOther, shown } = setup(0, 1);

  editor.openTask('other');
  editor.add(point(2).target);
  editor.select(point(1));
  editor.previewMove(point(0), 1);
  expect(shown()).toEqual([0, 1]);
  expect(editor.lastChange).toBeNull();
  publishOther(0, 1);
  expect(shown()).toEqual([0, 1]);
  expect(changeTask).not.toHaveBeenCalled();
});

it('keeps the edits of the opened task before the reply to its opening', async () => {
  let { changeTask, editor, openNewTask, publishOther, reply, shown } = setup(0, 1);

  editor.openNewTask();
  expect(openNewTask).toHaveBeenCalledOnce();
  publishOther();
  editor.add(point(2).target);
  expect(shown()).toEqual([2]);
  expect(changeTask).not.toHaveBeenCalled();

  await reply();
  expect(changeTask).toHaveBeenCalledExactlyOnceWith('other', {
    type: 'edit',
    points: [point(2)],
    rules: RACING_RULES,
  });
  expect(shown()).toEqual([2]);
});

it('drops the steps when another task opens', async () => {
  let { editor, publish, publishOther, reply, shown } = setup(0, 1, 2);

  editor.remove(point(0));
  await reply();
  publish(1, 2);
  editor.openTask('other');
  expect(editor.hasSteps).toBe(false);
  expect(editor.lastChange).toBeNull();
  publishOther(0, 1);
  editor.remove(point(1));
  await reply();
  editor.undo();
  expect(shown()).toEqual([0, 1]);
  expect(editor.canUndo).toBe(false);
});

it('keeps the task and its steps when the core does not open the other one', async () => {
  vi.spyOn(console, 'warn').mockImplementation(() => {});
  let { editor, publish, reply, shown } = setup(0, 1, 2);

  editor.remove(point(0));
  await reply();
  publish(1, 2);
  editor.openTask('other');
  await reply(new Error('rejected'));
  expect(editor.failed).toBe(true);
  expect(editor.switching).toBe(false);
  editor.undo();
  expect(shown()).toEqual([0, 1, 2]);
});

it('does not wait for another task after a new mode', () => {
  let { editor, publish, shown } = setup(0, 1);

  editor.openTask('other');
  editor.changeMode({ replay: true });
  publish(0, 1);
  editor.remove(point(0));
  expect(shown()).toEqual([1]);
});

it('renames a task between two edits and keeps the steps', async () => {
  let { editor, publish, renameTask, reply, sent, shown } = setup(0, 1, 2);

  editor.remove(point(0));
  editor.rename('other', 'Task B');
  editor.remove(point(1));
  expect(renameTask).not.toHaveBeenCalled();
  await reply();
  publish(1, 2);
  expect(renameTask).toHaveBeenCalledExactlyOnceWith('other', 'Task B');
  expect(sent()).toEqual([[1, 2]]);

  // The core publishes no open task after a new name of another one.
  await reply();
  expect(sent()).toEqual([[1, 2], [2]]);
  expect(shown()).toEqual([2]);
  editor.undo();
  editor.undo();
  expect(shown()).toEqual([0, 1, 2]);
});

it('does not rename a task while another one opens', async () => {
  let { editor, publishOther, renameTask, reply, shown } = setup(0, 1);

  editor.openTask('other');
  editor.rename('other', 'Task B');
  await reply();
  publishOther(2);
  expect(shown()).toEqual([2]);
  expect(renameTask).not.toHaveBeenCalled();
});

it('copies a task with its new name after the earlier edits, and opens the copy', async () => {
  let { copyTask, editor, publish, publishOther, renameTask, reply, shown } = setup(0, 1, 2);

  editor.remove(point(0));
  editor.rename(TASK_ID, 'Task A');
  editor.copyTask(TASK_ID);
  expect(editor.switching).toBe(true);
  await reply();
  publish(1, 2);
  expect(renameTask).toHaveBeenCalledOnce();
  expect(copyTask).not.toHaveBeenCalled();
  await reply();
  expect(copyTask).toHaveBeenCalledExactlyOnceWith(TASK_ID);

  publishOther(1, 2);
  expect(editor.switching).toBe(false);
  expect(shown()).toEqual([1, 2]);
  expect(editor.hasSteps).toBe(false);
});

it('removes another task and brings it back without an effect on the open one', async () => {
  let { editor, publish, removeTask, reply, sent, shown, undoTaskRemoval } = setup(0, 1, 2);

  editor.remove(point(0));
  editor.removeTask('other');
  editor.undoTaskRemoval('other');
  editor.remove(point(1));
  expect(editor.switching).toBe(false);
  await reply();
  publish(1, 2);
  expect(removeTask).toHaveBeenCalledExactlyOnceWith('other');
  // The core publishes no open task after these commands.
  await reply();
  expect(undoTaskRemoval).toHaveBeenCalledExactlyOnceWith('other');
  await reply();
  expect(sent()).toEqual([[1, 2], [2]]);
  editor.undo();
  editor.undo();
  expect(shown()).toEqual([0, 1, 2]);
});

it('removes the open task after its edits and waits for the empty one', async () => {
  let { editor, publish, publishOther, removeTask, reply, shown } = setup(0, 1, 2);

  editor.remove(point(0));
  editor.removeTask(TASK_ID);
  expect(editor.switching).toBe(true);
  expect(removeTask).not.toHaveBeenCalled();
  await reply();
  publish(1, 2);
  expect(removeTask).toHaveBeenCalledExactlyOnceWith(TASK_ID);
  await reply();
  expect(editor.switching).toBe(true);

  publishOther();
  expect(editor.switching).toBe(false);
  expect(shown()).toEqual([]);
  expect(editor.hasSteps).toBe(false);
});

/** Creates an editor for a task with the points 0 and 1 that the glider took off with. */
function setupInFlight() {
  let context = setup(0, 1);
  let { navigation } = context;
  let { points, rules, zones } = navigation.task;
  let atTakeoff = { id: TASK_ID, points, rules, zones, nextId: 2 };
  navigation.task = { ...navigation.task, atTakeoff };
  return { ...context, atTakeoff };
}

it('has the task at takeoff only while the points, the zones, or the rules differ', () => {
  let { atTakeoff, editor } = setupInFlight();
  let differs = () => editor.taskAtTakeoff === atTakeoff;
  expect(editor.taskAtTakeoff).toBeNull();

  let changes = [
    () => editor.reverse(),
    () => editor.add(point(2).target),
    () => editor.replace(point(1), point(3).target),
    () => editor.setZone(point(1), zoneFixture()),
    () => editor.setRuleSet('dmst'),
  ];
  for (let change of changes) {
    change();
    expect(differs()).toBe(true);
    editor.undo();
    expect(editor.taskAtTakeoff).toBeNull();
  }

  // The task sheet of the contest day can change these values without a new task.
  editor.setLimit('maximumStartHeight', 1500);
  editor.setLimit('maximumStartSpeed', 47.2);
  editor.setLimit('minimumFinishHeight', 550);
  expect(editor.taskAtTakeoff).toBeNull();

  // The new point has another ID at the same place.
  editor.remove(point(1));
  expect(differs()).toBe(true);
  editor.add(point(1).target);
  expect(editor.points.at(-1)!.id).not.toBe(1);
  expect(editor.taskAtTakeoff).toBeNull();
});

it('opens a copy of the task at takeoff after the earlier edits', async () => {
  let { copyTaskAtTakeoff, editor, publish, publishOther, reply, shown } = setupInFlight();

  editor.remove(point(1));
  editor.copyTaskAtTakeoff();
  expect(editor.switching).toBe(true);
  expect(copyTaskAtTakeoff).not.toHaveBeenCalled();
  await reply();
  publish(0);
  expect(copyTaskAtTakeoff).toHaveBeenCalledOnce();
  await reply();
  publishOther(0, 1);
  expect(editor.switching).toBe(false);
  expect(shown()).toEqual([0, 1]);
  expect(editor.hasSteps).toBe(false);
});
