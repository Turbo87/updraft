import type { Map } from 'maplibre-gl';
import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

import { expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
import { EMPTY_DERIVED_INSTRUMENTS, EMPTY_INSTRUMENTS } from '#lib/stores/instruments.svelte.js';
import AirspaceDetails from './AirspaceDetails.svelte';

const UNITS: UnitSettings = { altitude: 'm', distance: 'km', speed: 'km/h', verticalSpeed: 'm/s' };

const map = {
  on() {},
  off() {},
  isSourceLoaded: () => true,
  getSource: () => ({ getData: async () => AIRSPACE_BROWSER_FIXTURE }),
} as unknown as Map;

it('shows the reference section of the airspace with the ID', async () => {
  await render(AirspaceDetails, {
    units: UNITS,
    instruments: EMPTY_INSTRUMENTS,
    qnh: 1008,
    horizontalDistance: null,
    id: '1:0:0',
    locale: 'en',
    map,
  });

  await expect.element(page.getByText('Düsseldorf CTR')).toBeVisible();
  await expect.element(page.getByText('≈ 3614 m (QNH 1008)')).toBeVisible();
  await expect.element(page.getByText('Köln RMZ')).not.toBeInTheDocument();
});

it('shows the relation, the altitude bar, the limits, and the radio box above the reference section', async () => {
  let { container } = await render(AirspaceDetails, {
    units: UNITS,
    instruments: {
      ...EMPTY_INSTRUMENTS,
      altitudeAgl: { meters: 1500, stale: false },
      derived: {
        ...EMPTY_DERIVED_INSTRUMENTS,
        altitude: { altitudeMslMeters: 1600, stale: false },
      },
    },
    qnh: 1008,
    horizontalDistance: { meters: 3210, stale: false },
    warning: 'near',
    id: '1:0:0',
    locale: 'en',
    map,
  });

  await expect.element(page.getByText('Düsseldorf CTR')).toBeVisible();
  let text = container.textContent.replace(/\s+/g, ' ').trim();
  expect(text).toMatch(
    /^Airspace warning: near Horizontal 3.2 km Vertical 76 m above Upper limit 1524 m Lower limit GND TOWER 123.450 MHz 121.500 Squawk 0123 Name /,
  );
  expect(container.querySelector('.bar .ground')).not.toBeNull();
});
