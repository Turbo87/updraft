import type { NavigationTarget } from '#lib/protocol/generated/NavigationTarget.js';
import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';

import { expect, it } from 'vitest';

import { taskLegs, totalDistance } from '#lib/task/legs.js';
import { RACING_ZONES, zoneFixture } from '#lib/task/zones.fixture.js';
import { InsertionPreview } from './insertion-preview.svelte';
import { AACHEN, MARBURG, PADERBORN, taskFixture } from './task.fixture';

/** Between Marburg and Paderborn. */
const KORBACH = { ...AACHEN, name: 'Korbach', latitudeDegrees: 51.3, longitudeDegrees: 8.9 };
/** Between Aachen and Marburg. */
const SIEGEN = { ...AACHEN, name: 'Siegen', latitudeDegrees: 50.9, longitudeDegrees: 8 };

function setup(...targets: NavigationTarget[]) {
  return setupWithZones(RACING_ZONES, targets);
}

function setupWithZones(zones: RuleSetZones, targets: NavigationTarget[]) {
  let { taskEditor } = taskFixture(targets);
  let preview = new InsertionPreview(taskEditor, () => zones);
  let names = () =>
    taskEditor.points
      .map(({ target }) => (target.type === 'waypoint' ? target.name[0] : '?'))
      .join('');
  return { preview, taskEditor, names };
}

it('shows a waypoint in the leg with the smallest detour and inserts it', () => {
  let { preview, taskEditor, names } = setup(AACHEN, MARBURG, PADERBORN, AACHEN);
  expect(preview.current).toBeNull();

  preview.show(KORBACH);
  expect(names()).toBe('AMKPA');
  expect(preview.current).toMatchObject({ id: 4, index: 2 });
  expect(Math.round(preview.current!.detourMeters)).toBe(1187);
  expect(taskEditor.canUndo).toBe(false);

  preview.show(SIEGEN);
  expect(names()).toBe('ASMPA');
  preview.insert();
  expect(names()).toBe('ASMPA');
  expect(preview.current).toBeNull();
  expect(taskEditor.lastChange).toEqual({ change: 'insert', by: 'edit' });
  taskEditor.undo();
  expect(names()).toBe('AMPA');
});

it('uses the total distance to the edge of the finish cylinder for the detour', () => {
  let finish = zoneFixture({ r1Meters: 20_000, distanceToEdge: true });
  let zones = { ...RACING_ZONES, finish };
  let { preview, taskEditor } = setupWithZones(zones, [MARBURG, PADERBORN, AACHEN]);
  let total = () => totalDistance(taskLegs(taskEditor.points, zones));
  let before = total();
  // The new point is inside of the finish cylinder, so the last leg is 0.
  preview.show({ ...AACHEN, latitudeDegrees: 50.9 });
  expect(preview.current!.index).toBe(2);
  expect(preview.current!.detourMeters).toBeCloseTo(total() - before);
  // The leg to Paderborn does not end at the edge.
  preview.show({ ...PADERBORN, latitudeDegrees: 51.65 });
  expect(preview.current!.index).toBe(1);
  expect(preview.current!.detourMeters).toBeCloseTo(total() - before);
});

it('goes through all legs from the smallest to the largest detour', () => {
  let { preview, names } = setup(AACHEN, MARBURG, PADERBORN, AACHEN);
  preview.show(KORBACH);
  expect(preview.current!.hasOtherLeg).toBe(true);
  let detours = [preview.current!.detourMeters];
  for (let expected of ['AMPKA', 'AKMPA', 'AMKPA', 'AMPKA']) {
    preview.showOtherLeg();
    expect(names()).toBe(expected);
    detours.push(preview.current!.detourMeters);
  }
  expect(detours.slice(0, 3)).toEqual(detours.slice(0, 3).toSorted((a, b) => a - b));
  expect(detours[3]).toBe(detours[0]);
});

it('uses the later leg when the detours are equal', () => {
  let { preview, names } = setup(AACHEN, MARBURG, AACHEN);
  preview.show(SIEGEN);
  expect(names()).toBe('AMSA');
  preview.showOtherLeg();
  expect(names()).toBe('ASMA');
  preview.showOtherLeg();
  expect(names()).toBe('AMSA');
});

it('stays in its leg at another place', () => {
  let { preview, names } = setup(AACHEN, MARBURG, PADERBORN, AACHEN);
  preview.show(KORBACH);
  preview.moveTo(SIEGEN);
  expect(names()).toBe('AMSPA');
  expect(preview.current).toMatchObject({ id: 4, index: 2 });
  // The order of the legs depends on the new place, where this leg has the largest detour.
  preview.showOtherLeg();
  expect(names()).toBe('ASMPA');
  preview.showOtherLeg();
  expect(names()).toBe('AMPSA');
});

it('leaves out the legs from and to the place of the waypoint', () => {
  let { preview, names } = setup(AACHEN, MARBURG, PADERBORN, AACHEN);
  preview.show(SIEGEN);
  preview.moveTo(PADERBORN);
  expect(names()).toBe('APMPA');
  expect(preview.current!.hasOtherLeg).toBe(false);
  preview.showOtherLeg();
  expect(names()).toBe('APMPA');
});

it('ends without a change of the task', () => {
  let { preview, taskEditor, names } = setup(AACHEN, MARBURG);
  preview.show(SIEGEN);
  expect(preview.current!.hasOtherLeg).toBe(false);
  preview.cancel();
  expect(names()).toBe('AM');
  expect(preview.current).toBeNull();
  expect(taskEditor.lastChange).toBeNull();

  preview.show(SIEGEN);
  taskEditor.undo();
  expect(names()).toBe('AM');
  expect(preview.current).toBeNull();

  taskEditor.reverse();
  taskEditor.undo();
  preview.show(SIEGEN);
  taskEditor.redo();
  expect(names()).toBe('MA');
  expect(preview.current).toBeNull();
});

it('does not take or cancel the preview of a drag', () => {
  let { preview, taskEditor, names } = setup(AACHEN, MARBURG);
  preview.show(SIEGEN);
  // The dragged point gets the ID that the new point had.
  taskEditor.previewInsert(KORBACH, 1);
  expect(preview.current).toBeNull();
  preview.cancel();
  expect(names()).toBe('AKM');
});
