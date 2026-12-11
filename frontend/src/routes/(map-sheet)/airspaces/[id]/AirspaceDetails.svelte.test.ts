import type { Map } from 'maplibre-gl';

import { expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../app.css';

import { AIRSPACE_BROWSER_FIXTURE } from '#lib/map/airspace.fixture.js';
import AirspaceDetails from './AirspaceDetails.svelte';

const map = {
  on() {},
  off() {},
  isSourceLoaded: () => true,
  getSource: () => ({ getData: async () => AIRSPACE_BROWSER_FIXTURE }),
} as unknown as Map;

it('shows the reference section of the airspace with the ID', async () => {
  await render(AirspaceDetails, {
    altitudeUnit: 'm',
    qnh: 1008,
    id: '1:0:0',
    locale: 'en',
    map,
  });

  await expect.element(page.getByText('Düsseldorf CTR')).toBeVisible();
  await expect.element(page.getByText('≈ 3614 m (QNH 1008)')).toBeVisible();
  await expect.element(page.getByText('Köln RMZ')).not.toBeInTheDocument();
});

it('shows the limits in the display unit and the radio box above the reference section', async () => {
  let { container } = await render(AirspaceDetails, {
    altitudeUnit: 'm',
    qnh: 1008,
    id: '1:0:0',
    locale: 'en',
    map,
  });

  await expect.element(page.getByText('Düsseldorf CTR')).toBeVisible();
  let text = container.textContent.replace(/\s+/g, ' ').trim();
  expect(text).toMatch(
    /^Upper limit 1524 m Lower limit GND TOWER 123.450 MHz 121.500 Squawk 0123 Name /,
  );
});
