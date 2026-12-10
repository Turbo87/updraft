import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import InspectorHeader from './InspectorHeader.svelte';

const relation = { distance: { value: '12.4', unit: 'km' }, bearing: '271' };

describe('InspectorHeader.svelte', () => {
  it('shows the distance and the bearing from the ownship', async () => {
    await render(InspectorHeader, { relation, compact: false, onClose: () => {} });

    await expect.element(page.getByText('Distance')).toBeVisible();
    await expect.element(page.getByText('12.4')).toBeVisible();
    await expect.element(page.getByText('km')).toBeVisible();
    await expect.element(page.getByText('271°')).toBeVisible();
    await expect.element(page.getByText('Bearing')).toBeInTheDocument();
    await expect.element(page.getByText(/No GPS position is available/)).not.toBeInTheDocument();
  });

  it('shows a notice instead of the values without an ownship position', async () => {
    await render(InspectorHeader, { relation: null, compact: false, onClose: () => {} });

    await expect.element(page.getByText(/No GPS position is available/)).toBeVisible();
    await expect.element(page.getByText('Distance')).not.toBeInTheDocument();
  });

  it('shrinks to one 48-pixel row without labels in compact mode', async () => {
    await render(InspectorHeader, { relation, compact: true, onClose: () => {} });

    await expect.element(page.getByText('12.4')).toBeVisible();
    await expect.element(page.getByText('Distance')).not.toBeVisible();
    expect(page.getByRole('banner').element().getBoundingClientRect().height).toBe(48);
  });

  it('closes the inspection', async () => {
    let onClose = vi.fn();
    await render(InspectorHeader, { relation, compact: false, onClose });

    await page.getByRole('button', { name: 'Back to map' }).click();
    expect(onClose).toHaveBeenCalledOnce();
  });
});
