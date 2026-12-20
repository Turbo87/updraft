import type { ComponentProps } from 'svelte';
import type { PastSatelliteImage } from '#lib/client/index.js';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import WeatherControls from './WeatherControls.svelte';

const NOW = Date.UTC(2026, 11, 20, 12, 30);
const MINUTE = 60_000;

function show(props: Partial<ComponentProps<typeof WeatherControls>>) {
  return render(WeatherControls, {
    images: [],
    image: undefined,
    problem: null,
    locale: 'en',
    now: NOW,
    onSelect: () => {},
    onRelease: () => {},
    onClose: () => {},
    ...props,
  });
}

function imageOfAge(minutes: number): PastSatelliteImage {
  return { unixMilliseconds: NOW - minutes * MINUTE, tiles: [[67, 43]], gaps: null };
}

it('shows the reason for a missing image', async () => {
  let { rerender } = await show({});
  let status = page.getByRole('status');
  await expect.element(status).toHaveTextContent(/^Loading$/);
  await rerender({ problem: 'unavailable' });
  await expect.element(status).toHaveTextContent(/^No image$/);
  await rerender({ problem: 'offline' });
  await expect.element(status).toHaveTextContent(/^Offline$/);
});

it('marks the time of an image after 60 minutes', async () => {
  let { rerender } = await show({ image: imageOfAge(59) });
  await expect.element(page.getByText('11:31 UTC')).not.toHaveClass('caution');
  await rerender({ image: imageOfAge(60) });
  await expect.element(page.getByText('11:30 UTC')).toHaveClass('caution');
});

it('keeps the time without a network and adds the date of another day', async () => {
  let { rerender } = await show({ image: imageOfAge(20), problem: 'offline' });
  await expect.element(page.getByText('12:10 UTC')).toBeVisible();
  await expect.element(page.getByText('Offline')).toBeVisible();

  await rerender({ image: imageOfAge(24 * 60), problem: 'unavailable' });
  await expect.element(page.getByRole('status')).toHaveTextContent(/^Dec 19 12:30 UTC$/);
});

it('shows the reason for the gaps of a past image beside its time', async () => {
  let image = imageOfAge(50);
  let { rerender } = await show({ image: { ...image, gaps: 'loading' } });
  let status = page.getByRole('status');
  await expect.element(status).toHaveTextContent(/^11:40 UTC Loading$/);
  await rerender({ image: { ...image, gaps: 'unavailable' } });
  await expect.element(status).toHaveTextContent(/^11:40 UTC No image$/);
  await rerender({ image: { ...image, gaps: 'loading' }, problem: 'offline' });
  await expect.element(status).toHaveTextContent(/^11:40 UTC Offline$/);
});

it('selects an image with the slider', async () => {
  let images = [40, 30, 20].map(imageOfAge);
  let [onSelect, onRelease] = [vi.fn(), vi.fn()];
  let { rerender } = await show({ images, image: images[2], onSelect, onRelease });
  let slider = page.getByRole('slider', { name: 'Time of the satellite image' });
  await expect.element(slider).toHaveValue('2');
  await expect.element(slider).toHaveAttribute('aria-valuetext', '12:10 UTC');

  await slider.fill('1');
  expect(onSelect).toHaveBeenLastCalledWith(images[1]!.unixMilliseconds);
  expect(onRelease).toHaveBeenCalledOnce();
  await rerender({ image: images[1] });
  await slider.fill('2');
  expect(onSelect).toHaveBeenLastCalledWith(null);
});

it('keeps the selected image when a newer one arrives', async () => {
  let images = [40, 30, 20, 10].map(imageOfAge);
  let { rerender } = await show({ images: images.slice(0, 3), image: images[1] });
  let slider = page.getByRole('slider');
  await expect.element(slider).toHaveValue('1');
  await rerender({ images: images.slice(1) });
  await expect.element(slider).toHaveValue('0');
  await rerender({ images, image: images[3] });
  await expect.element(slider).toHaveValue('3');
});

it('has no slider without past images', async () => {
  let image = imageOfAge(20);
  await show({ images: [image], image });
  await expect.element(page.getByText('12:10 UTC')).toBeVisible();
  await expect.element(page.getByRole('slider')).not.toBeInTheDocument();
});

it('closes the view', async () => {
  let onClose = vi.fn();
  show({ onClose });
  await page.getByRole('button', { name: 'Close weather' }).click();
  expect(onClose).toHaveBeenCalledOnce();
});
