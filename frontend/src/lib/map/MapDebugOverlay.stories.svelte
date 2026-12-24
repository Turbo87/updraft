<script module lang="ts">
  import type { Map } from 'maplibre-gl';
  import type { Instruments } from '#lib/protocol/generated/Instruments.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { metricUnits } from '#lib/settings.fixture.js';
  import { EMPTY_DERIVED_INSTRUMENTS, EMPTY_INSTRUMENTS } from '#lib/stores/instruments.svelte.js';
  import preview from '../../../.storybook/preview';
  import MapDebugOverlay from './MapDebugOverlay.svelte';

  const instruments = {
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
    trueAirspeed: null,
    terrainElevation: { meters: 100, stale: false },
    altitudeAgl: null,
    solarPosition: null,
    derived: {
      ...EMPTY_DERIVED_INSTRUMENTS,
      rawVerticalSpeed: { metersPerSecond: -1.72, stale: false },
      verticalSpeed: { metersPerSecond: -1.64, stale: false },
      relativeVario: { metersPerSecond: 0.31, stale: false },
      airspeed: { metersPerSecond: 28.4, stale: false },
      heading: { degrees: 265, stale: false },
    },
  } satisfies Instruments;

  const staleInstruments = {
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
    trueAirspeed: null,
    terrainElevation: { meters: 200, stale: true },
    altitudeAgl: null,
    solarPosition: null,
    derived: {
      ...EMPTY_DERIVED_INSTRUMENTS,
      rawVerticalSpeed: { metersPerSecond: -1.72, stale: true },
      verticalSpeed: { metersPerSecond: -1.64, stale: true },
      relativeVario: { metersPerSecond: 0.31, stale: true },
      airspeed: { metersPerSecond: 28.4, stale: true },
      heading: { degrees: 265, stale: true },
    },
  } satisfies Instruments;

  const aviationUnits: UnitSettings = {
    ...metricUnits,
    altitude: 'ft',
    distance: 'nm',
    speed: 'kt',
    verticalSpeed: 'ft/min',
  };

  const map = {
    getZoom: () => 11.25,
    getCenter: () => ({ lng: 6.186, lat: 50.823 }),
    on: () => map,
    off: () => map,
  } as unknown as Map;

  const { Story } = preview.meta({
    title: 'Map/MapDebugOverlay',
    component: MapDebugOverlay,
  });
</script>

<Story name="Hidden" args={{ map, instruments, units: metricUnits }} />
<Story
  name="Metric"
  args={{ map, instruments, units: metricUnits }}
  play={async ({ userEvent }) => {
    await userEvent.keyboard('d');
  }}
/>
<Story
  name="Aviation"
  args={{ map, instruments: staleInstruments, units: aviationUnits }}
  play={async ({ userEvent }) => {
    await userEvent.keyboard('d');
  }}
/>

<Story
  name="Unavailable"
  args={{ map, instruments: EMPTY_INSTRUMENTS, units: metricUnits }}
  play={async ({ userEvent }) => {
    await userEvent.keyboard('d');
  }}
/>
