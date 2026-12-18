import { describe, expect, it } from 'vitest';

import { instrumentsFixture } from '#lib/instruments.fixture.js';
import { settingsFixture } from '#lib/settings.fixture.js';
import { SettingsStore } from './settings.svelte';

describe('SettingsStore', () => {
  it('creates independent initial settings for each store', () => {
    let first = new SettingsStore();
    let second = new SettingsStore();

    expect(first.current).toEqual(second.current);
    expect(first.current).not.toBe(second.current);
    expect(first.current.units).not.toBe(second.current.units);
  });

  it('replaces its value with the latest settings topic', () => {
    let store = new SettingsStore();

    let value = settingsFixture({
      locale: 'de',
      climbAverageMethod: 'normalizedEma',
      hillshadeDirection: 'wind',
      trailColorMode: 'altitude',
      trailLength: 300,
      trailDriftCompensation: true,
      relativeAltitudeDistance: 18_520,
      trafficTrailMode: 'vario',
      ognTraffic: true,
      ownshipDeadReckoning: false,
      debugRecording: false,
      units: {
        altitude: 'ft',
        distance: 'nm',
        speed: 'kt',
        verticalSpeed: 'ft/min',
        mass: 'lb',
        wingLoading: 'lb/ft²',
        volume: 'US gal',
        centerOfGravity: 'in',
      },
    });
    store.apply({ topic: 'settings', value: structuredClone(value) });

    expect(store.current).toEqual(value);
  });

  it('ignores unrelated topics', () => {
    let store = new SettingsStore();

    store.apply({
      topic: 'instruments',
      value: instrumentsFixture(),
    });

    expect(store.current).toEqual({
      locale: null,
      arrivalReserve: 200,
      climbAverageMethod: 'smoothed20s',
      hillshadeDirection: 'fixed',
      trailColorMode: 'relativeVario',
      trailLength: 60,
      trailDriftCompensation: false,
      relativeAltitudeDistance: 10_000,
      trafficTrailMode: 'vario',
      ognTraffic: true,
      ownshipDeadReckoning: true,
      debugRecording: false,
      energyCompensation: true,
      flarmPositionCorrection: true,
      units: {
        altitude: 'm',
        distance: 'km',
        speed: 'km/h',
        verticalSpeed: 'm/s',
        mass: 'kg',
        wingLoading: 'kg/m²',
        volume: 'L',
        centerOfGravity: 'mm',
      },
    });
  });
});
