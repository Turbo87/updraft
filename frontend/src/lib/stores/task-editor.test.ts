import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { TaskCommand } from '#lib/protocol/generated/TaskCommand.js';
import type { Topic } from '#lib/protocol/generated/Topic.js';

import { afterEach, expect, it, vi } from 'vitest';

import { NavigationStore } from './navigation.svelte';
import { TaskEditor } from './task-editor.svelte';

afterEach(() => {
  vi.restoreAllMocks();
});

function waypoint(name: string): NavigationTarget {
  return {
    type: 'waypoint',
    name,
    latitudeDegrees: 50,
    longitudeDegrees: 6,
    elevationMeters: 100,
  };
}

function point(id: number) {
  return { id, target: waypoint(`Point ${id}`) };
}

/** Creates an editor for a task that the core published with points of the given IDs. */
function setup(...ids: number[]) {
  let replies: PromiseWithResolvers<boolean>[] = [];
  let changeTask = vi.fn<(command: TaskCommand) => Promise<boolean>>(() => {
    let reply = Promise.withResolvers<boolean>();
    replies.push(reply);
    return reply.promise;
  });
  let navigation = new NavigationStore();
  let editor = new TaskEditor({ changeTask }, navigation);

  function publish(...ids: number[]) {
    let topic: Topic = {
      topic: 'task',
      value: {
        points: ids.map(point),
        nextId: Math.max(navigation.task.nextId, ...ids.map((id) => id + 1)),
        target: null,
        progress: { reached: 0, start: null, finish: null },
      },
    };
    navigation.apply(topic);
    editor.apply(topic);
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
    return changeTask.mock.calls.map(([command]) =>
      command.type === 'setPoints' ? command.points.map(({ id }) => id) : command,
    );
  }
  let shown = () => editor.points.map(({ id }) => id);

  publish(...ids);
  return { editor, navigation, publish, reply, sent, shown };
}

it('shows fast edits at once and sends them in order', async () => {
  let { editor, navigation, publish, reply, sent, shown } = setup(0, 1);

  editor.add(waypoint('Point 2'));
  editor.add(waypoint('Point 3'));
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

it('selects a new point after the core has it', async () => {
  let { editor, publish, reply, sent } = setup(0, 1);

  editor.add(waypoint('Point 2'));
  editor.select(point(2));
  publish(0, 1, 2);
  await reply();

  expect(sent()).toEqual([[0, 1, 2], { type: 'select', id: 2 }]);
});

it('gives new IDs to the points after a stop', async () => {
  let { editor, publish, reply, sent, shown } = setup(0, 1);

  editor.stop();
  expect(shown()).toEqual([]);
  editor.add(waypoint('Point 2'));
  publish();
  await reply();

  expect(sent()).toEqual([{ type: 'stop' }, [2]]);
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

it('drops the edits and ignores the last reply after a reset', async () => {
  let { editor, publish, reply, sent, shown } = setup(0, 1);

  editor.remove(point(0));
  editor.remove(point(1));
  editor.previewMove(point(1), 0);
  editor.reset();
  publish(5, 6);
  await reply(new Error('rejected'));

  expect(editor.failed).toBe(false);
  expect(shown()).toEqual([5, 6]);
  expect(sent()).toEqual([[1]]);
});
