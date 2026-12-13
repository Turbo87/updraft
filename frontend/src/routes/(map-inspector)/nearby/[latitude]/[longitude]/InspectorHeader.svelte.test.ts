import type { ComponentProps } from 'svelte';
import type { PositionInspection } from '#lib/client/index.js';

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../../app.css';

import InspectorHeader from './InspectorHeader.svelte';

const ownship = { distanceMeters: 12_400, bearingDegrees: 271.4 };
const units = { distance: 'km', altitude: 'm' } as const;
const inspection: PositionInspection = {
  terrainElevationMeters: 642.4,
  glide: {
    arrival: { marginMeters: 410.4, status: 'reachable' },
    requiredGlideRatio: 24.4,
    stale: false,
  },
};

type Props = ComponentProps<typeof InspectorHeader>;

function renderHeader(props: Partial<Props> = {}) {
  return render(InspectorHeader, {
    ownship,
    inspection,
    units,
    compact: false,
    onClose: () => {},
    ...props,
  });
}

function glide(changes: Partial<NonNullable<PositionInspection['glide']>>): PositionInspection {
  return { ...inspection, glide: { ...inspection.glide!, ...changes } };
}

function tokenColor(token: string): string {
  let probe = document.createElement('span');
  probe.style.color = `var(${token})`;
  document.body.append(probe);
  try {
    return getComputedStyle(probe).color;
  } finally {
    probe.remove();
  }
}

// A width that fits all values without the width fitting.
beforeEach(() => page.viewport(800, 600));

describe('InspectorHeader.svelte', () => {
  it('shows the distance, the elevation, the arrival, the bearing, and the required L/D', async () => {
    await renderHeader();

    await expect.element(page.getByText('Distance')).toBeVisible();
    await expect.element(page.getByText(/^12\s*km$/)).toBeVisible();
    await expect.element(page.getByText('Elevation')).toBeVisible();
    await expect.element(page.getByText(/^642\s*m$/)).toBeVisible();
    await expect.element(page.getByText('Arrival')).toBeVisible();
    await expect.element(page.getByText(/^\+410\s*m$/)).toBeVisible();
    await expect.element(page.getByText('271°')).toBeVisible();
    await expect.element(page.getByText('Bearing')).toBeInTheDocument();
    await expect.element(page.getByText('L/D')).toBeVisible();
    await expect.element(page.getByText('24', { exact: true })).toBeVisible();
    await expect.element(page.getByText(/No GPS position is available/)).not.toBeInTheDocument();
  });

  it('converts the values to the selected units', async () => {
    await renderHeader({ units: { distance: 'nm', altitude: 'ft' } });

    await expect.element(page.getByText(/^6\.7\s*nm$/)).toBeVisible();
    await expect.element(page.getByText(/^2108\s*ft$/)).toBeVisible();
    await expect.element(page.getByText(/^\+1346\s*ft$/)).toBeVisible();
  });

  it('shows the bearing and the L/D smaller than the distance, at the end of the row', async () => {
    await renderHeader();

    let distance = page.getByText(/^12\s*km$/).element();
    let bearing = page.getByText('271°').element();
    let ratio = page.getByText('L/D').element().parentElement!;
    let close = page.getByRole('button', { name: 'Back to map' }).element();
    expect(bearing.getBoundingClientRect().right).toBeCloseTo(
      close.getBoundingClientRect().left - 8,
      0,
    );
    expect(ratio.getBoundingClientRect().top).toBeGreaterThan(bearing.getBoundingClientRect().top);
    for (let element of [bearing, ratio]) {
      expect(parseFloat(getComputedStyle(element).fontSize)).toBeLessThan(
        parseFloat(getComputedStyle(distance).fontSize),
      );
    }
  });

  it.each([
    ['before the first response', undefined],
    ['without terrain', { terrainElevationMeters: null, glide: null }],
  ])('shows placeholders for the terrain values %s', async (_, inspection) => {
    await renderHeader({ inspection });

    await expect.element(page.getByText(/^12\s*km$/)).toBeVisible();
    await expect.element(page.getByText('Elevation')).toBeVisible();
    await expect.element(page.getByText('Arrival')).toBeVisible();
    expect(page.getByText('—', { exact: true }).elements()).toHaveLength(3);
  });

  it('shows placeholders for the arrival and the L/D without glide values', async () => {
    await renderHeader({ inspection: { terrainElevationMeters: 642, glide: null } });

    await expect.element(page.getByText(/^642\s*m$/)).toBeVisible();
    expect(page.getByText('—', { exact: true }).elements()).toHaveLength(2);
  });

  it('shows a placeholder for the arrival when the glide has no solution', async () => {
    await renderHeader({ inspection: glide({ arrival: null }) });

    await expect.element(page.getByText('24', { exact: true })).toBeVisible();
    expect(page.getByText('—', { exact: true }).elements()).toHaveLength(1);
  });

  it.each([
    [24.4, '24'],
    [99.4, '99'],
    [99.6, '99+'],
    [450, '99+'],
    [null, '99+'],
  ])('shows the required L/D %s as %s', async (requiredGlideRatio, expected) => {
    await renderHeader({ inspection: glide({ requiredGlideRatio }) });

    await expect.element(page.getByText(expected, { exact: true })).toBeVisible();
  });

  it.each([
    ['reachable', false, '--color-success-text'],
    ['belowReserve', false, '--color-caution-text'],
    ['unreachable', false, '--color-error-text'],
    ['reachable', true, '--color-value-stale'],
  ] as const)('colors a %s arrival with stale %s with %s', async (status, stale, token) => {
    await renderHeader({ inspection: glide({ arrival: { marginMeters: 410, status }, stale }) });

    let arrival = page.getByText(/^\+410\s*m$/).element();
    expect(getComputedStyle(arrival).color).toBe(tokenColor(token));
  });

  it('shows a stale L/D in grey', async () => {
    await renderHeader({ inspection: glide({ stale: true }) });

    let ratio = page.getByText('24', { exact: true }).element();
    expect(getComputedStyle(ratio).color).toBe(tokenColor('--color-value-stale'));
  });

  it('shows the elevation and a centered notice without an ownship position', async () => {
    await renderHeader({ ownship: null, inspection: { terrainElevationMeters: 642, glide: null } });

    await expect.element(page.getByText(/^642\s*m$/)).toBeVisible();
    let notice = page.getByText(/No GPS position is available/);
    await expect.element(notice).toBeVisible();
    expect(getComputedStyle(notice.element()).textAlign).toBe('center');
    await expect.element(page.getByText('Distance')).not.toBeInTheDocument();
    await expect.element(page.getByText('Arrival')).not.toBeInTheDocument();
    await expect.element(page.getByText('—', { exact: true })).not.toBeInTheDocument();
  });

  it.each([
    ['before the first response', undefined],
    ['without terrain', { terrainElevationMeters: null, glide: null }],
  ])('shows only a notice without an ownship position %s', async (_, inspection) => {
    await renderHeader({ ownship: null, inspection });

    await expect.element(page.getByText(/No GPS position is available/)).toBeVisible();
    await expect.element(page.getByText('Elevation')).not.toBeInTheDocument();
    await expect.element(page.getByText('Distance')).not.toBeInTheDocument();
  });

  it('shrinks to one 48-pixel row without labels in compact mode', async () => {
    await renderHeader({ compact: true });

    await expect.element(page.getByText(/^12\s*km$/)).toBeVisible();
    await expect.element(page.getByText('Distance')).not.toBeVisible();
    await expect.element(page.getByText('Elevation')).not.toBeVisible();
    expect(page.getByRole('banner').element().getBoundingClientRect().height).toBe(48);
  });

  it('closes the inspection', async () => {
    let onClose = vi.fn();
    await renderHeader({ onClose });

    await page.getByRole('button', { name: 'Back to map' }).click();
    expect(onClose).toHaveBeenCalledOnce();
  });

  describe('width fitting', () => {
    async function renderAtWidth(width: number, props: Partial<Props> = {}) {
      let view = await renderHeader(props);
      let header = view.container.querySelector('header')!;
      header.style.width = `${width}px`;
      await document.fonts.ready;
      let row = header.querySelector<HTMLElement>('.values')!;
      let distance = row.querySelector<HTMLElement>('.primary')!;
      return { header, row, distance };
    }

    function zoom(element: HTMLElement): number {
      return parseFloat(getComputedStyle(element).zoom);
    }

    function fits(row: HTMLElement): boolean {
      return row.scrollWidth <= row.clientWidth;
    }

    /** The header width that fits the large values without the right column. */
    async function widthWithoutRightColumn(): Promise<number> {
      let { header, row } = await renderAtWidth(800);
      let primaries = row.querySelectorAll<HTMLElement>('.primary');
      let last = primaries[primaries.length - 1].getBoundingClientRect().right;
      let right = page.getByRole('button', { name: 'Back to map' }).element();
      let { left } = header.getBoundingClientRect();
      let width =
        last -
        left +
        (header.getBoundingClientRect().right - right.getBoundingClientRect().left) +
        8;
      document.body.innerHTML = '';
      return Math.ceil(width) + 4;
    }

    it('shows all values when the row fits', async () => {
      let { row, distance } = await renderAtWidth(800);

      await expect.element(page.getByText('271°')).toBeVisible();
      await expect.element(page.getByText('L/D')).toBeVisible();
      expect(zoom(distance)).toBe(1);
      expect(fits(row)).toBe(true);
    });

    it('hides the bearing and the L/D before it scales the values', async () => {
      let width = await widthWithoutRightColumn();
      let { row, distance } = await renderAtWidth(width);

      await expect.element(page.getByText('271°')).not.toBeVisible();
      await expect.element(page.getByText('L/D')).not.toBeVisible();
      expect(zoom(distance)).toBe(1);
      expect(fits(row)).toBe(true);
    });

    it('scales the values down when the row still does not fit', async () => {
      let { row, distance } = await renderAtWidth(240);

      await expect.element(page.getByText('271°')).not.toBeVisible();
      await expect.poll(() => fits(row)).toBe(true);
      expect(zoom(distance)).toBeLessThan(1);
    });

    it('fits the row again after a value or the width changes', async () => {
      let { header, row, distance } = await renderAtWidth(800);

      header.style.width = '240px';
      await expect.poll(() => zoom(distance)).toBeLessThan(1);
      expect(fits(row)).toBe(true);

      header.style.width = '800px';
      await expect.poll(() => zoom(distance)).toBe(1);
      await expect.element(page.getByText('271°')).toBeVisible();
    });

    it('fits the row after a longer value appears', async () => {
      let width = await widthWithoutRightColumn();
      let view = await renderHeader({ inspection: undefined });
      let header = view.container.querySelector('header')!;
      header.style.width = `${width}px`;
      let row = header.querySelector<HTMLElement>('.values')!;
      await expect.element(page.getByText('271°')).toBeVisible();

      await view.rerender({
        inspection: glide({ arrival: { marginMeters: -1234, status: 'unreachable' } }),
      });
      await expect.element(page.getByText('271°')).not.toBeVisible();
      await expect.poll(() => fits(row)).toBe(true);
    });

    it('keeps the fitted row when the header becomes compact', async () => {
      let width = await widthWithoutRightColumn();
      let view = await renderHeader();
      view.container.querySelector('header')!.style.width = `${width}px`;
      await expect.element(page.getByText('271°')).not.toBeVisible();

      await view.rerender({ compact: true });
      expect(view.container.querySelector('.values')).toHaveClass('without-secondary');
    });

    it('fits the compact row', async () => {
      let { row } = await renderAtWidth(240, { compact: true });

      await expect.poll(() => fits(row)).toBe(true);
      expect(page.getByRole('banner').element().getBoundingClientRect().height).toBe(48);
    });
  });
});
