import { tick } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import MapButtons from './MapButtons.svelte';
import { AACHEN, MARBURG, PADERBORN, taskFixture } from './task.fixture';

const undo = page.getByRole('button', { name: 'Undo' });
const redo = page.getByRole('button', { name: 'Redo' });
const message = page.getByRole('status');
const covered = { bottom: 100, left: 0 };

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] });
});
afterEach(() => {
  vi.useRealTimers();
});

it('shows undo and redo from the first change on, always at the same place', async () => {
  let { taskEditor } = taskFixture([AACHEN]);
  await render(MapButtons, { covered, taskEditor, onShowAll: () => {} });
  await expect.element(page.getByRole('button', { name: 'Show the whole task' })).toBeVisible();
  await expect.element(undo).not.toBeInTheDocument();
  await expect.element(redo).not.toBeInTheDocument();

  taskEditor.add(MARBURG);
  await expect.element(undo).toBeEnabled();
  await expect.element(redo).toBeDisabled();
  let places = () => [undo, redo].map((button) => button.element().getBoundingClientRect());
  let before = places();

  await undo.click();
  expect(taskEditor.points).toHaveLength(1);
  await expect.element(undo).toBeDisabled();
  expect(places()).toEqual(before);

  await redo.click();
  expect(taskEditor.points).toHaveLength(2);
  await expect.element(redo).toBeDisabled();
  expect(places()).toEqual(before);
});

it('hides undo and redo for a page with another undo', async () => {
  let { taskEditor } = taskFixture([AACHEN]);
  taskEditor.add(MARBURG);
  await render(MapButtons, { covered, taskEditor, showsHistory: false, onShowAll: () => {} });
  await expect.element(page.getByRole('button', { name: 'Show the whole task' })).toBeVisible();
  await expect.element(undo).not.toBeInTheDocument();
  await expect.element(redo).not.toBeInTheDocument();
});

it('undoes a preview also without an earlier change', async () => {
  let { taskEditor } = taskFixture([AACHEN, MARBURG]);
  taskEditor.previewInsert(PADERBORN, 1);
  let { rerender } = await render(MapButtons, { covered, taskEditor, previewing: true });
  await expect.element(redo).toBeDisabled();
  await undo.click();
  expect(taskEditor.points).toHaveLength(2);
  await rerender({ previewing: false });
  await expect.element(undo).not.toBeInTheDocument();
});

it('shows the whole task only on request', async () => {
  let { taskEditor } = taskFixture([AACHEN]);
  let onShowAll = vi.fn<() => void>();
  let { rerender } = await render(MapButtons, { covered, taskEditor, onShowAll });
  let showAll = page.getByRole('button', { name: 'Show the whole task' });

  await showAll.click();
  expect(onShowAll).toHaveBeenCalledOnce();
  await rerender({ onShowAll: undefined });
  await expect.element(showAll).not.toBeInTheDocument();
});

it('names each change, each undo, and each redo for 3 seconds', async () => {
  let { taskEditor } = taskFixture([AACHEN, MARBURG]);
  await render(MapButtons, { covered, taskEditor });
  await expect.element(message).toHaveTextContent('');

  for (let [change, text] of [
    [() => taskEditor.close(), 'Task closed'],
    [() => taskEditor.open(), 'Task opened'],
    [() => taskEditor.add(PADERBORN), 'Point added'],
    [() => taskEditor.insert(AACHEN, 1), 'Point inserted'],
    [() => taskEditor.replace(taskEditor.points[0], PADERBORN), 'Point replaced'],
    [() => taskEditor.relocate(taskEditor.points[0], AACHEN), 'Point moved'],
    [() => taskEditor.move(taskEditor.points[0], 1), 'Order changed'],
    [() => taskEditor.reverse(), 'Direction reversed'],
    [() => taskEditor.setLimit('maximumStartHeight', 1500), 'Max. start height changed'],
    [() => taskEditor.setLimit('maximumStartSpeed', 47.2), 'Max. start speed changed'],
    [() => taskEditor.setLimit('minimumFinishHeight', 550), 'Min. finish height changed'],
    [() => taskEditor.remove(taskEditor.points[0]), 'Point removed'],
    [() => taskEditor.undo(), 'Undone: Point removed'],
    [() => taskEditor.redo(), 'Redone: Point removed'],
  ] as const) {
    change();
    await expect.element(message).toHaveTextContent(text);
    vi.advanceTimersByTime(2000);
  }
  await tick();
  expect(message.element()).toHaveTextContent('Redone: Point removed');
  vi.advanceTimersByTime(1000);
  await tick();
  expect(message.element()).toHaveTextContent('');
});

it('announces two equal changes', async () => {
  let { taskEditor } = taskFixture([AACHEN, MARBURG, PADERBORN]);
  await render(MapButtons, { covered, taskEditor });

  taskEditor.remove(taskEditor.points[0]);
  await expect.element(message).toHaveTextContent('Point removed');
  let first = message.element().firstElementChild;
  taskEditor.remove(taskEditor.points[0]);
  await tick();
  // A screen reader announces only a change of the DOM.
  expect(message.element().firstElementChild).not.toBe(first);
  expect(message.element()).toHaveTextContent('Point removed');
});

it('does not name a change from before', async () => {
  let { taskEditor } = taskFixture([AACHEN, MARBURG]);
  taskEditor.reverse();
  await render(MapButtons, { covered, taskEditor });

  await expect.element(undo).toBeVisible();
  expect(message.element()).toHaveTextContent('');
});

it('names a change from the time when the sheet covered the map', async () => {
  let { taskEditor } = taskFixture([AACHEN, MARBURG]);
  let { rerender } = await render(MapButtons, { covered, taskEditor, hidden: true });
  taskEditor.add(PADERBORN);
  await tick();
  expect(message.query()).toBeNull();

  await rerender({ hidden: false });
  await expect.element(message).toHaveTextContent('Point added');
});

it('shows the hint whenever there is no message, but no message for a new point', async () => {
  let { taskEditor } = taskFixture([AACHEN]);
  let { component, rerender } = await render(MapButtons, { covered, taskEditor, hint: 'Tap here' });
  await expect.element(message).toHaveTextContent('Tap here');

  taskEditor.add(MARBURG);
  await tick();
  expect(message.element()).toHaveTextContent('Tap here');
  taskEditor.undo();
  await expect.element(message).toHaveTextContent('Undone: Point added');
  // The hint is more important than the message of an earlier change.
  taskEditor.add(PADERBORN);
  await expect.element(message).toHaveTextContent('Tap here');

  component.showMessage('No waypoint here');
  await expect.element(message).toHaveTextContent('No waypoint here');
  vi.advanceTimersByTime(3000);
  await expect.element(message).toHaveTextContent('Tap here');

  taskEditor.close();
  await rerender({ hint: undefined });
  await expect.element(message).toHaveTextContent('Task closed');
  vi.advanceTimersByTime(3000);
  await expect.element(message).toHaveTextContent('');
});

it('keeps a tap on the text away from the map', async () => {
  let { taskEditor } = taskFixture([AACHEN]);
  let { container } = await render(MapButtons, { covered, taskEditor, hint: 'Tap here' });
  container.style.pointerEvents = 'none';

  let { x, y, width, height } = message.element().firstElementChild!.getBoundingClientRect();
  let hit = document.elementFromPoint(x + width / 2, y + height / 2);
  expect(hit).toBe(message.element().firstElementChild);
});
