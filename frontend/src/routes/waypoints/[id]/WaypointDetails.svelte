<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { AltitudeUnit } from '#lib/units.js';
  import type { WaypointFeature } from '#lib/waypoints.js';

  import Button from '#lib/Button.svelte';
  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { convertAltitude } from '#lib/units.js';
  import WaypointImage from './WaypointImage.svelte';

  type Props = {
    waypoint: WaypointFeature;
    altitudeUnit: AltitudeUnit;
    /** Returns the URL of an image, scaled down to at most `size` pixels in width and height. */
    imageUrl: (waypointId: string, index: number, size: number) => string;
    onBack: () => void;
    pinAction?: Snippet<[WaypointFeature]>;
    onNavigate?: () => void;
    error?: boolean;
  };

  let {
    waypoint,
    altitudeUnit,
    imageUrl,
    onBack,
    onNavigate,
    pinAction,
    error = false,
  }: Props = $props();
  const properties = $derived(waypoint.properties);
  const elevationMeters = $derived(properties.terrainElevationMeters ?? properties.elevationMeters);

  /** The longer side of the screen in device pixels, so images stay sharp when the device rotates. */
  const imageSize = Math.ceil(Math.max(screen.width, screen.height) * devicePixelRatio);

  function elevationText(meters: number): string {
    return convertAltitude(meters, altitudeUnit).toFixed(0);
  }
</script>

{#snippet navigationAction()}<Button onclick={onNavigate}>{m.navigation_waypoint()}</Button>
  {@render pinAction?.(waypoint)}
{/snippet}

<ScreenScaffold
  title={properties.name}
  backLabel={m.waypoint_back()}
  {onBack}
  actions={onNavigate ? navigationAction : undefined}
>
  {#if error}<p role="alert">{m.navigation_failed()}</p>{/if}
  <p>{m.waypoint_type_value({ kind: properties.kind })}</p>
  <div class="operational">
    <Card>
      <dl class="values">
        <div>
          <dt>{m.terrain_elevation_label()}</dt>
          <dd>
            {#if elevationMeters === undefined}
              –
            {:else}
              {elevationText(elevationMeters)} <span>{altitudeUnit} MSL</span>
            {/if}
          </dd>
          {#if properties.terrainElevationMeters !== undefined}
            <dd class="elevation-source">
              {#if properties.elevationMeters === undefined}
                {m.waypoint_missing_elevation_from_terrain()}
              {:else}
                {m.waypoint_elevation_from_terrain({
                  elevation: `${elevationText(properties.elevationMeters)} ${altitudeUnit}`,
                })}
              {/if}
            </dd>
          {/if}
        </div>
        {#if properties.frequency}
          <div>
            <dt>{m.frequency_label()}</dt>
            <dd>{properties.frequency} <span>MHz</span></dd>
          </div>
        {/if}
      </dl>
    </Card>
    {#if properties.runwayDirection !== undefined || properties.runwayLengthMeters || properties.runwayWidthMeters}
      <Card>
        <dl class="values runway">
          {#if properties.runwayDirection !== undefined}
            <div>
              <dt>{m.waypoint_runway_direction()}</dt>
              <dd>{String(properties.runwayDirection).padStart(3, '0')}°</dd>
            </div>
          {/if}
          {#if properties.runwayLengthMeters}
            <div>
              <dt>{m.waypoint_runway_length()}</dt>
              <dd>{properties.runwayLengthMeters.toFixed(0)} <span>m</span></dd>
            </div>
          {/if}
          {#if properties.runwayWidthMeters}
            <div>
              <dt>{m.waypoint_runway_width()}</dt>
              <dd>{properties.runwayWidthMeters.toFixed(0)} <span>m</span></dd>
            </div>
          {/if}
        </dl>
      </Card>
    {/if}
  </div>
  <dl class="details">
    {#if properties.notes}
      <dt>{m.waypoint_notes()}</dt>
      <dd class="notes">{properties.notes}</dd>
    {/if}
    {#if properties.imageCount}
      <dt>{m.waypoint_images()}</dt>
      <dd class="images">
        {#each { length: properties.imageCount }, index (index)}
          <WaypointImage src={imageUrl(properties.id, index, imageSize)} number={index + 1} />
        {/each}
      </dd>
    {/if}
    <dt>{m.waypoint_coordinates()}</dt>
    <dd>
      {waypoint.geometry.coordinates[1].toFixed(5)}°, {waypoint.geometry.coordinates[0].toFixed(5)}°
    </dd>
    <dt>{m.waypoint_source()}</dt>
    <dd>{properties.sourceName}</dd>
  </dl>
</ScreenScaffold>

<style>
  p,
  dd {
    font: var(--text-body);
  }
  dl {
    margin: 0;
  }
  dt {
    color: var(--color-text-muted);
    font: var(--text-caption);
  }
  dd {
    margin: var(--space-1) 0 0;
    overflow-wrap: anywhere;
  }
  .operational {
    display: grid;
    gap: var(--space-3);
  }
  .values {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-4);
    padding: var(--space-4);
  }
  .values > div {
    display: flex;
    flex-direction: column;
  }
  .runway {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  .runway > div {
    justify-content: space-between;
  }
  .values dd {
    font: var(--text-value-sm);
    font-variant-numeric: tabular-nums;
  }
  .values dd span {
    color: var(--color-text-muted);
    font: var(--text-caption);
  }
  .values .elevation-source {
    color: var(--color-text-muted);
    font: var(--text-caption);
  }
  .details dt {
    margin-block-start: var(--space-4);
  }
  .notes {
    white-space: pre-wrap;
  }
  .images {
    display: grid;
    gap: var(--space-3);
  }
</style>
