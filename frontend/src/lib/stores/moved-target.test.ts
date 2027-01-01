import type { LatLon } from '#lib/protocol/generated/LatLon.js';
import type { TargetPreview } from '#lib/protocol/generated/TargetPreview.js';
import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';

import { expect, it, vi } from 'vitest';

import { publishedTaskFixture, TASK_ID, taskValuesFixture } from '#lib/task/task.fixture.js';
import { AAT_RULES, AAT_ZONES } from '#lib/task/zones.fixture.js';
import { MovedTarget } from './moved-target.svelte';
import { NavigationStore } from './navigation.svelte';

const CENTERS = [50, 51, 52, 50].map((latitude) => at(latitude));
const AUTOMATIC = taskValuesFixture({ route: CENTERS });

function at(latitudeDegrees: number): LatLon {
  return { latitudeDegrees, longitudeDegrees: 6 };
}

/** Returns the values with a manual target of the first area at this latitude. */
function valuesAt(latitude: number): TaskValues {
  return { ...AUTOMATIC, route: CENTERS.with(1, at(latitude)), manualTargets: [1] };
}

function setup() {
  let navigation = new NavigationStore();
  let points = CENTERS.map((center, id) => ({
    id,
    target: { type: 'mapPosition' as const, ...center },
  }));
  let task = publishedTaskFixture({ points, rules: AAT_RULES, zones: AAT_ZONES, target: 1 });
  navigation.apply({ topic: 'task', value: task });
  navigation.apply({ topic: 'taskValues', value: AUTOMATIC });
  let replies: PromiseWithResolvers<TargetPreview>[] = [];
  let previewTarget = vi.fn(() => {
    let reply = Promise.withResolvers<TargetPreview>();
    replies.push(reply);
    return reply.promise;
  });
  let target = new MovedTarget({ previewTarget }, navigation);
  return {
    navigation,
    previewTarget,
    target,
    move: (latitude: number) => target.move({ taskId: TASK_ID, id: 1, position: at(latitude) }),
    /** Answers the oldest request with a target at this latitude. */
    async reply(latitude: number) {
      replies.shift()!.resolve({ taskValues: valuesAt(latitude), navigation: null });
      await flush();
    },
    async fail() {
      replies.shift()!.reject(new Error('Rejected'));
      await flush();
    },
    publish(taskValues: TaskValues) {
      navigation.apply({ topic: 'taskValues', value: taskValues });
      target.refresh();
    },
  };
}

async function flush() {
  await new Promise((resolve) => setTimeout(resolve));
}

it('shows each place, and skips those that are old when the core replies', async () => {
  let { navigation, previewTarget, target, move, reply } = setup();
  move(51.1);
  move(51.2);
  move(51.3);
  expect(target.dragged).toBe(true);
  expect(navigation.taskValues).toEqual(AUTOMATIC);
  await reply(51.1);
  expect(navigation.taskValues).toEqual(valuesAt(51.1));
  await reply(51.3);
  expect(navigation.taskValues).toEqual(valuesAt(51.3));
  expect(previewTarget.mock.calls).toEqual([
    [TASK_ID, 1, at(51.1)],
    [TASK_ID, 1, at(51.3)],
  ]);
});

it('follows the flight while the finger does not move', async () => {
  let { navigation, previewTarget, move, reply, publish } = setup();
  move(51.1);
  await reply(51.1);
  publish({ ...AUTOMATIC, distanceMeters: 1 });
  expect(previewTarget).toHaveBeenCalledTimes(2);
  // The published values must not show during the drag.
  expect(navigation.taskValues).toEqual(valuesAt(51.1));
  await reply(51.1);
  expect(previewTarget).toHaveBeenCalledTimes(2);
});

it('shows the published values again after a cancel, also when a reply comes later', async () => {
  let { navigation, target, move, reply, publish } = setup();
  move(51.1);
  await reply(51.1);
  move(51.2);
  target.cancel();
  expect(target.dragged).toBe(false);
  expect(navigation.taskValues).toEqual(AUTOMATIC);
  await reply(51.2);
  publish(AUTOMATIC);
  expect(navigation.taskValues).toEqual(AUTOMATIC);
});

it('keeps the dropped place until the core accepts and publishes it', async () => {
  let { navigation, target, move, reply, publish } = setup();
  let published = { ...valuesAt(51.1), distanceMeters: 1 };
  move(51.1);
  await reply(51.1);
  let change = Promise.withResolvers<boolean>();
  target.drop(change.promise);
  expect(target.dragged).toBe(false);
  // These can be the values of a clock tick from before the command.
  publish(AUTOMATIC);
  expect(navigation.taskValues).toEqual(valuesAt(51.1));
  publish(published);
  change.resolve(true);
  await flush();
  expect(navigation.taskValues).toEqual(published);
});

it('keeps the dropped place when the reply arrives before the new values', async () => {
  let { navigation, target, move, reply, publish } = setup();
  move(51.1);
  target.drop(Promise.resolve(true));
  await flush();
  target.refresh();
  await reply(51.1);
  expect(navigation.taskValues).toEqual(valuesAt(51.1));
  let published = { ...valuesAt(51.1), distanceMeters: 1 };
  publish(published);
  expect(navigation.taskValues).toEqual(published);
});

it('shows the published place after a rejected drop', async () => {
  let { navigation, target, move, reply } = setup();
  move(51.1);
  await reply(51.1);
  target.drop(Promise.resolve(false));
  await flush();
  expect(navigation.taskValues).toEqual(AUTOMATIC);

  // The result of an earlier drop does not end the next drag.
  let change = Promise.withResolvers<boolean>();
  target.drop(change.promise);
  move(51.2);
  change.resolve(false);
  await reply(51.2);
  expect(navigation.taskValues).toEqual(valuesAt(51.2));
});

it('keeps the place of a second drop after the reply to the first one', async () => {
  let { navigation, target, move, reply, publish } = setup();
  let first = Promise.withResolvers<boolean>();
  move(51.1);
  await reply(51.1);
  target.drop(first.promise);
  publish(valuesAt(51.1));
  await reply(51.1);
  move(51.2);
  target.drop(new Promise(() => {}));
  first.resolve(true);
  await reply(51.2);
  expect(navigation.taskValues).toEqual(valuesAt(51.2));
});

it('goes on after a preview that fails', async () => {
  let warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
  let { navigation, move, reply, fail } = setup();
  move(51.1);
  await reply(51.1);
  move(51.2);
  await fail();
  expect(navigation.taskValues).toEqual(valuesAt(51.1));
  move(51.3);
  await reply(51.3);
  expect(navigation.taskValues).toEqual(valuesAt(51.3));
  expect(warn).toHaveBeenCalledOnce();
  warn.mockRestore();
});
