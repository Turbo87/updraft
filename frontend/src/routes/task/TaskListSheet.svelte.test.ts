import type { ComponentProps } from 'svelte';
import type { OtherTask } from '#lib/protocol/generated/OtherTask.js';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import { TASK_ID } from '#lib/task/task.fixture.js';
import { AACHEN, MARBURG, otherTaskFixture, PADERBORN, taskFixture } from './task.fixture';
import TaskListSheet from './TaskListSheet.svelte';

const NOW = new Date(2026, 11, 27, 12, 0).getTime();
const DAY = 24 * 60 * 60 * 1000;

const sheet = page.getByRole('region', { name: 'Tasks', exact: true });
const rows = sheet.getByRole('listitem');

const OTHERS: OtherTask[] = [
  otherTaskFixture([AACHEN, PADERBORN], { id: 'old', editedAt: NOW - 21 * DAY }),
  otherTaskFixture([AACHEN, PADERBORN, AACHEN], { id: 'new', editedAt: NOW - DAY }),
];

async function renderSheet(props: Partial<ComponentProps<typeof TaskListSheet>> = {}) {
  await render(TaskListSheet, {
    ...taskFixture([AACHEN, MARBURG, PADERBORN, AACHEN]),
    otherTasks: OTHERS,
    distanceUnit: 'km',
    now: NOW,
    size: 'full',
    onCoveredArea: () => {},
    onOpen: () => {},
    onEdit: () => {},
    removedTasks: [],
    onUndoRemoval: () => {},
    onTakeoff: () => {},
    onNew: () => {},
    onBack: () => {},
    onClose: () => {},
    ...props,
  });
}

it('shows the open task first and then the last edited one', async () => {
  await renderSheet();

  await expect.element(rows).toHaveLength(3);
  await expect
    .element(rows.nth(0))
    .toHaveTextContent(
      '480 km · Triangle Active · Racing · DAeC SWO Marburg Schönstadt, Paderborn Haxterberg',
    );
  await expect
    .element(rows.nth(1))
    .toHaveTextContent(
      '409 km · Out and return Racing · DAeC SWO · Yesterday Paderborn Haxterberg',
    );
  await expect
    .element(rows.nth(2))
    .toHaveTextContent(
      '205 km · Goal flight Racing · DAeC SWO · Dec 6 Aachen Merzbrück, Paderborn Haxterberg',
    );
  let active = rows.nth(0).getByRole('button').first();
  await expect.element(active).toHaveAttribute('aria-current', 'true');
});

it('shows the name as the title and moves the distance and the shape below it', async () => {
  let open = taskFixture([AACHEN, MARBURG], { name: 'Task A' });
  await renderSheet({ ...open, otherTasks: [{ ...OTHERS[1], name: 'Task B' }] });

  await expect
    .element(rows.nth(0))
    .toHaveTextContent(
      'Task A 185 km · Goal flight Active · Racing · DAeC SWO Aachen Merzbrück, Marburg Schönstadt',
    );
  await expect
    .element(rows.nth(1))
    .toHaveTextContent(
      'Task B 409 km · Out and return Racing · DAeC SWO · Yesterday Paderborn Haxterberg',
    );
});

it('gives the ID of the tapped task', async () => {
  let onOpen = vi.fn<(id: string) => void>();
  let onEdit = vi.fn<(id: string) => void>();
  await renderSheet({ onOpen, onEdit, otherTasks: [{ ...OTHERS[0], name: 'Task B' }] });

  await rows.nth(1).getByRole('button').first().click();
  await rows.nth(0).getByRole('button').first().click();
  expect(onOpen.mock.calls).toEqual([['old'], [TASK_ID]]);
  expect(onEdit).not.toHaveBeenCalled();
  await sheet.getByRole('button', { name: 'Edit Task B' }).click();
  await sheet.getByRole('button', { name: 'Edit 480 km · Triangle' }).click();
  expect(onEdit.mock.calls).toEqual([['old'], [TASK_ID]]);
  expect(onOpen).toHaveBeenCalledTimes(2);
});

it('opens a new task with the fixed button', async () => {
  let onNew = vi.fn<() => void>();
  await renderSheet({ onNew, size: 'peek' });

  await sheet.getByRole('button', { name: 'New task' }).click();
  expect(onNew).toHaveBeenCalledOnce();
});

it('does not show an empty task', async () => {
  await renderSheet(taskFixture([]));

  await expect.element(rows).toHaveLength(2);
  await expect.element(sheet.getByText('Active')).not.toBeInTheDocument();
});

it('shows the open task with the changes that the core has not published', async () => {
  let { task, taskEditor } = taskFixture([AACHEN, MARBURG]);
  await renderSheet({ task, taskEditor });
  taskEditor.add(AACHEN);
  await expect.element(rows.nth(0)).toHaveTextContent('Out and return');
});

it('cuts the turnpoints after one line', async () => {
  let turnpoints = Array.from({ length: 8 }, (_, index) => (index % 2 ? MARBURG : PADERBORN));
  let long = otherTaskFixture([AACHEN, ...turnpoints, AACHEN], { id: 'long' });
  await renderSheet({ otherTasks: [long, OTHERS[0]] });

  await expect.element(rows).toHaveLength(3);
  let heights = rows.elements().map((row) => row.clientHeight);
  expect(new Set(heights).size).toBe(1);
});

it('shows a rejected change', async () => {
  let { task, taskEditor } = taskFixture([AACHEN]);
  taskEditor.failed = true;
  await renderSheet({ task, taskEditor });
  await expect
    .element(sheet.getByRole('alert'))
    .toHaveTextContent('The task change failed or was not saved.');
});

it('has an undo button for each removed task', async () => {
  let onUndoRemoval = vi.fn<(id: string) => void>();
  let [old, recent] = OTHERS;
  let removedTasks = [old, { ...recent, name: 'Task B' }].map((task) => ({ task, wasOpen: false }));
  await renderSheet({ otherTasks: [], removedTasks, onUndoRemoval });

  await expect.element(rows).toHaveLength(3);
  await expect.element(rows.nth(1)).toHaveTextContent('Task B removed Undo');
  await expect.element(rows.nth(2)).toHaveTextContent('205 km · Goal flight removed Undo');
  await sheet.getByRole('button', { name: 'Undo: Task B removed' }).click();
  expect(onUndoRemoval).toHaveBeenCalledExactlyOnceWith('new');
});

it('shows the task at takeoff first after a change in flight', async () => {
  let onTakeoff = vi.fn<() => void>();
  let atTakeoff = otherTaskFixture([AACHEN, MARBURG], {
    id: TASK_ID,
    name: 'Task A',
    editedAt: NOW - DAY,
  });
  let { task, taskEditor } = taskFixture([AACHEN, MARBURG], { atTakeoff });
  await renderSheet({ task, taskEditor, otherTasks: [], onTakeoff });
  await expect.element(rows).toHaveLength(1);

  taskEditor.add(AACHEN);
  await expect.element(rows).toHaveLength(2);
  await expect
    .element(rows.nth(0))
    .toHaveTextContent(
      'Task at takeoff Task A 185 km · Goal flight Racing · DAeC SWO Aachen Merzbrück, Marburg Schönstadt',
    );
  await expect.element(rows.nth(1)).toHaveTextContent('Out and return Active');
  await rows.nth(0).getByRole('button').click();
  expect(onTakeoff).toHaveBeenCalledOnce();
});
