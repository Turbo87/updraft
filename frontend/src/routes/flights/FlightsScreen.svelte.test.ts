import type { ComponentProps } from 'svelte';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import FlightsScreen from './FlightsScreen.svelte';

const newer = {
  name: '2026-12-20-XUP-K7M2QX-01.igc',
  date: Date.UTC(2026, 11, 20),
  flight: { takeoff: new Date(2026, 11, 20, 10, 52, 40).getTime(), duration: 24_480 },
};
const damaged = {
  name: '2026-12-19-XUP-K7M2QX-01.igc',
  date: Date.UTC(2026, 11, 19),
  flight: null,
};
const openLog = { takeoff: new Date(2026, 11, 22, 11, 42).getTime() };

function screenProps() {
  return {
    status: { openLog, writeFailed: false },
    logs: [newer, damaged],
    listFailed: false,
    replaying: false,
    locale: 'en-GB',
    onStop: vi.fn(async () => {}),
    onShowInFolder: vi.fn(async () => {}),
  } satisfies ComponentProps<typeof FlightsScreen>;
}

const closed = { openLog: null, writeFailed: false };
const stop = page.getByRole('button', { name: 'Stop', exact: true });
const dialog = page.getByRole('alertdialog', { name: 'Stop the recording?' });

function text(element: Element): string | undefined {
  return element.textContent?.replace(/\s+/g, ' ').trim();
}

describe('FlightsScreen.svelte', () => {
  it('shows the open log and the finished logs in local time', async () => {
    render(FlightsScreen, screenProps());

    let recording = page.getByRole('region', { name: 'Recording' });
    await expect.element(recording).toHaveTextContent('Tue, 22 Dec 2026');
    await expect.element(recording).toHaveTextContent('Takeoff 11:42');
    let rows = page.getByRole('listitem').all();
    expect(rows.map((row) => text(row.element()))).toEqual([
      'Sun, 20 Dec 2026 10:52 6:48 h',
      'Sat, 19 Dec 2026 No times in the file',
    ]);
    await expect
      .element(page.getByText('Updraft never deletes flights automatically.'))
      .toBeVisible();
  });

  it('shows a finished log in the folder and reports a failure', async () => {
    let props = screenProps();
    props.onShowInFolder.mockRejectedValueOnce(new Error('no file manager'));
    render(FlightsScreen, props);

    await page.getByRole('button', { name: 'Show in folder: Sat, 19 Dec 2026' }).click();
    // The error is in the row, because the list can be longer than the screen.
    let damagedRow = page.getByRole('listitem').nth(1);
    await expect
      .element(damagedRow.getByRole('alert'))
      .toHaveTextContent('Could not show the file in the folder.');

    await page.getByRole('button', { name: 'Show in folder: Sun, 20 Dec 2026, 10:52' }).click();
    await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
    expect(props.onShowInFolder.mock.calls).toEqual([[damaged.name], [newer.name]]);
  });

  it('stops the open log only after a confirmation', async () => {
    let props = screenProps();
    let { rerender } = await render(FlightsScreen, props);

    await stop.click();
    await expect
      .element(dialog)
      .toHaveTextContent('In flight, the rest of this flight is not recorded.');
    await dialog.getByRole('button', { name: 'Cancel' }).click();
    await expect.element(dialog).not.toBeInTheDocument();
    expect(props.onStop).not.toHaveBeenCalled();

    await stop.click();
    await dialog.getByRole('button', { name: 'Stop' }).click();
    await expect.element(dialog).not.toBeInTheDocument();
    expect(props.onStop).toHaveBeenCalledOnce();
    // The end is not in the file yet.
    await expect.element(stop).toBeDisabled();

    await rerender({ status: closed });
    await expect.element(stop).not.toBeInTheDocument();

    await rerender({ status: { openLog: { takeoff: openLog.takeoff + 1 }, writeFailed: false } });
    await expect.element(stop).toBeEnabled();
  });

  it('reports a failed stop', async () => {
    let props = screenProps();
    props.onStop.mockRejectedValueOnce(new Error('stopped'));
    render(FlightsScreen, props);

    await stop.click();
    await dialog.getByRole('button', { name: 'Stop' }).click();

    await expect
      .element(dialog.getByRole('alert'))
      .toHaveTextContent('Could not stop the recording.');
    await dialog.getByRole('button', { name: 'Cancel' }).click();
    await expect.element(stop).toBeEnabled();
  });

  it('closes the confirmation when the log ends', async () => {
    let { rerender } = await render(FlightsScreen, screenProps());
    await stop.click();
    await expect.element(dialog).toBeVisible();

    await rerender({ status: closed });
    await expect.element(dialog).not.toBeInTheDocument();

    await rerender({ status: { openLog: { takeoff: openLog.takeoff + 1 }, writeFailed: false } });
    await expect.element(stop).toBeVisible();
    await expect.element(dialog).not.toBeInTheDocument();
  });

  it('disables Stop during a replay', async () => {
    render(FlightsScreen, { ...screenProps(), replaying: true });

    await expect.element(stop).toBeDisabled();
    await expect.element(stop).toHaveAccessibleDescription('Not available during a replay');
  });

  it.each([openLog, null])('shows a write error with the open log %o', async (openLog) => {
    render(FlightsScreen, { ...screenProps(), status: { openLog, writeFailed: true } });

    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Updraft cannot save the recording. It tries again every 10 seconds.');
    expect(page.getByRole('alert').all()).toHaveLength(1);
  });

  it('shows the loading, failed, and empty list', async () => {
    let props = { ...screenProps(), status: closed, logs: undefined };
    let { rerender } = await render(FlightsScreen, props);
    await expect.element(page.getByText('Loading flights')).toBeVisible();

    await rerender({ listFailed: true });
    await expect.element(page.getByText('Could not load the flights.')).toBeVisible();

    await rerender({ logs: [] });
    await expect.element(page.getByText('Could not load the flights.')).toBeVisible();
    await expect.element(page.getByText('No flights yet')).not.toBeInTheDocument();

    await rerender({ logs: [newer] });
    await expect.element(page.getByText('Could not load the flights.')).toBeVisible();
    await expect.element(page.getByRole('listitem')).toBeVisible();

    await rerender({ logs: [], listFailed: false });
    await expect.element(page.getByRole('heading', { name: 'No flights yet' })).toBeVisible();

    await rerender({ status: { openLog, writeFailed: false } });
    await expect.element(stop).toBeVisible();
    await expect.element(page.getByText('No flights yet')).not.toBeInTheDocument();
  });
});
