<script lang="ts">
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { VerticalRelation } from './airspace-relation';

  import { m } from '#lib/paraglide/messages.js';
  import { convertAltitude } from '#lib/units.js';
  import { formatInspectorDistance } from '../../nearby/[latitude]/[longitude]/format';

  type Props = {
    /** The distance to the airspace in meters. It is 0 inside and `null` if it is unknown. */
    horizontalDistance: number | null;
    /** `null` if the relation is unknown. */
    vertical: VerticalRelation | null;
    altitudeUnit: AltitudeUnit;
    distanceUnit: DistanceUnit;
  };

  let { horizontalDistance, vertical, altitudeUnit, distanceUnit }: Props = $props();

  const POSITION_LABELS = {
    above: m.airspace_relation_above,
    below: m.airspace_relation_below,
  };
</script>

{#snippet unavailable()}
  <dd class="value unavailable">
    <span aria-hidden="true">–</span>
    <span class="sr-only">{m.unavailable_value()}</span>
  </dd>
{/snippet}

<dl>
  <div>
    <dt>
      <span class="icon i-mdi-arrow-left-right" aria-hidden="true"></span>
      <span class="sr-only">{m.airspace_relation_horizontal()}</span>
    </dt>
    {#if horizontalDistance === null}
      {@render unavailable()}
    {:else if horizontalDistance === 0}
      <dd class="value inside">{m.airspace_relation_inside()}</dd>
    {:else}
      <dd class="value">
        {formatInspectorDistance(horizontalDistance, distanceUnit)}
        <span class="unit">{distanceUnit}</span>
      </dd>
    {/if}
  </div>
  <div>
    <dt>
      <span class="icon i-mdi-arrow-up-down" aria-hidden="true"></span>
      <span class="sr-only">{m.airspace_relation_vertical()}</span>
    </dt>
    {#if vertical === null}
      {@render unavailable()}
    {:else}
      <dd class={['value', { inside: vertical.position === 'inside', stale: vertical.stale }]}>
        {#if vertical.position === 'inside'}
          {m.airspace_relation_inside()}
        {:else}
          {Math.round(convertAltitude(vertical.meters, altitudeUnit))}
          <span class="unit">{altitudeUnit}</span>
          <span class="position">{POSITION_LABELS[vertical.position]()}</span>
        {/if}
        {#if vertical.stale}<span class="sr-only">{m.stale_value()}</span>{/if}
      </dd>
    {/if}
  </div>
</dl>

<style>
  dl {
    display: flex;
    flex: 1;
    flex-direction: column;
    justify-content: center;
    gap: var(--space-1);
    min-width: 0;
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-card);
    background: var(--color-control-surface-raised);
    color: var(--color-value-text);
  }

  div {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  dt {
    display: flex;
    flex: none;
  }

  .icon {
    width: 1.25rem;
    height: 1.25rem;
  }

  .value {
    margin: 0;
    font: var(--text-value-sm);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .unit {
    font-size: 0.65em;
    font-weight: 600;
  }

  .position {
    margin-inline-start: 0.1em;
    font-size: 0.75em;
    font-weight: 600;
  }

  /* The line height keeps the row as high as a row with a number. */
  .inside {
    font-size: 1.25rem;
    line-height: calc(1.5rem * 1.1);
  }

  .icon,
  .unit,
  .unavailable {
    color: var(--color-text-muted);
  }

  .stale,
  .stale .unit {
    color: var(--color-value-stale);
  }
</style>
