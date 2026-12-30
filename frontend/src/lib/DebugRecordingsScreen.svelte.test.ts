import type { ComponentProps } from 'svelte';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../app.css';

import DebugRecordingsScreen from './DebugRecordingsScreen.svelte';

const active = {
  name: '2026-12-10T08-00-00Z.pcapng.gz',
  startedAt: 1796889600000,
  size: 6_400_000,
};
const closed = {
  name: '2026-12-09T14-03-27Z.pcapng.gz',
  startedAt: 1796825007000,
  size: 38_200_000,
};

// The page shows local time, so the expected labels follow the time zone of the test browser.
const start = new Intl.DateTimeFormat('en-GB', { dateStyle: 'medium', timeStyle: 'short' });

function screenProps() {
  return {
    enabled: true,
    status: { activeFile: active.name, lastError: null },
    recordings: [active, closed],
    listFailed: false,
    shareAction: 'share',
    locale: 'en-GB',
    engineNoiseMeasured: true,
    onEnabledChange: vi.fn(async () => {}),
    onReplay: vi.fn(),
    onShare: vi.fn(async () => {}),
    onDelete: vi.fn(async () => {}),
  } satisfies ComponentProps<typeof DebugRecordingsScreen>;
}

describe('DebugRecordingsScreen.svelte', () => {
  it('lists the recordings and marks the one that is being written', async () => {
    render(DebugRecordingsScreen, screenProps());

    await expect.element(page.getByRole('switch', { name: 'Record debug data' })).toBeChecked();
    await expect.element(page.getByRole('heading', { name: 'Files', exact: true })).toBeVisible();
    let rows = page.getByRole('listitem').all();
    expect(rows.map((row) => row.element().textContent?.replace(/\s+/g, ' ').trim())).toEqual([
      `${start.format(active.startedAt)} Recording`,
      `${start.format(closed.startedAt)} 38.2 MB`,
    ]);
    expect(rows[1].getByRole('button').element().getBoundingClientRect().height).toBe(48);
    await expect
      .element(page.getByText('Files contain your positions and the FLARM IDs of nearby aircraft.'))
      .toBeVisible();
  });

  it('shows the error that stopped the recording', async () => {
    render(DebugRecordingsScreen, {
      ...screenProps(),
      status: { activeFile: null, lastError: 'No space left on device' },
    });

    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent(
        'The debug recording stopped: No space left on device. Updraft tries again automatically.',
      );
  });

  it('changes the setting and reports a failure', async () => {
    let props = screenProps();
    props.onEnabledChange.mockRejectedValueOnce(new Error('settings failed'));
    render(DebugRecordingsScreen, props);

    await page.getByRole('switch', { name: 'Record debug data' }).click();

    expect(props.onEnabledChange).toHaveBeenCalledExactlyOnceWith(false);
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Could not change the debug recording.');
  });

  it.each([
    ['share', 'Share'],
    ['showInFolder', 'Show in folder'],
  ] as const)('shares a closed recording with the %s action', async (shareAction, label) => {
    let props = { ...screenProps(), shareAction };
    render(DebugRecordingsScreen, props);

    await page.getByRole('button', { name: /9 Dec 2026/ }).click();
    let sheet = page.getByRole('dialog', { name: start.format(closed.startedAt) });
    await expect.element(sheet.getByText(closed.name)).toBeVisible();
    let share = sheet.getByRole('button', { name: label });
    expect(share.element().getBoundingClientRect().height).toBe(48);
    await share.click();

    expect(props.onShare).toHaveBeenCalledExactlyOnceWith(closed.name, false);
  });

  it('includes microphone segments only on request', async () => {
    let props = screenProps();
    render(DebugRecordingsScreen, {
      ...props,
      recordings: [{ ...closed, audio: ['1.flac.part'] }],
    });
    await page.getByRole('button', { name: /Incomplete audio/ }).click();
    let sheet = page.getByRole('dialog');
    await sheet.getByRole('button', { name: 'Share debug data' }).click();
    await sheet.getByRole('button', { name: 'Share with audio' }).click();
    expect(props.onShare.mock.calls).toEqual([
      [closed.name, false],
      [closed.name, true],
    ]);
    await sheet.getByRole('button', { name: 'Delete' }).click();
    await expect.element(page.getByText(/all its audio/)).toBeVisible();
  });

  it('reports a failed share in the sheet', async () => {
    let props = screenProps();
    props.onShare.mockRejectedValueOnce(new Error('share failed'));
    render(DebugRecordingsScreen, props);

    await page.getByRole('button', { name: /9 Dec 2026/ }).click();
    await page.getByRole('dialog').getByRole('button', { name: 'Share' }).click();

    await expect
      .element(page.getByRole('dialog').getByRole('alert'))
      .toHaveTextContent('Could not share the file.');
  });

  it('shows the complete labels of all actions in landscape', async () => {
    await page.viewport(844, 390);
    render(DebugRecordingsScreen, {
      ...screenProps(),
      recordings: [{ ...closed, audio: ['1.flac'] }],
    });

    await page.getByRole('listitem').getByRole('button').click();
    let share = page.getByRole('button', { name: 'Share debug data' });
    await expect.element(share).toBeVisible();

    let { clientHeight, scrollHeight } = share.element();
    expect(scrollHeight).toBe(clientHeight);
  });

  it('closes the sheet and replays a recording', async () => {
    let props = screenProps();
    render(DebugRecordingsScreen, props);

    await page.getByRole('listitem').last().getByRole('button').click();
    let sheet = page.getByRole('dialog');
    await sheet.getByRole('button', { name: 'Replay' }).click();

    expect(props.onReplay).toHaveBeenCalledExactlyOnceWith(closed.name);
    await expect.element(sheet).not.toBeInTheDocument();
  });

  it('does not replay the file that is being written', async () => {
    render(DebugRecordingsScreen, screenProps());

    await page.getByRole('listitem').first().getByRole('button').click();

    let replay = page.getByRole('button', { name: 'Replay' });
    await expect.element(replay).toBeDisabled();
    await expect
      .element(replay)
      .toHaveAccessibleDescription('You can replay this file after the recording stops.');
  });

  it('offers to stop the recording instead of sharing the active file', async () => {
    let props = screenProps();
    render(DebugRecordingsScreen, props);

    await page.getByRole('button', { name: /10 Dec 2026/ }).click();
    let sheet = page.getByRole('dialog');
    await expect
      .element(sheet.getByText('Updraft is writing to this file.', { exact: false }))
      .toBeVisible();
    await expect.element(sheet.getByRole('button', { name: 'Share' })).not.toBeInTheDocument();
    await expect.element(sheet.getByRole('button', { name: 'Delete' })).not.toBeInTheDocument();
    await sheet.getByRole('button', { name: 'Stop recording' }).click();

    expect(props.onEnabledChange).toHaveBeenCalledExactlyOnceWith(false);
  });

  it('deletes a recording after confirmation', async () => {
    let props = screenProps();
    render(DebugRecordingsScreen, props);

    await page.getByRole('button', { name: /9 Dec 2026/ }).click();
    await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
    let confirm = page.getByRole('alertdialog', { name: 'Delete debug recording?' });
    await confirm.getByRole('button', { name: 'Delete' }).click();

    expect(props.onDelete).toHaveBeenCalledExactlyOnceWith(closed.name);
    await expect.element(confirm).not.toBeInTheDocument();
    await expect.element(page.getByRole('dialog')).not.toBeInTheDocument();
  });

  it('keeps the confirmation open when the delete fails', async () => {
    let props = screenProps();
    props.onDelete.mockRejectedValueOnce(new Error('delete failed'));
    render(DebugRecordingsScreen, props);

    await page.getByRole('button', { name: /9 Dec 2026/ }).click();
    await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
    let confirm = page.getByRole('alertdialog');
    await confirm.getByRole('button', { name: 'Delete' }).click();

    await expect.element(confirm).toHaveTextContent('Could not delete the debug recording.');
  });

  it.each([
    [undefined, false, 'Loading debug recordings…'],
    [undefined, true, 'Could not load the debug recordings.'],
    [[], false, 'No debug recordings'],
  ] as const)('shows the state of the list %#', async (recordings, listFailed, text) => {
    render(DebugRecordingsScreen, {
      ...screenProps(),
      enabled: false,
      status: { activeFile: null, lastError: null },
      recordings,
      listFailed,
    });

    await expect.element(page.getByText(text)).toBeVisible();
    await expect.element(page.getByRole('switch')).not.toBeChecked();
    await expect
      .element(page.getByRole('heading', { name: 'Files', exact: true }))
      .not.toBeInTheDocument();
  });
});

it('keeps the saved choice after a storage stop and retries only on request', async () => {
  let props = screenProps();
  let retry = Promise.withResolvers<void>();
  let onAudioChange = vi.fn(() => retry.promise);
  let audio = { mode: 'auto' as const, state: 'budget' as const, frames: 0, bytes: 0, low: false };
  render(DebugRecordingsScreen, {
    ...props,
    status: { ...props.status, audio },
    onAudioChange,
  });
  await expect.element(page.getByRole('radio', { name: 'Auto' })).toBeChecked();
  await expect.element(page.getByRole('alert')).toHaveTextContent('1 GB limit reached');
  expect(onAudioChange).not.toHaveBeenCalled();
  await page.getByRole('button', { name: 'Retry audio' }).click();
  expect(onAudioChange).toHaveBeenCalledExactlyOnceWith('auto');
  await expect.element(page.getByText('Starting…')).toBeVisible();
  retry.resolve();
  await expect.element(page.getByText('Starting…')).not.toBeInTheDocument();
  expect(props.onEnabledChange).not.toHaveBeenCalled();
});

it('explains a denied microphone request and leaves the audio off', async () => {
  let props = screenProps();
  let onAudioChange = vi.fn().mockRejectedValueOnce('Microphone permission denied');
  let audio = { mode: 'off' as const, state: null, frames: 0, bytes: 0, low: false };
  render(DebugRecordingsScreen, {
    ...props,
    status: { ...props.status, audio },
    onAudioChange,
  });
  await page.getByText('Auto', { exact: true }).click();
  expect(onAudioChange).toHaveBeenCalledExactlyOnceWith('auto');
  await expect.element(page.getByRole('radio', { name: 'Off' })).toBeChecked();
  await expect.element(page.getByRole('alert')).toHaveTextContent('Check microphone access');
});

it.each([
  [active.name, null, true, 'Waiting for engine noise'],
  [active.name, 'stopped', true, 'Waiting for engine noise'],
  [active.name, null, false, 'Engine noise measurement is off'],
  [active.name, 'recording', true, 'Recording audio · 48 MB'],
  [null, null, true, 'Starts with debug recording'],
  [null, null, false, 'Engine noise measurement is off'],
] as const)('shows what Auto does %#', async (activeFile, state, engineNoiseMeasured, text) => {
  let props = screenProps();
  let audio = { mode: 'auto' as const, state, frames: 0, bytes: 48_000_000, low: false };
  render(DebugRecordingsScreen, {
    ...props,
    status: { activeFile, lastError: null, audio },
    engineNoiseMeasured,
    onAudioChange: vi.fn(async () => {}),
  });
  let group = page.getByRole('group', { name: 'Microphone audio' });
  await expect.element(group.getByRole('radio', { name: 'Auto' })).toBeChecked();
  await expect.element(page.getByText(text)).toBeVisible();
});
