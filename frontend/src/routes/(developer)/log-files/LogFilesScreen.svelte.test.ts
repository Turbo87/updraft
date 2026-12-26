import type { ComponentProps } from 'svelte';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../app.css';

import LogFilesScreen from './LogFilesScreen.svelte';

const today = {
  name: 'updraft.2026-12-26.log',
  date: Date.UTC(2026, 11, 26),
  size: 1_240_000,
};
const yesterday = {
  name: 'updraft.2026-12-25.log',
  date: Date.UTC(2026, 11, 25),
  size: 86_000,
};
const older = {
  name: 'updraft.2026-12-20.log',
  date: Date.UTC(2026, 11, 20),
  size: 12_400,
};

function screenProps() {
  return {
    files: [today, yesterday, older],
    listFailed: false,
    now: Date.UTC(2026, 11, 26, 0, 30),
    android: true,
    locale: 'en-GB',
    onShare: vi.fn(async () => {}),
  } satisfies ComponentProps<typeof LogFilesScreen>;
}

function rowTexts(): (string | undefined)[] {
  let rows = page.getByRole('listitem').all();
  return rows.map((row) => row.element().textContent?.replace(/\s+/g, ' ').trim());
}

it('shows the UTC day, the date, and the size of each file', async () => {
  let view = await render(LogFilesScreen, screenProps());

  await expect.element(page.getByRole('heading', { name: 'Log files' })).toBeVisible();
  expect(rowTexts()).toEqual([
    'Share Today 26 Dec 1.2 MB',
    'Share Yesterday 25 Dec 0.1 MB',
    'Share Sunday 20 Dec 12.4 kB',
  ]);

  await view.rerender({ now: Date.UTC(2026, 11, 27) });
  expect(rowTexts()).toEqual([
    'Share Yesterday 26 Dec 1.2 MB',
    'Share Friday 25 Dec 0.1 MB',
    'Share Sunday 20 Dec 12.4 kB',
  ]);
});

it('gives the start of a new file in local time', async () => {
  render(LogFilesScreen, screenProps());

  // The expected time follows the time zone of the test browser.
  let time = new Intl.DateTimeFormat('en-GB', { timeStyle: 'short' }).format(today.date);
  await expect
    .element(page.getByText(`A new file starts at 00:00 UTC, which is ${time} local time.`))
    .toBeVisible();
});

it('shares one file at a time', async () => {
  let props = screenProps();
  let { promise, resolve } = Promise.withResolvers<void>();
  props.onShare.mockReturnValueOnce(promise);
  render(LogFilesScreen, props);
  let row = page.getByRole('button', { name: 'Share Yesterday' });

  await row.click();
  await expect.element(row).toHaveAttribute('aria-busy', 'true');
  await page.getByRole('button', { name: 'Share Today' }).click();
  expect(props.onShare).toHaveBeenCalledExactlyOnceWith(yesterday.name);

  resolve();
  await expect.element(row).not.toHaveAttribute('aria-busy');
  await page.getByRole('button', { name: 'Share Today' }).click();
  expect(props.onShare).toHaveBeenLastCalledWith(today.name);
});

it.each([
  { android: true, action: 'Share', text: 'Could not share the file.' },
  {
    android: false,
    action: 'Show in folder',
    text: 'Could not show the file in the folder.',
  },
])('reports a failure of "$action" until the next tap', async ({ android, action, text }) => {
  let props = { ...screenProps(), android };
  props.onShare.mockRejectedValueOnce(new Error('share failed'));
  render(LogFilesScreen, props);
  let row = page.getByRole('listitem').filter({ hasText: 'Yesterday' });

  await page.getByRole('button', { name: `${action} Yesterday` }).click();
  await expect.element(row.getByRole('alert')).toHaveTextContent(text);

  await page.getByRole('button', { name: `${action} Yesterday` }).click();
  await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
});

it.each([
  { files: undefined, listFailed: false, text: 'Loading log files…' },
  { files: undefined, listFailed: true, text: 'Could not load the log files.' },
  { files: [], listFailed: false, text: 'No log files' },
])('shows "$text" instead of the list', async ({ files, listFailed, text }) => {
  render(LogFilesScreen, { ...screenProps(), files, listFailed });

  await expect.element(page.getByText(text)).toBeVisible();
  await expect.element(page.getByText('00:00 UTC')).not.toBeInTheDocument();
});
