<script lang="ts">
  import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { resolve } from '$app/paths';

  import { calculateDistanceAndBearing } from '#lib/geographic-position.js';
  import { m } from '#lib/paraglide/messages.js';
  import { convertAltitude, convertDistance } from '#lib/units.js';
  import WaypointSymbol from '#lib/WaypointSymbol.svelte';

  type Props = {
    waypoint: WaypointFeature;
    /** The ownship for the distance. `null` without a GPS position. */
    ownship: GpsInstruments | null;
    units: UnitSettings;
  };

  let { waypoint, ownship, units }: Props = $props();

  const properties = $derived(waypoint.properties);
  const detail = $derived(
    [
      `${convertAltitude(properties.elevationMeters, units.altitude).toFixed(0)} ${units.altitude}`,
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
    return `${convertDistance(distanceMeters, units.distance).toFixed(1)} ${units.distance}`;
  });
</script>

<a href={resolve('/waypoints/[id]', { id: String(properties.id) })}>
  <span class="lead">
    <WaypointSymbol kind={properties.kind} runwayDirection={properties.runwayDirection} />
  </span>
  <span class="text">
    <span class="name">{properties.name}</span>
    <span class="detail">{detail}</span>
  </span>
  {#if distance}
    <span class="values">
      <span class="sub">{distance}</span>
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

  .sub {
    color: var(--color-text-muted);
    font: var(--text-row-detail);
    font-family: var(--font-numeric);
  }
</style>
