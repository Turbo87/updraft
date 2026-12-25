import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import MapButtons from './MapButtons.svelte';
import { AACHEN, MARBURG, taskFixture } from './task.fixture';

const undo = page.getByRole('button', { name: 'Undo' });
const redo = page.getByRole('button', { name: 'Redo' });
const covered = { bottom: 100, left: 0 };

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
