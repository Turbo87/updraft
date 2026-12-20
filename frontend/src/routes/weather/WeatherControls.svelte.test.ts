import type { ComponentProps } from 'svelte';
import type { PastWeatherImage } from '#lib/client/index.js';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../app.css';

import WeatherControls from './WeatherControls.svelte';

const NOW = Date.UTC(2026, 11, 20, 12, 30);
const MINUTE = 60_000;

type Props = ComponentProps<typeof WeatherControls>;
type LayerState = Props['layers'][number];

function show(props: Partial<Props>) {
  return render(WeatherControls, {
    layers: [satellite({})],
    times: [],
    time: undefined,
    locale: 'en',
    now: NOW,
    onSelect: () => {},
    onRelease: () => {},
    onToggle: () => {},
    onClose: () => {},
    ...props,
  });
}

function satellite(state: Partial<LayerState>): LayerState {
  return { layer: 'satellite', visible: true, image: undefined, problem: null, ...state };
}

function rain(state: Partial<LayerState>): LayerState {
  return satellite({ layer: 'rain', ...state });
}

function imageOfAge(minutes: number, gaps: PastWeatherImage['gaps'] = null): PastWeatherImage {
  return { unixMilliseconds: NOW - minutes * MINUTE, tiles: [], gaps };
}

it.each([
  ['shows the reason for a missing image', [satellite({})], ['Loading']],
  [
    'shows that the server does not deliver an image',
    [satellite({ problem: 'unavailable' })],
    ['No image'],
  ],
  ['shows that there is no network', [satellite({ problem: 'offline' })], ['Offline']],
  [
    'keeps the time without a network',
    [satellite({ image: imageOfAge(20), problem: 'offline' })],
    ['12:10 UTC', 'Offline'],
  ],
  [
    'adds the date of another day',
    [satellite({ image: imageOfAge(24 * 60), problem: 'unavailable' })],
    ['Dec 19 12:30 UTC'],
  ],
  [
    'shows the reason for the gaps of a past image',
    [satellite({ image: imageOfAge(50, 'loading') })],
    ['11:40 UTC', 'Loading'],
  ],
  [
    'shows that a past image is not available',
    [satellite({ image: imageOfAge(50, 'unavailable') })],
    ['11:40 UTC', 'No image'],
  ],
  [
    'names the layers with different times',
    [satellite({ image: imageOfAge(20) }), rain({ image: imageOfAge(5) })],
    ['Satellite 12:10 UTC', 'Rain 12:25 UTC'],
  ],
  [
    'shows equal texts once',
    [
      satellite({ image: imageOfAge(20), problem: 'offline' }),
      rain({ image: imageOfAge(20), problem: 'offline' }),
    ],
    ['12:10 UTC', 'Offline'],
  ],
  [
    'names the layer with a problem',
    [satellite({ image: imageOfAge(20) }), rain({ problem: 'noCoverage' })],
    ['Satellite 12:10 UTC', 'Rain: No radar coverage'],
  ],
  [
    'has no text for a hidden layer',
    [satellite({ image: imageOfAge(20) }), rain({ visible: false })],
    ['12:10 UTC'],
  ],
] satisfies [string, LayerState[], string[]][])('%s', async (_, layers, expected) => {
  await show({ layers });
  await expect.element(page.getByRole('status')).toHaveTextContent(expected.join(' '));
  let texts = page.getByRole('status').element().children;
  expect([...texts].map((text) => text.textContent?.trim())).toEqual(expected);
});

it('selects a time with the slider', async () => {
  let times = [40, 30, 20].map((age) => NOW - age * MINUTE);
  let [onSelect, onRelease] = [vi.fn(), vi.fn()];
  let { rerender } = await show({ times, time: times[2], onSelect, onRelease });
  let slider = page.getByRole('slider', { name: 'Time of the images' });
  await expect.element(slider).toHaveValue('2');
  await expect.element(slider).toHaveAttribute('aria-valuetext', '12:10 UTC');

  await slider.fill('1');
  expect(onSelect).toHaveBeenLastCalledWith(times[1]);
  expect(onRelease).toHaveBeenCalledOnce();
  await rerender({ time: times[1] });
  await slider.fill('2');
  expect(onSelect).toHaveBeenLastCalledWith(null);
});

it('keeps the selected time when a newer image arrives', async () => {
  let times = [40, 30, 20, 10].map((age) => NOW - age * MINUTE);
  let { rerender } = await show({ times: times.slice(0, 3), time: times[1] });
  let slider = page.getByRole('slider');
  await expect.element(slider).toHaveValue('1');
  await rerender({ times: times.slice(1) });
  await expect.element(slider).toHaveValue('0');
  await rerender({ times, time: times[3] });
  await expect.element(slider).toHaveValue('3');
});

it('has no slider without past images', async () => {
  let image = imageOfAge(20);
  let time = image.unixMilliseconds;
  await show({ layers: [satellite({ image })], times: [time], time });
  await expect.element(page.getByText('12:10 UTC')).toBeVisible();
  await expect.element(page.getByRole('slider')).not.toBeInTheDocument();
});

it('turns a layer on and off', async () => {
  let onToggle = vi.fn();
  await show({ layers: [satellite({}), rain({ visible: false })], onToggle });
  let button = (name: string) => page.getByRole('button', { name });
  await expect.element(button('Satellite')).toHaveAttribute('aria-pressed', 'true');
  await expect.element(button('Rain')).toHaveAttribute('aria-pressed', 'false');
  await button('Rain').click();
  expect(onToggle).toHaveBeenCalledExactlyOnceWith('rain');
});

it('closes the view', async () => {
  let onClose = vi.fn();
  show({ onClose });
  await page.getByRole('button', { name: 'Close weather' }).click();
  expect(onClose).toHaveBeenCalledOnce();
});
