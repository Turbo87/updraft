import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import QnhSheet from './QnhSheet.svelte';

const sheet = page.getByRole('region', { name: 'QNH' });

const props = { qnh: 1013, onCoveredArea: () => {}, onClose: () => {} };

function button(name: string) {
  return page.getByRole('button', { name, exact: true });
}

describe('QnhSheet.svelte', () => {
  it.each([
    ['Decrease by 5 hPa', 1008],
    ['Decrease by 1 hPa', 1012],
    ['Increase by 1 hPa', 1014],
    ['Increase by 5 hPa', 1018],
  ])('changes the QNH with "%s"', async (name, expected) => {
    let setQnh = vi.fn().mockResolvedValue(undefined);
    render(QnhSheet, { ...props, setQnh });
    await expect.element(sheet).toHaveTextContent('1013 hPa');

    await button(name).click();

    expect(setQnh).toHaveBeenCalledExactlyOnceWith(expected);
    await expect.element(sheet).toHaveTextContent(`${expected} hPa`);
  });

  it('counts each tap while an earlier change is pending', async () => {
    let pending = Promise.withResolvers<void>();
    let setQnh = vi.fn().mockReturnValueOnce(pending.promise).mockResolvedValue(undefined);
    let view = await render(QnhSheet, { ...props, setQnh });

    for (let tap = 0; tap < 3; tap++) await button('Increase by 1 hPa').click();
    await expect.element(sheet).toHaveTextContent('1016 hPa');
    expect(setQnh).toHaveBeenCalledExactlyOnceWith(1014);

    await view.rerender({ qnh: 1014 });
    await expect.element(sheet).toHaveTextContent('1016 hPa');

    pending.resolve();
    await vi.waitFor(() => expect(setQnh).toHaveBeenCalledTimes(2));
    expect(setQnh).toHaveBeenLastCalledWith(1016);
  });

  it('shows a published QNH after a change', async () => {
    let view = await render(QnhSheet, {
      ...props,
      setQnh: vi.fn().mockResolvedValue(undefined),
    });
    await button('Increase by 1 hPa').click();
    await view.rerender({ qnh: 1014 });
    await view.rerender({ qnh: 1008 });
    await expect.element(sheet).toHaveTextContent('1008 hPa');
  });

  it('stops at the limits', async () => {
    let setQnh = vi.fn().mockResolvedValue(undefined);
    let view = await render(QnhSheet, { ...props, qnh: 1097, setQnh });
    await button('Increase by 5 hPa').click();
    expect(setQnh).toHaveBeenLastCalledWith(1100);
    await expect.element(button('Increase by 1 hPa')).toBeDisabled();
    await expect.element(button('Increase by 5 hPa')).toBeDisabled();

    await view.rerender({ qnh: 853 });
    await button('Decrease by 5 hPa').click();
    expect(setQnh).toHaveBeenLastCalledWith(850);
    await expect.element(button('Decrease by 1 hPa')).toBeDisabled();
    await expect.element(button('Decrease by 5 hPa')).toBeDisabled();
  });

  it('shows an error and the current QNH after a failed change', async () => {
    let setQnh = vi.fn().mockRejectedValueOnce(new Error('driver stopped')).mockResolvedValue(null);
    render(QnhSheet, { ...props, setQnh });

    await button('Increase by 1 hPa').click();
    await expect.element(page.getByRole('alert')).toHaveTextContent('Could not change the QNH.');
    await expect.element(sheet).toHaveTextContent('1013 hPa');

    await button('Increase by 1 hPa').click();
    await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
    await expect.element(sheet).toHaveTextContent('1014 hPa');
  });
});
