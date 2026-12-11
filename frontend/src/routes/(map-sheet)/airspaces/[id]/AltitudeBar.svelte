<!--
@component
Draws an airspace, the ownship altitude, and the ground on a vertical scale.

The bar is hidden from screen readers, because the relation box and the limits
give the same information as text.
-->

<script lang="ts">
  import type { AltitudeInstrument } from '#lib/protocol/generated/AltitudeInstrument.js';
  import type { RelativeLimits } from './airspace-relation';

  type Props = {
    limits: RelativeLimits;
    /** The height of the ownship above the terrain, which places the ground. */
    altitudeAgl: AltitudeInstrument | null;
    /** The outline color of the airspace on the map. */
    outlineColor: string;
    /** The fill color of the airspace on the map. */
    fillColor: string;
  };

  let { limits, altitudeAgl, outlineColor, fillColor }: Props = $props();

  /** The bar shows the ground if it is less than this height below the lower limit. */
  const GROUND_NEAR_METERS = 600;
  /** The height of an unlimited airspace on the scale. */
  const OPEN_TOP_METERS = 1_000;

  /**
   * The positions in percent of the bar height from the bottom, or `null` if
   * the bar cannot place a limit or the ground. `ground` is `null` if the ground
   * is not near.
   */
  const positions = $derived.by(() => {
    let { lower, upper } = limits;
    if (!lower || !upper) return null;

    // All heights are relative to the ownship, which is at 0.
    let groundHeight = altitudeAgl && -altitudeAgl.meters;
    let bottom = lower.meters === -Infinity ? groundHeight : lower.meters;
    if (bottom === null) return null;

    let top = upper.meters === Infinity ? Math.max(bottom, 0) + OPEN_TOP_METERS : upper.meters;
    let ground =
      groundHeight !== null && bottom - groundHeight < GROUND_NEAR_METERS ? groundHeight : null;

    let heights = [bottom, top, 0, ...(ground === null ? [] : [ground])];
    let lowest = Math.min(...heights);
    let span = Math.max(...heights) - lowest;
    let margin = span * 0.15;
    let position = (height: number) => ((height - lowest + margin) / (span + 2 * margin)) * 100;

    return {
      bottom: position(bottom),
      top: upper.meters === Infinity ? 100 : position(top),
      openTop: upper.meters === Infinity,
      ownship: position(0),
      ground: ground === null ? null : position(ground),
      stale: lower.stale || upper.stale || (ground !== null && altitudeAgl!.stale),
    };
  });
</script>

<div class="bar" aria-hidden="true">
  {#if positions}
    {#if positions.ground !== null}
      <span class="ground" style:height="{positions.ground}%"></span>
    {/if}
    <span
      class={['band', { 'open-top': positions.openTop }]}
      style:bottom="{positions.bottom}%"
      style:top="{100 - positions.top}%"
      style:--outline-color={outlineColor}
      style:--fill-color={fillColor}
    ></span>
    <span class={['ownship', { stale: positions.stale }]} style:bottom="{positions.ownship}%"
    ></span>
  {:else}
    <span class="unavailable">–</span>
  {/if}
</div>

<style>
  .bar {
    position: relative;
    display: grid;
    flex: none;
    place-items: center;
    width: 2.25rem;
    min-height: 4.5rem;
    overflow: hidden;
    border-radius: 6px;
    background: var(--color-control-surface-raised);
  }

  .unavailable {
    color: var(--color-text-muted);
    font: var(--text-value-sm);
  }

  .ground {
    position: absolute;
    inset: auto 0 0;
    border-top: 2px solid light-dark(var(--color-stone-600), var(--color-stone-400));
    background: light-dark(var(--color-stone-300), var(--color-stone-600));
  }

  /* The map colors are too dark for the dark theme. */
  .band {
    --outline: light-dark(
      var(--outline-color),
      color-mix(in srgb, var(--outline-color) 55%, var(--color-white))
    );
    --fill: light-dark(
      var(--fill-color),
      color-mix(in srgb, var(--fill-color) 55%, var(--color-white))
    );

    position: absolute;
    inset-inline: 0.625rem 0.25rem;
    min-height: 4px;
    border: 2px solid var(--outline);
    border-radius: 3px;
    background: color-mix(in srgb, var(--fill) 30%, transparent);
  }

  .band.open-top {
    border-top: none;
    border-top-left-radius: 0;
    border-top-right-radius: 0;
  }

  /* A line across the bar with a triangle that points at it. */
  .ownship {
    position: absolute;
    inset-inline: 0;
    border-top: 2px solid currentcolor;
    color: var(--color-value-text);
    transform: translateY(50%);
  }

  .ownship::before {
    position: absolute;
    top: -7px;
    left: 0;
    border-block: 6px solid transparent;
    border-inline-start: 8px solid currentcolor;
    content: '';
  }

  .ownship.stale {
    color: var(--color-value-stale);
  }
</style>
