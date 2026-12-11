<script lang="ts">
  import type { PositionInspection } from '#lib/client/index.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { convertAltitude } from '#lib/units.js';
  import { fitRow } from './fit-row';
  import { formatArrivalHeight, formatInspectorDistance } from './format';

  type Props = {
    /** The distance in meters and the true bearing in degrees from the ownship, or `null` without a GPS position. */
    ownship: { distanceMeters: number; bearingDegrees: number } | null;
    /** The terrain and glide values at the position, or `undefined` before the first response. */
    inspection: PositionInspection | undefined;
    units: Pick<UnitSettings, 'distance' | 'altitude'>;
    /** Shows one 48-pixel row without labels, while the list is scrolled. */
    compact: boolean;
    onClose: () => void;
  };

  let { ownship, inspection, units, compact, onClose }: Props = $props();

  /** The highest required L/D that the header shows as a number. */
  const MAX_GLIDE_RATIO = 99;

  const elevation = $derived.by(() => {
    let meters = inspection?.terrainElevationMeters;
    return meters == null ? null : convertAltitude(meters, units.altitude).toFixed(0);
  });
  const glide = $derived(inspection?.glide ?? null);
  /** The color of the arrival height: the arrival status, or grey when stale. */
  const arrivalTone = $derived(glide?.arrival && (glide.stale ? 'stale' : glide.arrival.status));
  /**
   * The required L/D in whole numbers. A glider cannot fly a ratio above the
   * limit, and at or below the reserve height no ratio reaches the position, so
   * both show the same text.
   */
  const glideRatio = $derived.by(() => {
    if (!glide) return null;
    let ratio = glide.requiredGlideRatio === null ? null : Math.round(glide.requiredGlideRatio);
    return ratio === null || ratio > MAX_GLIDE_RATIO ? `${MAX_GLIDE_RATIO}+` : String(ratio);
  });
</script>

{#snippet elevationValue()}
  <p class="primary">
    <span class="label">{m.inspector_elevation_label()}</span>
    {#if elevation === null}
      <span class="value missing">—</span>
    {:else}
      <span class="value">{elevation}<span class="unit">{units.altitude}</span></span>
    {/if}
  </p>
{/snippet}

<header class:compact>
  {#if ownship}
    <div class="values" {@attach fitRow}>
      <p class="primary">
        <span class="label">{m.distance_label()}</span>
        <span class="value">
          {formatInspectorDistance(ownship.distanceMeters, units.distance)}<span class="unit">
            {units.distance}
          </span>
        </span>
      </p>
      {@render elevationValue()}
      <p class="primary">
        <span class="label">{m.arrival_label()}</span>
        {#if glide?.arrival}
          <span class="value {arrivalTone}">
            {formatArrivalHeight(glide.arrival.marginMeters, units.altitude)}<span class="unit">
              {units.altitude}
            </span>
          </span>
        {:else}
          <span class="value missing">—</span>
        {/if}
      </p>
      <div class="secondary">
        <p>
          <span class="sr-only">{m.bearing_label()}</span>
          {ownship.bearingDegrees.toFixed(0)}°
        </p>
        <p>
          <span class="secondary-label">{m.required_glide_ratio_label()}</span>
          <span class:missing={!glideRatio} class:stale={glide?.stale}>{glideRatio ?? '—'}</span>
        </p>
      </div>
    </div>
  {:else}
    <div class="values">
      {#if elevation !== null}{@render elevationValue()}{/if}
      <p class="notice">{m.nearby_position_unavailable()}</p>
    </div>
  {/if}
  <IconButton icon="i-mdi-close" label={m.back_to_map()} variant="plain" onclick={onClose} />
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0 var(--space-2) var(--space-2) var(--space-4);
    transition: padding var(--duration-base) var(--ease-standard);
  }

  /* The close button sets the height of the compact header. */
  header.compact {
    padding-bottom: 0;
  }

  p {
    margin: 0;
  }

  .values {
    display: flex;
    flex: 1;
    align-items: flex-end;
    gap: var(--space-4);
    min-width: 0;
    overflow: hidden;
  }

  .primary {
    display: flex;
    flex-direction: column;
    white-space: nowrap;
    zoom: var(--fit-zoom, 1);
  }

  /* `fitRow()` sets these classes, so the compiler cannot see them. */
  .values:global(.without-secondary) .secondary {
    display: none;
  }

  .values:global(.fitting) * {
    transition: none;
  }

  .label {
    max-height: 1.2em;
    overflow: hidden;
    color: var(--color-text-muted);
    font: 700 0.6875rem / 1.2 var(--font-ui);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    transition:
      max-height var(--duration-base) var(--ease-standard),
      opacity var(--duration-base) var(--ease-standard);
  }

  .compact .label {
    max-height: 0;
    opacity: 0;
  }

  .value {
    font: var(--text-value-md);
    font-variant-numeric: tabular-nums;
    transition: font-size var(--duration-base) var(--ease-standard);
  }

  .compact .value {
    font-size: 1.5rem;
  }

  .unit {
    margin-inline-start: 3px;
    color: var(--color-text-muted);
    font-size: 0.5em;
    font-weight: 600;
  }

  .secondary {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    margin-inline-start: auto;
    padding-bottom: 2px;
    font: 600 0.9375rem / 1.25 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    transition: font-size var(--duration-base) var(--ease-standard);
  }

  .compact .secondary {
    font-size: 0.8125rem;
  }

  .secondary-label {
    margin-inline-end: 3px;
    color: var(--color-text-muted);
    font: 700 0.6875rem / 1 var(--font-ui);
    letter-spacing: 0.08em;
  }

  .missing {
    color: var(--color-text-muted);
  }

  .reachable {
    color: var(--color-success-text);
  }

  .belowReserve {
    color: var(--color-caution-text);
  }

  .unreachable {
    color: var(--color-error-text);
  }

  .stale {
    color: var(--color-value-stale);
  }

  .notice {
    flex: 1;
    align-self: center;
    min-width: 0;
    color: var(--color-text-muted);
    font: var(--text-caption);
    text-align: center;
  }
</style>
