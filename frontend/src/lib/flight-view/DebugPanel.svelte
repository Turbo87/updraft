<!--
@component
The debug panel shows the values that no infobox shows directly. It has no controls. Its labels are
not translated, because it is a tool for developers.
-->
<script lang="ts">
  import type { MapState } from '#lib/map-state.svelte.js';
  import type { FixTime } from '#lib/protocol/generated/FixTime.js';
  import type { Instruments } from '#lib/protocol/generated/Instruments.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { convertAltitude, convertSpeed, convertVerticalSpeed } from '#lib/units.js';

  type Props = {
    mapState: MapState;
    instruments: Instruments;
    units: UnitSettings;
  };

  let { mapState, instruments, units }: Props = $props();
  const gps = $derived(instruments.gps);
  const fixTime = $derived(formatFixTime(gps?.fixTime ?? null));
  const pressureAltitude = $derived(instruments.pressureAltitude);
  const derivedInstruments = $derived(instruments.derived);

  function heading(): string {
    let heading = derivedInstruments?.heading;
    return heading ? `${Math.round(heading.degrees) % 360}°` : '–';
  }

  function altitude(meters: number | null | undefined): string {
    return meters === null || meters === undefined
      ? '–'
      : `${convertAltitude(meters, units.altitude).toFixed(0)} ${units.altitude}`;
  }

  function speed(metersPerSecond: number | null | undefined): string {
    return metersPerSecond === null || metersPerSecond === undefined
      ? '–'
      : `${convertSpeed(metersPerSecond, units.speed).toFixed(1)} ${units.speed}`;
  }

  function verticalSpeed(metersPerSecond: number | null | undefined): string {
    return metersPerSecond === null || metersPerSecond === undefined
      ? '–'
      : `${convertVerticalSpeed(metersPerSecond, units.verticalSpeed).toFixed(2)} ${units.verticalSpeed}`;
  }

  function formatFixTime(value: FixTime | null): string {
    if (value === null) return '–';

    let timestamp =
      value.type === 'utcInstant' ? value.unixMilliseconds : value.millisecondsSinceMidnight;
    let iso = new Date(timestamp).toISOString();
    let time = `${iso.slice(11, 23)} UTC`;
    return value.type === 'utcInstant' ? `${iso.slice(0, 10)} ${time}` : time;
  }
</script>

<section aria-label="Debug panel">
  <dl>
    <dt>Zoom</dt>
    <dd>{mapState.zoom.toFixed(2)}</dd>
    <dt>Center</dt>
    <dd>{mapState.center.lat.toFixed(5)}, {mapState.center.lng.toFixed(5)}</dd>
    <dt>Position</dt>
    <dd class={{ stale: gps?.stale }}>
      {#if gps}
        {gps.position.latitudeDegrees.toFixed(5)},
        {gps.position.longitudeDegrees.toFixed(5)}
      {:else}
        –
      {/if}
    </dd>
    <dt>GPS fix time</dt>
    <dd class={{ stale: gps?.stale }}>{fixTime}</dd>
    <dt>GPS altitude</dt>
    <dd class={{ stale: gps?.stale }}>{altitude(gps?.altitudeMeters)}</dd>
    <dt>Pressure altitude</dt>
    <dd class={{ stale: pressureAltitude?.stale }}>{altitude(pressureAltitude?.meters)}</dd>
    <dt>Raw vertical speed</dt>
    <dd class={{ stale: derivedInstruments?.rawVerticalSpeed?.stale }}>
      {verticalSpeed(derivedInstruments?.rawVerticalSpeed?.metersPerSecond)}
    </dd>
    <dt>Vertical speed</dt>
    <dd class={{ stale: derivedInstruments?.verticalSpeed?.stale }}>
      {verticalSpeed(derivedInstruments?.verticalSpeed?.metersPerSecond)}
    </dd>
    <dt>Relative vario</dt>
    <dd class={{ stale: derivedInstruments?.relativeVario?.stale }}>
      {verticalSpeed(derivedInstruments?.relativeVario?.metersPerSecond)}
    </dd>
    <dt>Derived airspeed</dt>
    <dd class={{ stale: derivedInstruments?.airspeed?.stale }}>
      {speed(derivedInstruments?.airspeed?.metersPerSecond)}
    </dd>
    <dt>Heading</dt>
    <dd class={{ stale: derivedInstruments?.heading?.stale }}>{heading()}</dd>
    <dt>Terrain elevation</dt>
    <dd class={{ stale: instruments.terrainElevation?.stale }}>
      {altitude(instruments.terrainElevation?.meters)}
    </dd>
  </dl>
</section>

<style>
  section {
    position: absolute;
    top: calc(var(--space-2) + var(--safe-area-top));
    /* The panel ends before the Main Menu control. */
    right: calc(1.5rem + var(--target-flight) + var(--safe-area-right));
    left: calc(var(--space-2) + var(--safe-area-left));
    width: fit-content;
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-control);
    background: light-dark(rgb(255 255 255 / 80%), rgb(2 6 23 / 80%));
    color: var(--color-map-overlay-text);
    font: 500 0.8125rem / 1.3 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    /* Taps reach the map and the controls below the panel. */
    pointer-events: none;
  }

  dl {
    display: grid;
    grid-template-columns: auto auto;
    gap: 0 var(--space-2);
    margin: 0;
  }

  /* Long values wrap instead, so that the panel stays low on a small screen. */
  dt {
    font-weight: 700;
    white-space: nowrap;
  }

  @media (orientation: landscape) {
    dl {
      grid-template-columns: repeat(4, auto);
    }

    dt:nth-of-type(even) {
      margin-inline-start: var(--space-2);
    }
  }

  dd {
    margin: 0;
  }

  dd.stale {
    color: var(--color-value-stale);
  }
</style>
