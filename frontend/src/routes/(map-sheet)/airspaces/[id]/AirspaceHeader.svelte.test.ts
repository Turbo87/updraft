import type { ComponentProps } from 'svelte';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
import AirspaceHeader from './AirspaceHeader.svelte';

const airspace = AIRSPACE_BROWSER_FIXTURE.features[0];

function renderHeader(props: Partial<ComponentProps<typeof AirspaceHeader>> = {}) {
  return render(AirspaceHeader, {
    airspace,
    locale: 'en',
    compact: false,
    onBack: () => {},
    onClose: () => {},
    ...props,
  });
}

describe('AirspaceHeader.svelte', () => {
  it('shows the name, the class, and the type', async () => {
    await renderHeader();

    await expect
      .element(page.getByRole('heading', { level: 1, name: 'Düsseldorf CTR' }))
      .toBeVisible();
    await expect.element(page.getByText('D', { exact: true })).toBeVisible();
    await expect.element(page.getByText('Control zone')).toBeVisible();
  });

  it('shows only the name when compact', async () => {
    await renderHeader({ compact: true });

    await expect.element(page.getByRole('heading', { name: 'Düsseldorf CTR' })).toBeVisible();
    await expect.element(page.getByText('Control zone')).not.toBeInTheDocument();
  });

  it('names an airspace without a name', async () => {
    let properties = { ...airspace.properties, name: undefined };
    await renderHeader({ airspace: { ...airspace, properties } });

    await expect.element(page.getByRole('heading', { name: 'Unnamed airspace' })).toBeVisible();
  });

  it('keeps its height while the airspace loads', async () => {
    let { container, rerender } = await renderHeader({ airspace: undefined });
    await expect
      .element(page.getByRole('heading', { name: 'Airspace', exact: true }))
      .toBeVisible();
    let header = container.querySelector('header')!;
    let height = header.clientHeight;

    await rerender({ airspace });

    await expect.element(page.getByText('Control zone')).toBeVisible();
    expect(header.clientHeight).toBe(height);
  });

  it('goes back and closes', async () => {
    let onBack = vi.fn();
    let onClose = vi.fn();
    await renderHeader({ onBack, onClose });

    await page.getByRole('button', { name: 'Back', exact: true }).click();
    expect(onBack).toHaveBeenCalledOnce();
    await page.getByRole('button', { name: 'Back to map' }).click();
    expect(onClose).toHaveBeenCalledOnce();
  });

  it('has no back button without a list', async () => {
    await renderHeader({ onBack: undefined });

    await expect.element(page.getByRole('button', { name: 'Back to map' })).toBeVisible();
    await expect
      .element(page.getByRole('button', { name: 'Back', exact: true }))
      .not.toBeInTheDocument();
  });
});
