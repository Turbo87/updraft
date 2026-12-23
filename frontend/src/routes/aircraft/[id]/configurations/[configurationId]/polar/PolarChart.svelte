<script lang="ts">
  import type { PolarEvaluation } from '#lib/protocol/generated/PolarEvaluation.js';
  import type { PolarPoint } from '#lib/protocol/generated/PolarPoint.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { m } from '#lib/paraglide/messages.js';
  import { sinkQuantity, speedQuantity } from '#lib/quantity.js';

  type Curve = {
    /** The coefficients of the sink rate in m/s, or `null` if the points have no curve. */
    coefficients: PolarEvaluation['coefficients'] | null;
    label: string;
  };

  type Props = {
    /** The polar in the fields, or `null` while a value is missing. */
    curve: Curve | null;
    /** Shows the curve and the points in red. */
    unusable: boolean;
    points: readonly PolarPoint[];
    /** Draws as a dashed line for comparison. */
    reference: Curve | null;
    units: UnitSettings;
  };

  let { curve, unusable, points, reference, units }: Props = $props();

  const HEIGHT = 170;
  const MARGIN = { left: 36, right: 12, top: 10, bottom: 24 };
  const SPEED_TICK_STEPS = { 'km/h': 40, kt: 20, mph: 20 };
  const SINK_TICK_STEPS = { 'm/s': 1, kt: 2, 'ft/min': 200 };

  let width = $state(320);

  let speedUnit = $derived(speedQuantity(units.speed));
  let sinkUnit = $derived(sinkQuantity(units.verticalSpeed));
  let speeds = $derived(points.map(({ speedMetersPerSecond }) => speedMetersPerSecond));
  /** 60 to 240 km/h and 4 m/s cover most gliders. Other points extend the chart. */
  let slowest = $derived(Math.min(60 / 3.6, ...speeds));
  let fastest = $derived(Math.max(240 / 3.6, ...speeds));
  let deepest = $derived(
    Math.max(4, ...points.map(({ sinkMetersPerSecond }) => sinkMetersPerSecond)),
  );
  let speedTicks = $derived(
    ticks(slowest * speedUnit.factor, fastest * speedUnit.factor, SPEED_TICK_STEPS[units.speed]),
  );
  let sinkTicks = $derived(
    ticks(0, deepest * sinkUnit.factor, SINK_TICK_STEPS[units.verticalSpeed]),
  );

  function ticks(from: number, to: number, minStep: number): number[] {
    let step = minStep;
    while ((to - from) / step > 6) step *= 2;
    // The tolerance keeps a tick at the end in spite of rounding errors.
    let first = Math.ceil(from / step - 1e-9);
    let last = Math.floor(to / step + 1e-9);
    return Array.from({ length: last - first + 1 }, (_, index) => (first + index) * step);
  }

  function x(speed: number): number {
    let share = (speed - slowest) / (fastest - slowest);
    return MARGIN.left + share * (width - MARGIN.left - MARGIN.right);
  }

  function y(sink: number): number {
    return MARGIN.top + (sink / deepest) * (HEIGHT - MARGIN.top - MARGIN.bottom);
  }

  function path({ coefficients }: Curve): string {
    if (!coefficients) return '';
    let [a, b, c] = coefficients;
    // Below this speed, the quadratic curve no longer describes a glider.
    let start = Math.max(slowest, Math.min(...speeds, fastest) * 0.8);
    let commands = '';
    let visible = false;
    for (let step = 0; step <= 100; step++) {
      let speed = start + ((fastest - start) * step) / 100;
      let sink = (a * speed + b) * speed + c;
      // An unusable curve can leave the chart and come back.
      let command = visible ? 'L' : 'M';
      visible = sink >= 0 && sink <= deepest;
      if (visible) commands += `${command}${x(speed).toFixed(1)},${y(sink).toFixed(1)}`;
    }
    return commands;
  }
</script>

<div class={{ unusable }} bind:clientWidth={width}>
  <svg {width} height={HEIGHT} role="img" aria-label={m.polar_chart_label()}>
    {#each sinkTicks as tick (tick)}
      {let position = $derived(y(tick / sinkUnit.factor))}
      <line x1={MARGIN.left} x2={width - MARGIN.right} y1={position} y2={position} />
      <text x={MARGIN.left - 6} y={position + 5} text-anchor="end">{tick ? `−${tick}` : 0}</text>
    {/each}
    {#each speedTicks as tick (tick)}
      <text x={x(tick / speedUnit.factor)} y={HEIGHT - 5} text-anchor="middle">{tick}</text>
    {/each}
    {#if reference}<path class="reference" d={path(reference)} />{/if}
    {#if curve}<path class="curve" d={path(curve)} />{/if}
    {#each points as { speedMetersPerSecond, sinkMetersPerSecond }, index (index)}
      <circle cx={x(speedMetersPerSecond)} cy={y(sinkMetersPerSecond)} r="5" />
    {/each}
  </svg>
  <ul>
    {#if curve}
      <li>
        <svg width="28" height="12" aria-hidden="true"><path class="curve" d="M2,6H26" /></svg>
        {curve.label}
      </li>
    {/if}
    {#if reference}
      <li>
        <svg width="28" height="12" aria-hidden="true"><path class="reference" d="M2,6H26" /></svg>
        {reference.label}
      </li>
    {/if}
  </ul>
</div>

<style>
  div {
    min-width: 0;
    overflow: hidden;
  }

  svg {
    display: block;
    flex: 0 0 auto;
  }

  text {
    fill: var(--color-text-muted);
    font: 500 0.875rem var(--font-numeric);
  }

  line {
    stroke: var(--color-separator);
  }

  path {
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .curve {
    stroke: var(--color-action-primary-surface);
    stroke-width: 3;
  }

  .unusable .curve,
  .unusable circle {
    stroke: var(--color-action-destructive-surface);
  }

  .reference {
    stroke: var(--color-text-muted);
    stroke-dasharray: 5 5;
    stroke-width: 2;
  }

  circle {
    fill: var(--color-card-surface);
    stroke: var(--color-action-primary-surface);
    stroke-width: 3;
  }

  ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-5);
    margin: var(--space-2) 0 0;
    padding: 0;
    list-style: none;
    font: var(--text-row-detail);
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
