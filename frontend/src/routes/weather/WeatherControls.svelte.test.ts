import type { SatelliteStatus } from '#lib/client/index.js';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import WeatherControls from './WeatherControls.svelte';

const NOW = Date.UTC(2026, 11, 20, 12, 30);
const MINUTE = 60_000;

function show(status: Partial<SatelliteStatus>, onClose = () => {}) {
  return render(WeatherControls, {
    status: { image: null, problem: null, ...status },
    locale: 'en',
    now: NOW,
    onClose,
  });
}

function imageOfAge(minutes: number): SatelliteStatus['image'] {
  return { unixMilliseconds: NOW - minutes * MINUTE, tiles: [[67, 43]] };
}

it('shows the reason for a missing image', async () => {
  let { rerender } = await show({});
  let status = page.getByRole('status');
  await expect.element(status).toHaveTextContent(/^Loading$/);
  await rerender({ status: { image: null, problem: 'unavailable' } });
  await expect.element(status).toHaveTextContent(/^No image$/);
  await rerender({ status: { image: null, problem: 'offline' } });
  await expect.element(status).toHaveTextContent(/^Offline$/);
});

it('marks the time of an image after 60 minutes', async () => {
  let { rerender } = await show({ image: imageOfAge(59) });
  await expect.element(page.getByText('11:31 UTC')).not.toHaveClass('caution');
  await rerender({ status: { image: imageOfAge(60), problem: null } });
  await expect.element(page.getByText('11:30 UTC')).toHaveClass('caution');
});

it('keeps the time without a network and adds the date of another day', async () => {
  let { rerender } = await show({ image: imageOfAge(20), problem: 'offline' });
  await expect.element(page.getByText('12:10 UTC')).toBeVisible();
  await expect.element(page.getByText('Offline')).toBeVisible();

  await rerender({ status: { image: imageOfAge(24 * 60), problem: 'unavailable' } });
  await expect.element(page.getByRole('status')).toHaveTextContent(/^Dec 19 12:30 UTC$/);
});

it('closes the view', async () => {
  let onClose = vi.fn();
  show({}, onClose);
  await page.getByRole('button', { name: 'Close weather' }).click();
  expect(onClose).toHaveBeenCalledOnce();
});
