import { expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import '../app.css';

import SavedTextField from './SavedTextField.svelte';

it('removes the error when the stored text changes', async () => {
  let onSave = vi.fn();
  let props = { label: 'Mass', value: '80', validate: () => 'Too low', onSave };
  let { rerender } = await render(SavedTextField, props);
  let field = page.getByRole('textbox', { name: 'Mass' });

  await field.fill('0');
  await userEvent.keyboard('{Enter}');
  await expect.element(page.getByRole('alert')).toHaveTextContent('Too low');
  await expect.element(field).toHaveValue('0');

  // For example, a button next to the field changes the value.
  await rerender({ value: '81' });
  await expect.element(field).toHaveValue('81');
  await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
  expect(onSave).not.toHaveBeenCalled();
});
