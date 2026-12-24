import type { Instruments } from '#lib/protocol/generated/Instruments.js';
import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

import { describe, expect, it } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { instrumentsFixture } from '#lib/instruments.fixture.js';
import { metricUnits } from '#lib/settings.fixture.js';
import { EMPTY_DERIVED_INSTRUMENTS, EMPTY_INSTRUMENTS } from '#lib/stores/instruments.svelte.js';
import MapDebugOverlay from './MapDebugOverlay.svelte';

const emptyInstruments = instrumentsFixture();

function text(element: Element): string {
  return element.textContent.replace(/\s+/g, ' ').trim();
}

function readValues(container: HTMLElement): { label: string; value: string }[] {
  let labels = Array.from(container.querySelectorAll('dt'));
  let values = Array.from(container.querySelectorAll('dd'));
  if (labels.length !== values.length) throw new Error('Debug value labels do not match values');

  return labels.map((label, index) => ({
    label: text(label),
    value: text(values[index]),
  }));
}

describe('MapDebugOverlay.svelte', () => {
  it('is hidden until the D key is pressed, then toggles off again', async () => {
    render(MapDebugOverlay, { map: undefined, instruments: emptyInstruments, units: metricUnits });

    let zoom = page.getByText('Zoom');
    await expect.element(zoom).not.toBeInTheDocument();

    await userEvent.keyboard('d');
    await expect.element(zoom).toBeInTheDocument();

    await userEvent.keyboard('d');
    await expect.element(zoom).not.toBeInTheDocument();
  });

  it('keeps missing values and map coordinates unchanged', async () => {
    let view = await render(MapDebugOverlay, {
      map: undefined,
      instruments: emptyInstruments,
      units: metricUnits,
    });

    await userEvent.keyboard('d');

    expect(readValues(view.container)).toMatchSnapshot();
  });

  it('shows the current flight values once visible', async () => {
    let instruments: Instruments = {
      gps: {
        position: { latitudeDegrees: 50.823, longitudeDegrees: 6.186 },
        altitudeMeters: 190,
        groundSpeedMetersPerSecond: 30,
        trackDegrees: 45,
        turnRateDegreesPerSecond: null,
        fixTime: { type: 'utcInstant', unixMilliseconds: 1_767_268_800_000 },
        stale: false,
      },
      pressureAltitude: { meters: 1_000, stale: false },
      trueAirspeed: { metersPerSecond: 50, stale: false },
      terrainElevation: null,
      altitudeAgl: null,
      solarPosition: null,
      derived: null,
    };
    let view = await render(MapDebugOverlay, {
      map: undefined,
      instruments,
      units: metricUnits,
    });

    await userEvent.keyboard('d');

    expect(readValues(view.container)).toMatchSnapshot();
    expect(view.container.querySelectorAll('dd.stale')).toHaveLength(0);
  });

  it('shows every estimate the core derived', async () => {
    let instruments: Instruments = {
      ...EMPTY_INSTRUMENTS,
      derived: {
        ...EMPTY_DERIVED_INSTRUMENTS,
        rawVerticalSpeed: { metersPerSecond: 1.7, stale: false },
        verticalSpeed: { metersPerSecond: 1.6, stale: false },
        relativeVario: { metersPerSecond: 1.3, stale: true },
        airspeed: { metersPerSecond: 25, stale: false },
        heading: { degrees: 265.4, stale: false },
      },
    };
    render(MapDebugOverlay, { map: undefined, instruments, units: metricUnits });

    await userEvent.keyboard('d');

    await expect.element(page.getByText('1.70 m/s', { exact: true })).toBeInTheDocument();
    await expect.element(page.getByText('1.60 m/s', { exact: true })).toBeInTheDocument();
    await expect.element(page.getByText('1.30 m/s', { exact: true })).toHaveClass('stale');
    await expect.element(page.getByText('90.0 km/h', { exact: true })).toBeInTheDocument();
    await expect.element(page.getByText('265°', { exact: true })).toBeInTheDocument();
  });

  it('wraps a rounded heading at north', async () => {
    let instruments: Instruments = {
      ...EMPTY_INSTRUMENTS,
      derived: {
        ...EMPTY_DERIVED_INSTRUMENTS,
        heading: { degrees: 359.6, stale: false },
      },
    };
    render(MapDebugOverlay, { map: undefined, instruments, units: metricUnits });

    await userEvent.keyboard('d');

    await expect.element(page.getByText('0°', { exact: true })).toBeInTheDocument();
  });

  it('uses the selected vertical-speed unit and stale styling', async () => {
    let instruments: Instruments = {
      ...EMPTY_INSTRUMENTS,
      derived: {
        ...EMPTY_DERIVED_INSTRUMENTS,
        rawVerticalSpeed: { metersPerSecond: 1, stale: true },
        verticalSpeed: { metersPerSecond: 2, stale: false },
      },
    };
    let units: UnitSettings = { ...metricUnits, verticalSpeed: 'ft/min' };
    let view = await render(MapDebugOverlay, { map: undefined, instruments, units });

    await userEvent.keyboard('d');

    await expect.element(page.getByText('196.85 ft/min', { exact: true })).toBeInTheDocument();
    expect(Array.from(view.container.querySelectorAll('dd.stale'), text)).toEqual([
      '196.85 ft/min',
    ]);

    instruments = {
      ...EMPTY_INSTRUMENTS,
      derived: {
        ...EMPTY_DERIVED_INSTRUMENTS,
        rawVerticalSpeed: { metersPerSecond: 1, stale: false },
        verticalSpeed: { metersPerSecond: 2, stale: true },
        relativeVario: { metersPerSecond: 3, stale: true },
      },
    };
    await view.rerender({ map: undefined, instruments, units });

    await expect.element(page.getByText('393.70 ft/min', { exact: true })).toBeInTheDocument();
    await expect.element(page.getByText('590.55 ft/min', { exact: true })).toBeInTheDocument();
    expect(Array.from(view.container.querySelectorAll('dd.stale'), text)).toEqual([
      '393.70 ft/min',
      '590.55 ft/min',
    ]);
  });

  it('uses the selected altitude and speed units', async () => {
    let instruments: Instruments = {
      gps: {
        position: { latitudeDegrees: 50.823, longitudeDegrees: 6.186 },
        altitudeMeters: 190,
        groundSpeedMetersPerSecond: 30,
        trackDegrees: 45,
        turnRateDegreesPerSecond: null,
        fixTime: { type: 'utcTimeOfDay', millisecondsSinceMidnight: 43_201_250 },
        stale: true,
      },
      pressureAltitude: { meters: 1_000, stale: true },
      trueAirspeed: { metersPerSecond: 50, stale: true },
      terrainElevation: null,
      altitudeAgl: null,
      solarPosition: null,
      derived: null,
    };
    let units: UnitSettings = {
      ...metricUnits,
      altitude: 'ft',
      distance: 'nm',
      speed: 'kt',
      verticalSpeed: 'ft/min',
    };
    let view = await render(MapDebugOverlay, { map: undefined, instruments, units });

    await userEvent.keyboard('d');

    expect(readValues(view.container)).toMatchSnapshot();
    expect(Array.from(view.container.querySelectorAll('dd.stale'), text)).toEqual([
      '50.82300, 6.18600',
      '12:00:01.250 UTC',
      '623 ft',
      '3281 ft',
    ]);
  });

  it.each([
    { unit: 'm' as const, elevation: '100 m' },
    { unit: 'ft' as const, elevation: '328 ft' },
  ])('shows the terrain elevation in $unit', async ({ unit, elevation }) => {
    let instruments = { ...EMPTY_INSTRUMENTS, terrainElevation: { meters: 100, stale: true } };
    let units = { ...metricUnits, altitude: unit };
    let view = await render(MapDebugOverlay, { map: undefined, instruments, units });

    await userEvent.keyboard('d');

    expect(readValues(view.container).at(-1)).toEqual({
      label: 'Terrain elevation',
      value: elevation,
    });
    expect(Array.from(view.container.querySelectorAll('dd.stale'), text)).toEqual([elevation]);
  });
});
