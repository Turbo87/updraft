import type { ComponentProps } from 'svelte';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import GlidePerformanceControls from './GlidePerformanceControls.svelte';

function controlProps() {
  return {
    macCready: 0,
    unit: 'm/s',
    bugs: 0,
    ballast: 0,
    qnh: 1013.25,
    setMacCready: vi.fn(),
    setBugs: vi.fn(),
    setBallast: vi.fn(),
    setQnh: vi.fn(),
  } satisfies ComponentProps<typeof GlidePerformanceControls>;
}

it.each([
  ['MC (m/s)', 'macCready', 0],
  ['Bugs (%)', 'bugs', 0],
  ['Ballast (L)', 'ballast', 0],
  ['QNH (hPa)', 'qnh', 1013.25],
])('keeps %s focused across an arrow-key save', async (name, field, initial) => {
  let pending = Promise.withResolvers<void>();
  let save = vi.fn().mockReturnValueOnce(pending.promise).mockResolvedValue(undefined);
  let view = await render(GlidePerformanceControls, {
    ...controlProps(),
    setMacCready: save,
    setBugs: save,
    setBallast: save,
    setQnh: save,
  });
  let input = page.getByRole('spinbutton', { name, exact: true });
  await input.click();
  await userEvent.keyboard('{ArrowUp}');
  expect(save).toHaveBeenCalledExactlyOnceWith(initial + 1);
  await expect.element(input).toHaveFocus();
  await view.rerender({ [field]: initial + 1 });
  pending.resolve();
  await expect.element(input).not.toHaveAttribute('readonly');
  await userEvent.keyboard('{ArrowUp}');
  expect(save).toHaveBeenLastCalledWith(initial + 2);
  expect(save).toHaveBeenCalledTimes(2);
  await expect.element(input).toHaveFocus();
  await view.rerender({ [field]: initial + 2 });
  await userEvent.keyboard('{ArrowDown}');
  expect(save).toHaveBeenLastCalledWith(initial + 1);
  expect(save).toHaveBeenCalledTimes(3);
  await expect.element(input).toHaveFocus();
});

it('rejects invalid bugs and restores the current value after a failed command', async () => {
  let setBugs = vi.fn().mockRejectedValue(new Error('driver stopped'));
  render(GlidePerformanceControls, {
    ...controlProps(),
    setBugs,
  });
  let input = page.getByRole('spinbutton', { name: 'Bugs (%)', exact: true });
  for (let value of ['', '-1', '100']) {
    await input.fill(value);
    await page.getByRole('heading').click();
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Enter a bugs value from 0% to less than 100%.');
  }
  expect(setBugs).not.toHaveBeenCalled();
  await input.fill('10.5');
  await page.getByRole('heading').click();
  await expect.element(page.getByRole('alert')).toHaveTextContent('Could not change bugs.');
  await expect.element(input).toHaveValue(0);
  await expect.element(input).toBeEnabled();
  expect(setBugs).toHaveBeenCalledExactlyOnceWith(10.5);
});

it.each([
  ['m/s', '1.5', 1.5],
  ['kt', '1', 1852 / 3600],
  ['ft/min', '100', 0.508],
] as const)('converts MC from %s to meters per second', async (unit, value, expected) => {
  let setMacCready = vi.fn();
  render(GlidePerformanceControls, {
    ...controlProps(),
    unit,
    setMacCready,
  });
  let input = page.getByRole('spinbutton', { name: `MC (${unit})` });
  await input.fill(value);
  await page.getByRole('heading').click();
  expect(setMacCready).toHaveBeenCalledExactlyOnceWith(expect.closeTo(expected, 10));
});

it('rejects empty and negative MC and recovers from a failed command', async () => {
  let setMacCready = vi.fn().mockRejectedValue(new Error('driver stopped'));
  render(GlidePerformanceControls, {
    ...controlProps(),
    macCready: 1.5,
    setMacCready,
  });
  let input = page.getByRole('spinbutton', { name: 'MC (m/s)' });
  for (let value of ['', '-1']) {
    await input.fill(value);
    await page.getByRole('heading').click();
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Enter a nonnegative MC value.');
  }
  expect(setMacCready).not.toHaveBeenCalled();
  await input.fill('0');
  await page.getByRole('heading').click();
  await expect.element(page.getByRole('alert')).toHaveTextContent('Could not change MC.');
  await expect.element(input).toHaveValue(1.5);
  await expect.element(input).toBeEnabled();
  expect(setMacCready).toHaveBeenCalledExactlyOnceWith(0);
});

it('rejects invalid ballast and restores the current litres after a failed command', async () => {
  let setBallast = vi.fn().mockRejectedValue(new Error('driver stopped'));
  render(GlidePerformanceControls, {
    ...controlProps(),
    ballast: 100,
    setBallast,
  });
  let input = page.getByRole('spinbutton', { name: 'Ballast (L)', exact: true });
  for (let value of ['', '-1']) {
    await input.fill(value);
    await page.getByRole('heading').click();
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Enter a nonnegative ballast value.');
  }
  expect(setBallast).not.toHaveBeenCalled();
  await input.fill('100.5');
  await page.getByRole('heading').click();
  await expect.element(page.getByRole('alert')).toHaveTextContent('Could not change ballast.');
  await expect.element(input).toHaveValue(100);
  await expect.element(input).not.toHaveAttribute('readonly');
  expect(setBallast).toHaveBeenCalledExactlyOnceWith(100.5);
});

it('rejects invalid QNH and restores the current value after a failed command', async () => {
  let setQnh = vi.fn().mockRejectedValue(new Error('driver stopped'));
  render(GlidePerformanceControls, {
    ...controlProps(),
    setQnh,
  });
  let input = page.getByRole('spinbutton', { name: 'QNH (hPa)', exact: true });
  for (let value of ['', '849.9', '1100.1']) {
    await input.fill(value);
    await page.getByRole('heading').click();
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Enter a QNH from 850 hPa to 1100 hPa.');
  }
  expect(setQnh).not.toHaveBeenCalled();
  await input.fill('1008.5');
  await page.getByRole('heading').click();
  await expect.element(page.getByRole('alert')).toHaveTextContent('Could not change the QNH.');
  await expect.element(input).toHaveValue(1013.25);
  await expect.element(input).not.toHaveAttribute('readonly');
  expect(setQnh).toHaveBeenCalledExactlyOnceWith(1008.5);
});
