import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import SwitchRow from './SwitchRow.svelte';

const control = page.getByRole('switch', { name: 'Tracking', exact: true });

it('keeps its position until the value changes', async () => {
  let onChange = vi.fn().mockResolvedValue(undefined);
  let screen = await render(SwitchRow, { label: 'Tracking', checked: false, onChange });

  await control.click();
  expect(onChange).toHaveBeenLastCalledWith(true);
  await expect.element(control).not.toBeChecked();
  await screen.rerender({ checked: true });
  await expect.element(control).toBeChecked();

  await control.click();
  expect(onChange).toHaveBeenLastCalledWith(false);
});

it('blocks the switch during a change and reports a failure until the next tap', async () => {
  let change = Promise.withResolvers<void>();
  let onChange = vi.fn().mockReturnValueOnce(change.promise).mockResolvedValue(undefined);
  await render(SwitchRow, { label: 'Tracking', checked: false, onChange });

  await control.click();
  await expect.element(control).toBeDisabled();
  change.reject(new Error('driver stopped'));
  let alert = page.getByRole('alert');
  await expect.element(alert).toHaveTextContent('Could not save the change. Try again.');

  await control.click();
  await expect.element(alert).not.toBeInTheDocument();
});
