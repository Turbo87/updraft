import type { ComponentProps } from 'svelte';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../app.css';

import { AACHEN, otherTaskFixture, PADERBORN } from './task.fixture';
import TaskDetailsSheet from './TaskDetailsSheet.svelte';

const NOW = new Date(2026, 11, 27, 12, 0).getTime();

const sheet = page.getByRole('region', { name: 'Edit task', exact: true });
const field = sheet.getByRole('textbox', { name: 'Name' });

function renderSheet(props: Partial<ComponentProps<typeof TaskDetailsSheet>> = {}) {
  return render(TaskDetailsSheet, {
    task: otherTaskFixture([AACHEN, PADERBORN], { id: 'other', name: 'Task B', editedAt: NOW }),
    active: false,
    distanceUnit: 'km',
    now: NOW,
    rejected: false,
    size: 'full',
    onCoveredArea: () => {},
    onFocus: () => {},
    onRename: () => {},
    onCopy: () => {},
    onRemove: () => {},
    onBack: () => {},
    onClose: () => {},
    ...props,
  });
}

it('saves a changed name after Enter and after the pilot leaves the field', async () => {
  let onRename = vi.fn();
  await renderSheet({ onRename });
  await expect.element(field).toHaveValue('Task B');
  await expect
    .element(sheet)
    .toHaveTextContent(
      '205 km · Goal flight Racing · DAeC SWO · Today Aachen Merzbrück, Paderborn Haxterberg',
    );

  await field.fill('  Club championship ');
  expect(onRename).not.toHaveBeenCalled();
  await userEvent.keyboard('{Enter}');
  await expect.element(field).toHaveValue('Club championship');
  await expect.element(field).not.toHaveFocus();
  await field.click();
  await userEvent.tab();
  expect(onRename).toHaveBeenCalledExactlyOnceWith('Club championship');

  await field.fill(' ');
  await userEvent.tab();
  expect(onRename).toHaveBeenLastCalledWith(null);
});

it('saves the name when the page closes before the pilot leaves the field', async () => {
  let onRename = vi.fn();
  let { unmount } = await renderSheet({ onRename });
  await field.fill('Task C');
  await unmount();
  expect(onRename).toHaveBeenCalledExactlyOnceWith('Task C');
});

it('saves the name of a copy that the number made longer than the limit', async () => {
  let onRename = vi.fn<(name: string | null) => void>();
  let name = `${'A'.repeat(50)} (2)`;
  await renderSheet({ onRename, task: otherTaskFixture([AACHEN], { id: 'copy', name }) });
  await field.click();
  await userEvent.keyboard('{Backspace}{Enter}');
  await expect.element(field).not.toHaveFocus();
  expect(onRename).toHaveBeenCalledOnce();
  expect(onRename.mock.calls[0][0]).toHaveLength(name.length - 1);
});

it('saves the name before a copy and before a removal, which also gets it', async () => {
  let calls: string[] = [];
  await renderSheet({
    onRename: (name) => calls.push(`name ${name}`),
    onCopy: () => calls.push('copy'),
    onRemove: ({ id, name }) => calls.push(`remove ${id} ${name}`),
  });
  await field.fill('Task C');
  await sheet.getByRole('button', { name: 'Copy' }).click();
  await field.fill('Task D ');
  await sheet.getByRole('button', { name: 'Remove' }).click();
  expect(calls).toEqual(['name Task C', 'copy', 'name Task D', 'remove other Task D']);
});
