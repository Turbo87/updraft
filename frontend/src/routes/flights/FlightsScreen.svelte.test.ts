import type { ComponentProps } from 'svelte';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../../app.css';

import FlightsScreen from './FlightsScreen.svelte';

const newer = {
  name: '2026-12-20-XUP-K7M2QX-01.igc',
  date: Date.UTC(2026, 11, 20),
  flight: { takeoff: new Date(2026, 11, 20, 10, 52, 40).getTime(), duration: 24_480 },
  signed: false,
};
const damaged = {
  name: '2026-12-19-XUP-K7M2QX-01.igc',
  date: Date.UTC(2026, 11, 19),
  flight: null,
  signed: false,
};
const openLog = { takeoff: new Date(2026, 11, 22, 11, 42).getTime() };

function screenProps() {
  return {
    status: { openLog, writeFailed: false, missingKey: null },
    logs: [newer, damaged],
    listFailed: false,
    replaying: false,
    locale: 'en-GB',
    android: false,
    internalGps: null,
    onStop: vi.fn(async () => {}),
    onReplay: vi.fn(),
    onShare: vi.fn(async () => {}),
    onDelete: vi.fn(async () => {}),
  } satisfies ComponentProps<typeof FlightsScreen>;
}

const closed = { openLog: null, writeFailed: false, missingKey: null };
const stop = page.getByRole('button', { name: 'Stop', exact: true });
const dialog = page.getByRole('alertdialog', { name: 'Stop the recording?' });

const confirmDelete = page.getByRole('alertdialog', { name: 'Delete the flight?' });
const newerMenu = page.getByRole('button', { name: 'More actions: Sun, 20 Dec 2026, 10:52' });
const damagedMenu = page.getByRole('button', { name: 'More actions: Sat, 19 Dec 2026' });
const deleteItem = page.getByRole('menuitem', { name: 'Delete' });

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

  it.each([
    [false, 'Show in folder', 'Could not show the file in the folder.'],
    [true, 'Share', 'Could not share the file.'],
  ])(
    'shares a finished log and reports a failure on Android: %o',
    async (android, name, message) => {
      let props = { ...screenProps(), android };
      props.onShare.mockRejectedValueOnce(new Error('failed'));
      render(FlightsScreen, props);

      let share = page.getByRole('menuitem', { name });
      await damagedMenu.click();
      await share.click();
      // The error is in the row, because the list can be longer than the screen.
      let damagedRow = page.getByRole('listitem').nth(1);
      await expect.element(damagedRow.getByRole('alert')).toHaveTextContent(message);

      await newerMenu.click();
      await share.click();
      await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
      expect(props.onShare.mock.calls).toEqual([[damaged.name], [newer.name]]);
    },
  );

  it('warns about the backup and an uninstall on Android', async () => {
    let { rerender } = await render(FlightsScreen, { ...screenProps(), android: true });
    let warning = page.getByText('An Android backup does not contain them');
    await expect.element(warning).toHaveTextContent('an uninstall deletes them');

    await rerender({ android: false });
    await expect.element(warning).not.toBeInTheDocument();
  });

  it('marks signed logs on Android', async () => {
    let logs = [{ ...newer, signed: true }, damaged];
    let { rerender } = await render(FlightsScreen, { ...screenProps(), logs, android: true });
    let mark = page.getByRole('img', { name: 'Signed' });
    await expect.element(page.getByRole('listitem').first()).toContainElement(mark.element());

    await rerender({ android: false });
    await expect.element(mark).not.toBeInTheDocument();

    await rerender({ android: true, logs: [newer, damaged] });
    await expect.element(mark).not.toBeInTheDocument();
  });

  it('explains that no log is possible without the internal GPS', async () => {
    let props = { ...screenProps(), android: true };
    render(FlightsScreen, { ...props, status: closed, internalGps: { status: 'locationOff' } });

    let notice = page.getByRole('status');
    await expect.element(notice).toHaveTextContent('Location is turned off');
    await expect
      .element(notice)
      .toHaveTextContent('Updraft records flights only with the internal GPS.');
  });

  it.each([
    ['preparing', 'Preparing to sign flights…'],
    ['noInternet', 'New flights cannot be signed. Connect to the internet.'],
    ['revoked', 'Google has blocked the keys of this phone. New flights cannot be signed.'],
    ['failed', 'This phone cannot sign new flights at the moment.'],
  ] as const)('explains the missing key: %s', async (missingKey, text) => {
    let props = { ...screenProps(), android: true };
    let { rerender } = await render(FlightsScreen, { ...props, status: { ...closed, missingKey } });
    let notice = page.getByRole('status');
    await expect.element(notice).toHaveTextContent(text);

    await rerender({ status: closed });
    await expect.element(notice).not.toBeInTheDocument();
  });

  it('replays each finished log', async () => {
    let props = screenProps();
    render(FlightsScreen, props);

    // Some files without usable times still have data for a replay.
    await page.getByRole('button', { name: 'Replay: Sat, 19 Dec 2026' }).click();
    await page.getByRole('button', { name: 'Replay: Sun, 20 Dec 2026, 10:52' }).click();
    expect(props.onReplay.mock.calls).toEqual([[damaged.name], [newer.name]]);
  });

  it('deletes a finished log only after a confirmation', async () => {
    let props = screenProps();
    let { rerender } = await render(FlightsScreen, props);

    await newerMenu.click();
    await deleteItem.click();
    await expect.element(confirmDelete).toHaveTextContent('Sun, 20 Dec 2026, 10:52');
    let cancel = confirmDelete.getByRole('button', { name: 'Cancel' });
    await expect.element(cancel).toHaveFocus();
    await userEvent.keyboard('{Escape}');
    await expect.element(confirmDelete).not.toBeInTheDocument();
    await expect.element(newerMenu).toHaveFocus();
    expect(props.onDelete).not.toHaveBeenCalled();

    props.onDelete.mockImplementationOnce(() => rerender({ logs: [damaged] }));
    await newerMenu.click();
    await deleteItem.click();
    await confirmDelete.getByRole('button', { name: 'Delete' }).click();
    await expect.element(confirmDelete).not.toBeInTheDocument();
    expect(props.onDelete).toHaveBeenCalledExactlyOnceWith(newer.name);
    // The button that opened the menu is gone.
    await expect.element(page.getByRole('main')).toHaveFocus();
  });

  it('reports a failed deletion', async () => {
    let props = screenProps();
    props.onDelete.mockRejectedValueOnce(new Error('locked'));
    render(FlightsScreen, props);

    await newerMenu.click();
    await deleteItem.click();
    await confirmDelete.getByRole('button', { name: 'Delete' }).click();
    await expect
      .element(confirmDelete.getByRole('alert'))
      .toHaveTextContent('Could not delete the flight.');

    await confirmDelete.getByRole('button', { name: 'Cancel' }).click();
    await damagedMenu.click();
    await deleteItem.click();
    await expect.element(confirmDelete).toBeVisible();
    await expect.element(confirmDelete.getByRole('alert')).not.toBeInTheDocument();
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

    await rerender({
      status: { openLog: { takeoff: openLog.takeoff + 1 }, writeFailed: false, missingKey: null },
    });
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

    await rerender({
      status: { openLog: { takeoff: openLog.takeoff + 1 }, writeFailed: false, missingKey: null },
    });
    await expect.element(stop).toBeVisible();
    await expect.element(dialog).not.toBeInTheDocument();
  });

  it('disables Stop during a replay', async () => {
    render(FlightsScreen, { ...screenProps(), replaying: true });

    await expect.element(stop).toBeDisabled();
    await expect.element(stop).toHaveAccessibleDescription('Not available during a replay');
  });

  it.each([openLog, null])('shows a write error with the open log %o', async (openLog) => {
    render(FlightsScreen, {
      ...screenProps(),
      status: { openLog, writeFailed: true, missingKey: null },
    });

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

    await rerender({ status: { openLog, writeFailed: false, missingKey: null } });
    await expect.element(stop).toBeVisible();
    await expect.element(page.getByText('No flights yet')).not.toBeInTheDocument();
  });
});
