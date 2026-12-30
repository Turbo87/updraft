import type { AudioStatus } from '#lib/client/index.js';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import AudioControl from './AudioControl.svelte';

const status: AudioStatus = {
  mode: 'on',
  state: 'recording',
  frames: 728 * 48_000,
  bytes: 48_000_000,
  low: false,
};

it('updates the open panel and leaves the microphone running on Close', async () => {
  let onStop = vi.fn();
  let view = await render(AudioControl, { status, onStop });
  let indicator = page.getByRole('button', { name: 'Recording audio' });
  let rect = indicator.element().getBoundingClientRect();
  expect([rect.width, rect.height]).toEqual([56, 56]);
  await indicator.click();
  let panel = page.getByRole('region');
  await expect.element(panel).toHaveTextContent('12:08');
  await expect.element(panel).toHaveTextContent('48 MB');
  await view.rerender({ status: { ...status, frames: status.frames + 48_000, low: true } });
  await expect.element(panel).toHaveTextContent('12:09');
  await expect.element(panel).toHaveTextContent('Low storage');
  await page.getByRole('button', { name: 'Close' }).click();
  await expect.element(panel).not.toBeInTheDocument();
  expect(onStop).not.toHaveBeenCalled();
});

it('allows a retry after a failed stop', async () => {
  let onStop = vi.fn().mockRejectedValueOnce(new Error()).mockResolvedValueOnce(undefined);
  let view = await render(AudioControl, { status, onStop });
  await page.getByRole('button').click();
  let stop = page.getByRole('button', { name: 'Stop audio' });
  await stop.click();
  await expect.element(page.getByRole('alert')).toHaveTextContent('Could not stop audio');
  await stop.click();
  await view.rerender({ status: { ...status, state: 'stopped', mode: 'off' } });
  expect(onStop).toHaveBeenCalledTimes(2);
  await expect.element(page.getByRole('status')).toHaveTextContent('Audio stopped.');
});

it('replaces the open panel with the reason for an automatic stop', async () => {
  let view = await render(AudioControl, { status, onStop: vi.fn() });
  await page.getByRole('button').click();
  await view.rerender({ status: { ...status, state: 'reserve' } });
  await expect.element(page.getByRole('button')).not.toBeInTheDocument();
  await expect.element(page.getByRole('link')).toHaveTextContent('Low device storage');
});

it('says that Stop audio also turns off the auto mode', async () => {
  let view = await render(AudioControl, { status, open: true, onStop: vi.fn() });
  let hint = page.getByText('Stop audio also turns off Auto.');
  await expect.element(hint).not.toBeInTheDocument();
  await view.rerender({ status: { ...status, mode: 'auto' } });
  await expect.element(hint).toBeVisible();
});

it('shows nothing on the map while the auto mode waits', async () => {
  let view = await render(AudioControl, {
    status: { ...status, mode: 'auto', state: null },
    onStop: vi.fn(),
  });
  expect(view.container.textContent?.trim()).toBe('');
});
