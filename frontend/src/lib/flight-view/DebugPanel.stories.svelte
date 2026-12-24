<script module lang="ts">
  import type { Instruments } from '#lib/protocol/generated/Instruments.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { MapState } from '#lib/map-state.svelte.js';
  import { metricUnits } from '#lib/settings.fixture.js';
  import { EMPTY_DERIVED_INSTRUMENTS, EMPTY_INSTRUMENTS } from '#lib/stores/instruments.svelte.js';
  import preview from '../../../.storybook/preview';
  import DebugPanel from './DebugPanel.svelte';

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

  const { Story } = preview.meta({
    title: 'Flight View/DebugPanel',
    component: DebugPanel,
    args: { mapState: new MapState() },
  });
</script>

<Story name="Metric" args={{ instruments, units: metricUnits }} />
<Story name="Aviation" args={{ instruments: staleInstruments, units: aviationUnits }} />
<Story name="Unavailable" args={{ instruments: EMPTY_INSTRUMENTS, units: metricUnits }} />
