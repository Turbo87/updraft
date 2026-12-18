import type { ComponentProps } from 'svelte';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import RelativeAltitudeSlider from './RelativeAltitudeSlider.svelte';

type Props = ComponentProps<typeof RelativeAltitudeSlider>;

const slider = page.getByRole('slider', { name: 'Relative altitude up to' });

function props(overrides: Partial<Props> = {}): Props {
  return { distance: 10_000, unit: 'km', setDistance: vi.fn(), ...overrides };
}

/** The limit of the core. */
const MAX_METERS = 1_852_000;

/** Moves the slider like a drag, without the release. */
function drag(step: number) {
  let input = slider.element() as HTMLInputElement;
  input.value = String(step);
  input.dispatchEvent(new Event('input', { bubbles: true }));
}

function release() {
  slider.element().dispatchEvent(new Event('change', { bubbles: true }));
}

it.each([
  { unit: 'km', text: '10 km', last: 1_000_000 },
  { unit: 'mi', text: '6.2 mi', last: 1_609_344 },
  { unit: 'nm', text: '5.4 nm', last: 1_852_000 },
] as const)('goes from 0 to 1000 $unit', async ({ unit, text, last }) => {
  let setDistance = vi.fn();
  await render(RelativeAltitudeSlider, props({ unit, setDistance }));
  await expect.element(slider).toHaveAttribute('aria-valuetext', text);
  expect(setDistance).not.toHaveBeenCalled();

  drag(0);
  release();
  drag(18);
  release();

  expect(setDistance.mock.calls).toEqual([[0], [expect.closeTo(last, 6)]]);
  expect(setDistance.mock.lastCall![0]).toBeLessThanOrEqual(MAX_METERS);
});

it('places a distance between two steps at the nearest step', async () => {
  let screen = await render(RelativeAltitudeSlider, props());
  await expect.element(slider).toHaveValue('6');

  await screen.rerender({ unit: 'nm' });
  await expect.element(slider).toHaveValue('4');
});

it('shows the value of a drag and saves it on release', async () => {
  let setDistance = vi.fn();
  await render(RelativeAltitudeSlider, props({ setDistance }));

  drag(8);
  await expect.element(slider).toHaveAttribute('aria-valuetext', '20 km');
  expect(setDistance).not.toHaveBeenCalled();

  release();
  expect(setDistance).toHaveBeenCalledExactlyOnceWith(20_000);
});

it('restores the saved distance after a failure', async () => {
  let setDistance = vi.fn().mockRejectedValueOnce(new Error('driver stopped'));
  let screen = await render(RelativeAltitudeSlider, props({ setDistance }));

  drag(8);
  release();

  await expect
    .element(page.getByRole('alert'))
    .toHaveTextContent('Could not change the distance for the relative altitude.');
  await expect.element(slider).toHaveValue('6');
  await expect.element(slider).toHaveAttribute('aria-valuetext', '10 km');

  drag(8);
  release();
  await screen.rerender({ distance: 20_000 });
  await expect.element(slider).toHaveValue('8');
  await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
});

it('keeps the newest choice while an earlier one is still pending', async () => {
  let first = Promise.withResolvers<void>();
  let second = Promise.withResolvers<void>();
  let setDistance = vi.fn().mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise);
  await render(RelativeAltitudeSlider, props({ setDistance }));

  drag(8);
  release();
  drag(9);
  release();
  first.resolve();

  await expect.element(slider).toHaveValue('9');
  second.resolve();
  await expect.element(slider).toHaveValue('6');
});
