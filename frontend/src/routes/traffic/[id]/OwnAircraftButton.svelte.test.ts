import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import OwnAircraftButton from './OwnAircraftButton.svelte';

const mark = page.getByRole('button', { name: 'This is me', exact: true });
const unmark = page.getByRole('button', { name: 'This is not me', exact: true });

it('marks the own aircraft and takes the mark back', async () => {
  let onChange = vi.fn().mockResolvedValue(undefined);
  let screen = await render(OwnAircraftButton, { marked: false, onChange });

  await mark.click();
  expect(onChange).toHaveBeenLastCalledWith(true);
  await screen.rerender({ marked: true });
  await expect.element(page.getByText('Updraft hides your own aircraft.')).toBeVisible();

  await unmark.click();
  expect(onChange).toHaveBeenLastCalledWith(false);
  await screen.rerender({ marked: false });
  await expect.element(mark).toBeEnabled();
});

it('blocks the button during a change and reports a failure until the next tap', async () => {
  let change = Promise.withResolvers<void>();
  let onChange = vi.fn().mockReturnValueOnce(change.promise).mockResolvedValue(undefined);
  await render(OwnAircraftButton, { marked: false, onChange });

  await mark.click();
  await expect.element(mark).toBeDisabled();
  change.reject(new Error('driver stopped'));
  let alert = page.getByRole('alert');
  await expect.element(alert).toHaveTextContent('Could not save the change. Try again.');

  await mark.click();
  await expect.element(alert).not.toBeInTheDocument();
});
