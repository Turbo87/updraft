import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../app.css';

import AirspaceClassBadge from './AirspaceClassBadge.svelte';

describe('AirspaceClassBadge.svelte', () => {
  it.each([
    { icaoClass: 0, letter: 'A' },
    { icaoClass: 6, letter: 'G' },
  ])('shows the letter $letter for the class value $icaoClass', async ({ icaoClass, letter }) => {
    await render(AirspaceClassBadge, { icaoClass, locale: 'en' });

    await expect.element(page.getByText(letter, { exact: true })).toBeVisible();
  });

  it('names the class for assistive technology in the selected locale', async () => {
    let { container } = await render(AirspaceClassBadge, { icaoClass: 3, locale: 'de' });

    expect(container.querySelector('[aria-hidden="true"]')).toHaveTextContent('D');
    expect(container.querySelector('.sr-only')).toHaveTextContent('Klasse D');
  });

  it('shows nothing for an unclassified airspace', async () => {
    let { container } = await render(AirspaceClassBadge, { icaoClass: 8, locale: 'en' });

    expect(container).toHaveTextContent('');
    expect(container.querySelector('*')).toBeNull();
  });
});
