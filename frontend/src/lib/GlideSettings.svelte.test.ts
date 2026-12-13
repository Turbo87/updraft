import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { aircraftFixture } from './aircraft.fixture.js';
import GlideSettings from './GlideSettings.svelte';

const presets = [
  { presetId: 'ls-8', configurationId: '15m', name: 'LS 8, 15 m' },
  { presetId: 'ls-8', configurationId: '18m', name: 'LS 8, 18 m' },
];

const reserveProps = {
  arrivalReserve: 200,
  altitudeUnit: 'm' as const,
  setArrivalReserve: vi.fn(),
};

describe('GlideSettings.svelte', () => {
  it('allows retry after the catalog fails to load', async () => {
    let getPresets = vi.fn().mockRejectedValueOnce(new Error('driver stopped'));
    getPresets.mockResolvedValueOnce(presets);
    render(GlideSettings, {
      ...reserveProps,
      aircraft: aircraftFixture(),
      getPresets,
      setPreset: vi.fn(),
    });

    await expect.element(page.getByRole('alert')).toHaveTextContent('Could not load polars.');
    await page.getByRole('button', { name: 'Retry' }).click();
    await expect
      .element(page.getByRole('combobox', { name: 'Polar' }))
      .toHaveDisplayValue('LS 8, 15 m');
    await expect.element(page.getByRole('alert')).not.toBeInTheDocument();
  });

  it('restores the authoritative selection and allows retry after a rejected change', async () => {
    let setPreset = vi.fn().mockRejectedValue(new Error('driver stopped'));
    render(GlideSettings, {
      ...reserveProps,
      aircraft: aircraftFixture(),
      getPresets: async () => presets,
      setPreset,
    });
    let select = page.getByRole('combobox', { name: 'Polar' });
    await select.selectOptions('LS 8, 18 m');

    await expect
      .element(page.getByRole('alert'))
      .toHaveTextContent('Could not change the selected polar.');
    await expect.element(select).toHaveDisplayValue('LS 8, 15 m');
    await expect.element(select).toBeEnabled();
    expect(setPreset).toHaveBeenCalledExactlyOnceWith('ls-8', '18m');
  });

  it('shows no selection for an aircraft with an unknown preset', async () => {
    render(GlideSettings, {
      ...reserveProps,
      aircraft: aircraftFixture('unknown'),
      getPresets: async () => presets,
      setPreset: vi.fn(),
    });
    let select = page.getByRole('combobox', { name: 'Polar' });
    await expect.element(select).toBeVisible();
    expect((select.element() as HTMLSelectElement).selectedIndex).toBe(-1);
  });

  it('displays feet and saves fractional meters only after an edit', async () => {
    let setArrivalReserve = vi.fn();
    render(GlideSettings, {
      ...reserveProps,
      altitudeUnit: 'ft',
      setArrivalReserve,
      aircraft: aircraftFixture(),
      getPresets: async () => presets,
      setPreset: vi.fn(),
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
      aircraft: aircraftFixture(),
      getPresets: async () => presets,
      setPreset: vi.fn(),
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
