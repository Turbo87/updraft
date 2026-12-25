import type { BuddyColor } from '#lib/protocol/generated/BuddyColor.js';
import type { TrafficRecords } from '#lib/protocol/generated/TrafficRecords.js';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import { trafficRecord } from '#lib/traffic.fixture.js';
import { withViewport } from '#lib/viewport.fixture.js';
import BuddyColors from './BuddyColors.svelte';

const ID = 'ABC123';

/** Renders the colors with records that follow each change, as in the app. */
async function renderColors(records: TrafficRecords = {}) {
  let onChange = vi.fn(async (color: BuddyColor | null) => {
    let lastBuddyColor = color ? null : (records[ID]?.buddyColor ?? null);
    records = { ...records, [ID]: trafficRecord({ buddyColor: color, lastBuddyColor }) };
    await rerender({ records });
  });
  let { rerender } = await render(BuddyColors, { radioId: ID, name: 'AB', records, onChange });
  return { onChange };
}

const row = page.getByRole('group', { name: 'Buddy', exact: true });
const dialog = page.getByRole('dialog', { name: 'Buddy colour' });

/** Returns the names of the colors in the row, with a star behind the selected one. */
function readRow(): string[] {
  let buttons = row.element().querySelectorAll('button[aria-pressed]');
  return [...buttons].map((button) => {
    let selected = button.getAttribute('aria-pressed') === 'true';
    return button.getAttribute('aria-label') + (selected ? '*' : '');
  });
}

it('marks a buddy with a tap on a color and removes it with a second tap', async () => {
  let { onChange } = await renderColors();
  expect(readRow()).toEqual(['Green', 'Blue', 'Yellow', 'Violet']);

  await row.getByRole('button', { name: 'Violet' }).click();
  expect(onChange).toHaveBeenLastCalledWith('violet');
  await expect.poll(readRow).toEqual(['Green', 'Blue', 'Yellow', 'Violet*']);

  await row.getByRole('button', { name: 'Violet' }).click();
  expect(onChange).toHaveBeenLastCalledWith(null);
  await expect.poll(readRow).toEqual(['Green', 'Blue', 'Yellow', 'Violet']);
});

it('starts with the color of a buddy or the last color of a removed one', async () => {
  let { unmount } = await render(BuddyColors, {
    radioId: ID,
    name: 'AB',
    records: { [ID]: trafficRecord({ buddyColor: 'cyan' }) },
    onChange: async () => {},
  });
  expect(readRow()).toEqual(['Cyan*', 'Green', 'Blue', 'Yellow']);
  await unmount();

  await renderColors({ [ID]: trafficRecord({ lastBuddyColor: 'cyan' }) });
  expect(readRow()).toEqual(['Cyan', 'Green', 'Blue', 'Yellow']);
});

it('puts a color from the dialog first', async () => {
  let { onChange } = await renderColors();

  await row.getByRole('button', { name: 'All colours' }).click();
  await expect
    .element(dialog.getByText('The ring around AB on the map gets this colour.'))
    .toBeVisible();
  let names = [
    'Green',
    'Blue',
    'Yellow',
    'Violet',
    'Pink',
    'Cyan',
    'White',
    'Grey',
    'Peach',
    'Red',
  ];
  let group = dialog.getByRole('group', { name: 'All colours' });
  let colors = [...group.element().querySelectorAll('button')];
  expect(colors.map((color) => color.textContent.trim())).toEqual(names);
  await expect
    .element(dialog.getByRole('button', { name: 'Remove buddy' }))
    .not.toBeInTheDocument();

  await dialog.getByRole('button', { name: 'Peach' }).click();
  expect(onChange).toHaveBeenLastCalledWith('peach');
  await expect.element(dialog).not.toBeInTheDocument();
  await expect.poll(readRow).toEqual(['Peach*', 'Green', 'Blue', 'Yellow']);
});

it('removes a buddy in the dialog and keeps the order of the colors', async () => {
  let { onChange } = await renderColors();
  await row.getByRole('button', { name: 'Blue' }).click();
  await row.getByRole('button', { name: 'All colours' }).click();
  await expect
    .element(dialog.getByRole('button', { name: 'Blue' }))
    .toHaveAttribute('aria-pressed', 'true');

  await dialog.getByRole('button', { name: 'Remove buddy' }).click();
  expect(onChange).toHaveBeenLastCalledWith(null);
  await expect.element(dialog).not.toBeInTheDocument();
  await expect.poll(readRow).toEqual(['Green', 'Blue', 'Yellow', 'Violet']);
});

it('shows an error and keeps the colors when a change fails', async () => {
  let onChange = vi.fn().mockRejectedValueOnce(new Error('stopped')).mockResolvedValue(undefined);
  await render(BuddyColors, { radioId: ID, name: 'AB', records: {}, onChange });

  await row.getByRole('button', { name: 'All colours' }).click();
  await dialog.getByRole('button', { name: 'Red' }).click();
  await expect.element(page.getByRole('alert')).toBeVisible();
  expect(readRow()).toEqual(['Green', 'Blue', 'Yellow', 'Violet']);

  await row.getByRole('button', { name: 'Green' }).click();
  await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
});

it('fits the dialog in a narrow window with large text', async () => {
  await withViewport(async () => {
    await page.viewport(360, 780);
    document.documentElement.style.fontSize = '200%';
    try {
      await renderColors();
      await row.getByRole('button', { name: 'All colours' }).click();
      await expect.element(dialog).toBeVisible();
      let { scrollWidth, clientWidth } = dialog.element();
      expect(scrollWidth).toBe(clientWidth);
    } finally {
      document.documentElement.style.fontSize = '';
    }
  });
});
