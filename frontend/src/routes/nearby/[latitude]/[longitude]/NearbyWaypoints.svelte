<script lang="ts">
  import type { AltitudeUnit } from '#lib/units.js';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import { resolve } from '$app/paths';

  import { m } from '#lib/paraglide/messages.js';
  import { convertAltitude } from '#lib/units.js';
  import WaypointSymbol from '#lib/WaypointSymbol.svelte';

  type Props = { altitudeUnit: AltitudeUnit; items: WaypointFeature[] };

  let { altitudeUnit, items }: Props = $props();
</script>

<ul>
  {#each items as feature (feature.properties.id)}
    <li>
      <a href={resolve('/waypoints/[id]', { id: String(feature.properties.id) })}>
        <WaypointSymbol
          kind={feature.properties.kind}
          runwayDirection={feature.properties.runwayDirection}
        />
        <span class="text">
          <span class="name">{feature.properties.name}</span>
          <span class="detail">
            {[
              `${convertAltitude(feature.properties.elevationMeters, altitudeUnit).toFixed(0)} ${altitudeUnit}`,
              feature.properties.frequency && `${feature.properties.frequency} MHz`,
              feature.properties.notes || m.waypoint_type_value({ kind: feature.properties.kind }),
            ]
              .filter(Boolean)
              .join(' · ')}
          </span>
        </span>
      </a>
    </li>
  {/each}
</ul>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li + li {
    border-block-start: 1px solid var(--color-separator);
  }
  a {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    --waypoint-symbol-size: 1.4rem;
    min-height: var(--target-flight);
    padding-block: var(--space-2);
    padding-inline: var(--space-4);
    color: var(--color-text);
    text-decoration: none;
  }
  a:focus-visible {
    outline-offset: -2px;
  }
  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  a:active {
    background: var(--color-control-surface-pressed);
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
</style>
