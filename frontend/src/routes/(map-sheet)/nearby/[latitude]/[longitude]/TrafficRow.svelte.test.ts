import type { ComponentProps } from 'svelte';
import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import '../../../../../app.css';

import { trafficTarget } from '#lib/traffic.fixture.js';
import TrafficRow from './TrafficRow.svelte';

const ID = 'flarm:ABC123';
const ownship: GpsInstruments = {
  position: { latitudeDegrees: 50, longitudeDegrees: 6 },
  altitudeMeters: 1000,
  groundSpeedMetersPerSecond: 30,
  trackDegrees: 0,
  turnRateDegreesPerSecond: null,
  fixTime: null,
  stale: false,
};
const target = trafficTarget(ID, {
  altitudeMslMeters: 1250,
  trafficType: 'towPlane',
  broadcastIdentity: { callsign: 'TOW', registration: 'D-EFGH', pilotName: 'Jane Doe' },
  flarmnet: {
    flarmId: 'ABC123',
    callSign: '',
    registration: '',
    planeType: 'Robin DR400',
    pilotName: 'John Doe',
    airfield: '',
    frequency: '',
  },
});

function renderRow(props: Partial<ComponentProps<typeof TrafficRow>> = {}) {
  return render(TrafficRow, {
    traffic: { id: ID, target, available: true },
    ownship,
    units: { altitude: 'm', distance: 'km', speed: 'km/h', verticalSpeed: 'm/s' },
    climbAverageMethod: 'smoothed20s',
    locale: 'en',
    ...props,
  });
}

const glider = trafficTarget(ID, {
  altitudeMslMeters: 1250,
  trafficType: 'glider',
  climb: { average20s: 0.4, average30s: 0.6, normalizedEma: 0.8, smoothed20s: 1.44 },
});

describe('TrafficRow.svelte', () => {
  it('links to the traffic details', async () => {
    await renderRow();

    await expect
      .element(page.getByRole('link', { name: /TOW · D-EFGH/ }))
      .toHaveAttribute('href', '/traffic/flarm:ABC123');
  });

  it('shows the pilot and the aircraft model', async () => {
    await renderRow();

    await expect.element(page.getByText('Jane Doe · Robin DR400')).toBeVisible();
  });

  it('shows the traffic type without an aircraft model', async () => {
    await renderRow({
      traffic: { id: ID, target: trafficTarget(ID, { trafficType: 'towPlane' }), available: true },
    });

    await expect.element(page.getByText('Tow plane', { exact: true })).toBeVisible();
  });

  it('shows the relative altitude above the MSL altitude', async () => {
    await renderRow({
      units: { altitude: 'ft', distance: 'km', speed: 'km/h', verticalSpeed: 'kt' },
    });

    let relative = page.getByText(/^\+820\s*ft$/);
    let msl = page.getByText('4101 ft', { exact: true });
    await expect.element(relative).toBeVisible();
    await expect.element(msl).toBeVisible();
    expect(relative.element().getBoundingClientRect().bottom).toBeLessThanOrEqual(
      msl.element().getBoundingClientRect().top,
    );
  });

  it('shows a negative relative altitude with a minus sign', async () => {
    await renderRow({
      traffic: { id: ID, target: { ...target, altitudeMslMeters: 900 }, available: true },
    });

    await expect.element(page.getByText(/^−100\s*m$/)).toBeVisible();
  });

  it('shows no relative altitude without an ownship altitude', async () => {
    await renderRow({ ownship: null });

    await expect.element(page.getByText('1250 m', { exact: true })).toBeVisible();
    await expect.element(page.getByRole('link')).not.toHaveTextContent(/[+−]\d/);
  });

  it('marks an unavailable target', async () => {
    await renderRow({ traffic: { id: ID, target, available: false } });

    await expect.element(page.getByText('Jane Doe · Robin DR400 · Unavailable')).toBeVisible();
  });

  it('shows the traffic ID for a target without data', async () => {
    await renderRow({ traffic: { id: ID, target: null, available: false } });

    await expect.element(page.getByRole('link')).toHaveTextContent(/FLARM ABC123\s*Unavailable/);
  });

  it('shows the average climb above the relative altitude for a glider', async () => {
    await renderRow({ traffic: { id: ID, target: glider, available: true } });

    let climb = page.getByText(/^\+1\.4\s*m\/s$/);
    let relative = page.getByText('+250 m');
    await expect.element(climb).toBeVisible();
    await expect.element(relative).toBeVisible();
    expect(climb.element().getBoundingClientRect().bottom).toBeLessThanOrEqual(
      relative.element().getBoundingClientRect().top,
    );
    await expect.element(page.getByRole('link')).not.toHaveTextContent(/1250/);
  });

  it('uses the climb average setting and the vertical speed unit', async () => {
    await renderRow({
      traffic: { id: ID, target: glider, available: true },
      climbAverageMethod: 'normalizedEma',
      units: { altitude: 'm', distance: 'km', speed: 'km/h', verticalSpeed: 'ft/min' },
    });

    await expect.element(page.getByText(/^\+157\s*ft\/min$/)).toBeVisible();
  });

  it('shows a sink with a minus sign', async () => {
    let sinking = { ...glider, climb: { ...glider.climb!, smoothed20s: -0.83 } };
    await renderRow({ traffic: { id: ID, target: sinking, available: true } });

    await expect.element(page.getByText(/^−0\.8\s*m\/s$/)).toBeVisible();
  });

  it('shows no climb for an unavailable target', async () => {
    await renderRow({ traffic: { id: ID, target: glider, available: false } });

    await expect.element(page.getByText('1250 m', { exact: true })).toBeVisible();
    await expect.element(page.getByRole('link')).not.toHaveTextContent(/m\/s/);
  });

  it('shows the MSL altitude below the climb without an ownship altitude', async () => {
    await renderRow({ traffic: { id: ID, target: glider, available: true }, ownship: null });

    await expect.element(page.getByText('1250 m', { exact: true })).toBeVisible();
  });

  it.each([
    [1.44, '--color-success-text'],
    [-0.83, '--color-error-text'],
    [0.02, '--color-text'],
  ])('colors a climb of %s m/s with %s', async (smoothed20s, token) => {
    let target = { ...glider, climb: { ...glider.climb!, smoothed20s } };
    await renderRow({ traffic: { id: ID, target, available: true } });

    let probe = document.createElement('span');
    probe.style.color = `var(${token})`;
    document.body.append(probe);
    try {
      let climb = page.getByText(/^[+−]?\d\.\d\s*m\/s$/).element();
      expect(getComputedStyle(climb).color).toBe(getComputedStyle(probe).color);
    } finally {
      probe.remove();
    }
  });
});
