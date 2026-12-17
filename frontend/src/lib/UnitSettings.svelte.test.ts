import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { metricUnits } from '#lib/settings.fixture.js';
import UnitSettings from './UnitSettings.svelte';

describe('UnitSettings.svelte', () => {
  it('shows one radio group for each unit selection', async () => {
    render(UnitSettings, {
      units: metricUnits,
      onUnitsChange: async () => {},
    });

    await expect.element(page.getByRole('group', { name: 'Altitude' })).toBeVisible();
    await expect.element(page.getByRole('group', { name: 'Distance' })).toBeVisible();
    await expect.element(page.getByRole('group', { name: 'Speed', exact: true })).toBeVisible();
    await expect.element(page.getByRole('group', { name: 'Vertical speed' })).toBeVisible();
    await expect.element(page.getByRole('group', { name: 'Mass', exact: true })).toBeVisible();
    await expect
      .element(page.getByRole('group', { name: 'Wing loading and wing area' }))
      .toBeVisible();
    await expect.element(page.getByRole('group', { name: 'Volume' })).toBeVisible();
    await expect.element(page.getByRole('group', { name: 'Center of gravity' })).toBeVisible();
    await expect.element(page.getByRole('radio', { name: 'm', exact: true })).toBeChecked();
    await expect.element(page.getByRole('radio', { name: 'km', exact: true })).toBeChecked();
    await expect.element(page.getByRole('radio', { name: 'km/h', exact: true })).toBeChecked();
    await expect.element(page.getByRole('radio', { name: 'm/s', exact: true })).toBeChecked();
    await expect.element(page.getByRole('radio', { name: 'kg', exact: true })).toBeChecked();
    await expect.element(page.getByRole('radio', { name: 'kg/m², m²' })).toBeChecked();
    await expect.element(page.getByRole('radio', { name: 'L', exact: true })).toBeChecked();
    await expect.element(page.getByRole('radio', { name: 'mm', exact: true })).toBeChecked();
    await expect.element(page.getByRole('combobox')).not.toBeInTheDocument();
  });

  it('reports one complete value when a selection changes', async () => {
    let onUnitsChange = vi.fn(async () => {});
    render(UnitSettings, {
      units: metricUnits,
      onUnitsChange,
    });

    await page.getByText('ft', { exact: true }).click();

    expect(onUnitsChange).toHaveBeenCalledExactlyOnceWith({ ...metricUnits, altitude: 'ft' });
  });

  it('reports each optimistic value without waiting for an earlier update', async () => {
    let releaseFirst = () => {};
    let firstCall = new Promise<void>((resolve) => {
      releaseFirst = resolve;
    });
    let onUnitsChange = vi.fn(async () => {});
    onUnitsChange.mockReturnValueOnce(firstCall);
    let view = await render(UnitSettings, {
      units: metricUnits,
      onUnitsChange,
    });

    await page.getByText('ft', { exact: true }).click();
    await view.rerender({
      units: { ...metricUnits, altitude: 'ft' },
      onUnitsChange,
    });
    await page.getByText('nm', { exact: true }).click();

    try {
      expect(onUnitsChange).toHaveBeenNthCalledWith(1, { ...metricUnits, altitude: 'ft' });
      expect(onUnitsChange).toHaveBeenNthCalledWith(2, {
        ...metricUnits,
        altitude: 'ft',
        distance: 'nm',
      });
    } finally {
      releaseFirst();
    }
  });
});
