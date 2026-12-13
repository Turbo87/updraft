import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import GlideSettings from './GlideSettings.svelte';

const reserveProps = {
  arrivalReserve: 200,
  altitudeUnit: 'm' as const,
  setArrivalReserve: vi.fn(),
};

describe('GlideSettings.svelte', () => {
  it('displays feet and saves fractional meters only after an edit', async () => {
    let setArrivalReserve = vi.fn();
    render(GlideSettings, {
      ...reserveProps,
      altitudeUnit: 'ft',
      setArrivalReserve,
    });
    let input = page.getByRole('spinbutton', { name: 'Arrival reserve (ft)' });
    await expect.element(input).toHaveValue(656);
    await input.click();
    await page.getByRole('heading').click();
    expect(setArrivalReserve).not.toHaveBeenCalled();
    await input.fill('1000');
    await page.getByRole('heading').click();
    expect(setArrivalReserve).toHaveBeenCalledExactlyOnceWith(304.8);
  });

  it('rejects negative reserves and restores the saved value after command failure', async () => {
    let setArrivalReserve = vi.fn().mockRejectedValue(new Error('driver stopped'));
    render(GlideSettings, {
      ...reserveProps,
      setArrivalReserve,
    });
    let input = page.getByRole('spinbutton', { name: 'Arrival reserve (m)' });
    await input.fill('-1');
    await page.getByRole('heading').click();
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Enter a nonnegative arrival reserve.');
    expect(setArrivalReserve).not.toHaveBeenCalled();
    await input.fill('300');
    await page.getByRole('heading').click();
    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Could not change the arrival reserve.');
    await expect.element(input).toHaveValue(200);
    await expect.element(input).toBeEnabled();
  });
});
