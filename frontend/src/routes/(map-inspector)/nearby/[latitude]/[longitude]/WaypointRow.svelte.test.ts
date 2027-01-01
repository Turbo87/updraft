import type { ComponentProps } from 'svelte';
import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import { metricUnits } from '#lib/settings.fixture.js';

import '../../../../../app.css';

import WaypointRow from './WaypointRow.svelte';

const waypoint: WaypointFeature = {
  type: 'Feature',
  geometry: { type: 'Point', coordinates: [6, 50.1] },
  properties: {
    id: '1:0:0',
    sourceName: 'test.cup',
    name: 'Test airfield',
    kind: 2,
    elevationMeters: 60,
    frequency: '123.500',
    notes: '',
  },
};
const ownship: GpsInstruments = {
  position: { latitudeDegrees: 50, longitudeDegrees: 6 },
  altitudeMeters: 1000,
  groundSpeedMetersPerSecond: 30,
  trackDegrees: 0,
  turnRateDegreesPerSecond: null,
  fixTime: null,
  stale: false,
};

function renderRow(props: Partial<ComponentProps<typeof WaypointRow>> = {}) {
  return render(WaypointRow, {
    waypoint,
    ownship,
    arrival: undefined,
    units: metricUnits,
    ...props,
  });
}

describe('WaypointRow.svelte', () => {
  it('links to the waypoint details', async () => {
    await renderRow();

    await expect
      .element(page.getByRole('link', { name: /Test airfield/ }))
      .toHaveAttribute('href', '/waypoints/1:0:0');
  });

  it('shows the terrain elevation when it replaces the one from the file', async () => {
    let properties = { ...waypoint.properties, elevationMeters: 0, terrainElevationMeters: 1649.2 };
    await renderRow({ waypoint: { ...waypoint, properties } });

    await expect.element(page.getByText('1649 m · 123.500 MHz · Grass airfield')).toBeVisible();
  });

  it('shows no elevation when it is not known', async () => {
    let properties = { ...waypoint.properties, elevationMeters: undefined };
    await renderRow({ waypoint: { ...waypoint, properties } });

    await expect
      .element(page.getByText('123.500 MHz · Grass airfield', { exact: true }))
      .toBeVisible();
  });

  it('shows the elevation and the frequency', async () => {
    await renderRow();

    await expect.element(page.getByText('60 m · 123.500 MHz · Grass airfield')).toBeVisible();
  });

  it('shows the distance from the ownship', async () => {
    await renderRow({
      units: { ...metricUnits, altitude: 'ft', distance: 'nm', speed: 'kt', verticalSpeed: 'kt' },
    });

    await expect.element(page.getByText('6.0 nm')).toBeVisible();
  });

  it('shows a distance of 10 or more without a decimal', async () => {
    await renderRow();

    await expect.element(page.getByText('11 km', { exact: true })).toBeVisible();
  });

  it('shows the arrival height', async () => {
    await renderRow({
      arrival: { marginMeters: 250.4, status: 'reachable', stale: false },
      units: { ...metricUnits, altitude: 'ft' },
    });

    await expect.element(page.getByRole('link')).toHaveTextContent(/\+822\s*ft/);
  });

  it('shows a negative arrival height with a minus sign', async () => {
    await renderRow({ arrival: { marginMeters: -100, status: 'unreachable', stale: false } });

    await expect.element(page.getByRole('link')).toHaveTextContent(/−100\s*m/);
  });

  it('shows no arrival height without a value', async () => {
    await renderRow();

    await expect.element(page.getByRole('link')).not.toHaveTextContent(/[+−]\d/);
  });

  it('shows no distance without a GPS position', async () => {
    await renderRow({ ownship: null });

    await expect.element(page.getByRole('link')).not.toHaveTextContent(/km/);
  });

  it.each([
    [{ marginMeters: 250, status: 'reachable', stale: false }, '--color-success-text'],
    [{ marginMeters: -50, status: 'belowReserve', stale: false }, '--color-caution-text'],
    [{ marginMeters: -400, status: 'unreachable', stale: false }, '--color-error-text'],
    [{ marginMeters: 250, status: 'reachable', stale: true }, '--color-value-stale'],
    [undefined, '--color-violet-700'],
  ] as const)('colors the symbol and the arrival height of %o with %s', async (arrival, token) => {
    await renderRow({ arrival });

    let probe = document.createElement('span');
    probe.style.color = `var(${token})`;
    document.body.append(probe);
    try {
      let expected = getComputedStyle(probe).color;
      let symbol = document.querySelector<HTMLElement>('.waypoint-symbol')!;
      expect(getComputedStyle(symbol).color).toBe(expected);
      if (arrival) {
        let height = page.getByText(/^[+−]\d+\s*m$/).element();
        expect(getComputedStyle(height).color).toBe(expected);
      }
    } finally {
      probe.remove();
    }
  });
});
