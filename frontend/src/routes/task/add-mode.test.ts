import type { WaypointFeature } from '#lib/waypoints.js';

import { expect, it, vi } from 'vitest';

import { WAYPOINT_KIND } from '#lib/waypoints.js';
import { AddMode } from './add-mode.svelte';
import { AACHEN, MARBURG, PADERBORN, taskFixture } from './task.fixture';

type Target = typeof AACHEN | typeof MARBURG | typeof PADERBORN;
function waypoint({ name, latitudeDegrees, longitudeDegrees }: Target): {
  waypoint: WaypointFeature;
} {
  let kind = WAYPOINT_KIND.GLIDING_AIRFIELD;
  let rest = { sourceName: 'local.cup', kind, elevationMeters: 190, frequency: '', notes: '' };
  return {
    waypoint: {
      type: 'Feature',
      geometry: { type: 'Point', coordinates: [longitudeDegrees, latitudeDegrees] },
      properties: { id: name, name, ...rest },
    },
  };
}

function setup(...targets: Target[]) {
  let { taskEditor } = taskFixture(targets);
  let onStart = vi.fn<() => void>();
  let onEnd = vi.fn<() => void>();
  let mode = new AddMode({ taskEditor, onStart, onEnd });
  /** Runs an edit and lets the mode follow it, as the page does. */
  let run = (edit: () => void) => {
    edit();
    mode.follow();
  };
  let names = () =>
    taskEditor.points
      .map(({ target }) => (target.type === 'waypoint' ? target.name[0] : ''))
      .join('');
  return { mode, taskEditor, onStart, onEnd, run, names };
}

it('is active at the start for a task with fewer than two points', () => {
  expect(setup().mode.active).toBe(true);
  expect(setup(AACHEN).mode.active).toBe(true);
  expect(setup(AACHEN, MARBURG).mode.active).toBe(false);
});

it('adds a point with each tap and closes the task with a tap on the start', () => {
  let { mode, names, taskEditor, onEnd } = setup();

  mode.tap(waypoint(AACHEN), 1000);
  mode.tap(waypoint(MARBURG), 1100);
  mode.tap(waypoint(PADERBORN), 1200);
  expect(names()).toBe('AMP');
  expect(mode.active).toBe(true);

  // The start is another place than the last tap, so this is no double tap.
  mode.tap({ indexes: [0] }, 1300);
  expect(names()).toBe('AMPA');
  expect(taskEditor.closed).toBe(true);
  expect(mode.active).toBe(false);
  expect(onEnd).toHaveBeenCalledOnce();
});

it('ends with a tap on the last point, but not with the second tap of a double tap', () => {
  let { mode, names } = setup(AACHEN);

  mode.tap(waypoint(MARBURG), 1000);
  mode.tap({ indexes: [1] }, 1499);
  expect(mode.active).toBe(true);
  mode.tap({ indexes: [1] }, 1500);
  expect(mode.active).toBe(false);
  expect(names()).toBe('AM');
});

it('ends with a tap on the only point', () => {
  let { mode, names } = setup(AACHEN);

  mode.tap({ indexes: [0] }, 1000);
  expect(mode.active).toBe(false);
  expect(names()).toBe('A');
});

it('adds a turnpoint again that is not the last point', () => {
  let { mode, names } = setup(AACHEN, MARBURG, PADERBORN);
  mode.toggle();

  mode.tap({ indexes: [1] }, 1000);
  expect(names()).toBe('AMPM');
  // This circle now also has the last point.
  mode.tap({ indexes: [1, 3] }, 1200);
  expect(names()).toBe('AMPM');
  expect(mode.active).toBe(true);
});

it('adds points to a closed task until a tap on its last turnpoint or on its start', () => {
  for (let circle of [[2], [0, 3]]) {
    let { mode, names } = setup(AACHEN, MARBURG, AACHEN);
    mode.toggle();
    mode.tap(waypoint(PADERBORN), 1000);
    expect(names()).toBe('AMPA');

    mode.tap({ indexes: circle }, 2000);
    expect(mode.active).toBe(false);
    expect(names()).toBe('AMPA');
  }
});

it('starts again when an undo opens a task whose close ended the mode', () => {
  let { mode, taskEditor, run, onStart } = setup(AACHEN);
  run(() => mode.tap(waypoint(MARBURG), 1000));
  run(() => mode.close());
  expect(mode.active).toBe(false);

  run(() => taskEditor.undo());
  expect(mode.active).toBe(true);
  expect(onStart).toHaveBeenCalledOnce();
  run(() => taskEditor.redo());
  expect(mode.active).toBe(false);

  run(() => taskEditor.open());
  run(() => mode.close());
  run(() => taskEditor.undo());
  expect(mode.active).toBe(false);
});

it('knows for each close whether it ended the mode', () => {
  let { mode, taskEditor, run } = setup(AACHEN, MARBURG);
  run(() => mode.close());
  run(() => taskEditor.open());
  mode.toggle();
  run(() => mode.tap({ indexes: [0] }, 1000));
  run(() => taskEditor.undo());
  expect(mode.active).toBe(true);
  mode.toggle();
  run(() => taskEditor.undo());
  run(() => taskEditor.undo());
  expect(taskEditor.points).toHaveLength(2);
  expect(mode.active).toBe(false);
});

it('ends when a drag closes the task, and starts again with the undo of this drag', () => {
  let { mode, taskEditor, run, names } = setup(AACHEN, MARBURG, PADERBORN);
  let [start, , finish] = taskEditor.points;
  mode.toggle();
  run(() => taskEditor.relocate(taskEditor.points[1], AACHEN));
  run(() => taskEditor.relocate(taskEditor.points[1], MARBURG));
  expect(mode.active).toBe(true);

  run(() => taskEditor.previewRelocate(finish, AACHEN));
  expect(mode.active).toBe(true);
  run(() => taskEditor.relocate(finish, AACHEN));
  expect(names()).toBe('AMA');
  expect(mode.active).toBe(false);
  run(() => taskEditor.undo());
  expect(mode.active).toBe(true);
  run(() => taskEditor.redo());
  expect(mode.active).toBe(false);
  run(() => taskEditor.undo());
  run(() => taskEditor.relocate(start, PADERBORN));
  expect(names()).toBe('PMP');
  expect(mode.active).toBe(false);
});

it('does not start with the undo of a drag that closed the task outside of the mode', () => {
  let { mode, taskEditor, run } = setup(AACHEN, MARBURG, PADERBORN);
  let finish = taskEditor.points[2];
  mode.toggle();
  run(() => taskEditor.relocate(finish, AACHEN));
  run(() => taskEditor.relocate(finish, PADERBORN));
  run(() => taskEditor.relocate(finish, AACHEN));
  run(() => taskEditor.undo());
  expect(taskEditor.closed).toBe(false);
  expect(mode.active).toBe(false);
});

it('stays active when a drag moves a turnpoint of a closed task or opens the task', () => {
  let { mode, taskEditor, run } = setup(AACHEN, MARBURG, AACHEN);
  mode.toggle();
  run(() => taskEditor.relocate(taskEditor.points[1], PADERBORN));
  expect(taskEditor.closed).toBe(true);
  expect(mode.active).toBe(true);
  run(() => taskEditor.relocate(taskEditor.points[2], MARBURG));
  expect(mode.active).toBe(true);
  run(() => taskEditor.undo());
  expect(taskEditor.closed).toBe(true);
  expect(mode.active).toBe(true);
});

it('starts when the task loses its last point and ends when all points come back', () => {
  let { mode, taskEditor, run } = setup(AACHEN, MARBURG);

  run(() => taskEditor.remove(taskEditor.points[0]));
  expect(mode.active).toBe(false);
  run(() => taskEditor.remove(taskEditor.points[0]));
  expect(mode.active).toBe(true);
  // This drops the changes, as after a rejected command.
  run(() => taskEditor.changeMode({ replay: false }));
  expect(taskEditor.points).toHaveLength(2);
  expect(mode.active).toBe(false);
});

it('stays active when an undo removes and a redo adds the first points', () => {
  let { mode, taskEditor, run } = setup();
  run(() => mode.tap(waypoint(AACHEN), 1000));
  run(() => mode.tap(waypoint(MARBURG), 2000));

  for (let step of [() => taskEditor.undo(), () => taskEditor.redo()]) {
    run(step);
    run(step);
    expect(mode.active).toBe(true);
  }
});

it('starts again for another task only when this one has fewer than two points', () => {
  let { mode, taskEditor } = setup(AACHEN, MARBURG);
  mode.toggle();
  mode.reset();
  expect(mode.active).toBe(false);
  taskEditor.remove(taskEditor.points[0]);
  mode.reset();
  expect(mode.active).toBe(true);
});
