<script lang="ts">
  import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { WaypointFeature } from '#lib/waypoints.js';
  import type { WaypointArrival } from './arrivals.svelte';

  import { resolve } from '$app/paths';

  import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
  import { m } from '#lib/paraglide/messages.js';
  import { convertAltitude, formatArrivalHeight, formatDistance } from '#lib/units.js';
  import WaypointSymbol from '#lib/WaypointSymbol.svelte';

  type Props = {
    waypoint: WaypointFeature;
    /** The ownship for the distance. `null` without a GPS position. */
    ownship: GpsInstruments | null;
    /** The arrival at a landable waypoint, or `undefined` without a value. */
    arrival: WaypointArrival | undefined;
    units: UnitSettings;
  };

  let { waypoint, ownship, arrival, units }: Props = $props();

  const properties = $derived(waypoint.properties);
  const elevationMeters = $derived(properties.terrainElevationMeters ?? properties.elevationMeters);
  const detail = $derived(
    [
      elevationMeters !== undefined &&
        `${convertAltitude(elevationMeters, units.altitude).toFixed(0)} ${units.altitude}`,
      properties.frequency && `${properties.frequency} MHz`,
      properties.notes || m.waypoint_type_value({ kind: properties.kind }),
    ]
      .filter(Boolean)
      .join(' · '),
  );
  const distance = $derived.by(() => {
    if (!ownship) return null;
    let [longitudeDegrees, latitudeDegrees] = waypoint.geometry.coordinates;
    let { distanceMeters } = calculateDistanceAndBearing(ownship.position, {
      latitudeDegrees,
      longitudeDegrees,
    });
    return `${formatDistance(distanceMeters, units.distance)} ${units.distance}`;
  });
  /** The color of the arrival height and the symbol: the arrival status, or grey when stale. */
  const tone = $derived(arrival && (arrival.stale ? 'stale' : arrival.status));
  /** The arrival height, rounded like the map label, with a sign. */
  const arrivalHeight = $derived(
    arrival && formatArrivalHeight(arrival.marginMeters, units.altitude),
  );
</script>

<a href={resolve('/waypoints/[id]', { id: String(properties.id) })} class={tone}>
  <span class="lead">
    <WaypointSymbol kind={properties.kind} runwayDirection={properties.runwayDirection} />
  </span>
  <span class="text">
    <span class="name">{properties.name}</span>
    <span class="detail">{detail}</span>
  </span>
  {#if arrival || distance}
    <span class="values">
      {#if arrival}
        <span class="value">
          {arrivalHeight}<small>{units.altitude}</small>
        </span>
      {/if}
      {#if distance}<span class="sub">{distance}</span>{/if}
    </span>
  {/if}
</a>

<style>
  a {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: var(--target-flight);
    padding: var(--space-2) var(--space-4);
    color: var(--color-text);
    text-decoration: none;
  }

  a:active {
    background: var(--color-control-surface-pressed);
  }

  a:focus-visible {
    outline-offset: -2px;
  }

  .lead {
    display: flex;
    flex: 0 0 2rem;
    justify-content: center;
    --waypoint-symbol-size: 1.5rem;
    --waypoint-symbol-color: var(--tone);
  }

  .text {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-width: 0;
  }

  .name,
  .detail {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name {
    font: var(--text-row-label);
  }

  .detail {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .values {
    display: flex;
    flex: 0 0 auto;
    flex-direction: column;
    align-items: flex-end;
    font-variant-numeric: tabular-nums;
  }

  .value {
    color: var(--tone);
    font: var(--text-value-sm);
  }

  .value small {
    margin-inline-start: 2px;
    color: var(--color-text-muted);
    font-size: 0.8125rem;
  }

  .reachable {
    --tone: var(--color-success-text);
  }

  .belowReserve {
    --tone: var(--color-caution-text);
  }

  .unreachable {
    --tone: var(--color-error-text);
  }

  .stale {
    --tone: var(--color-value-stale);
  }

  .sub {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    font-family: var(--font-numeric);
  }
</style>
