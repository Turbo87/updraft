import type { ComponentProps } from 'svelte';

import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import GlidePerformanceControls from './GlidePerformanceControls.svelte';

function controlProps() {
  return {
    ballast: 0,
    setBallast: vi.fn(),
  } satisfies ComponentProps<typeof GlidePerformanceControls>;
}

it.each([['Ballast (L)', 'ballast', 0]])(
  'keeps %s focused across an arrow-key save',
  async (name, field, initial) => {
    let pending = Promise.withResolvers<void>();
    let save = vi.fn().mockReturnValueOnce(pending.promise).mockResolvedValue(undefined);
    let view = await render(GlidePerformanceControls, {
      ...controlProps(),
      setBallast: save,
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
  },
);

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
