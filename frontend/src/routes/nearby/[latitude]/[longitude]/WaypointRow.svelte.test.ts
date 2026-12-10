import type { ComponentProps } from 'svelte';
import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
import type { WaypointFeature } from '#lib/waypoints.js';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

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
    units: { altitude: 'm', distance: 'km', speed: 'km/h', verticalSpeed: 'm/s' },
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

  it('shows the elevation and the frequency', async () => {
    await renderRow();

    await expect.element(page.getByText('60 m · 123.500 MHz · Grass airfield')).toBeVisible();
  });

  it('shows the distance from the ownship', async () => {
    await renderRow({
      units: { altitude: 'ft', distance: 'nm', speed: 'kt', verticalSpeed: 'kt' },
    });

    await expect.element(page.getByText('6.0 nm')).toBeVisible();
  });

  it('shows no distance without a GPS position', async () => {
    await renderRow({ ownship: null });

    await expect.element(page.getByRole('link')).not.toHaveTextContent(/km/);
  });
});
