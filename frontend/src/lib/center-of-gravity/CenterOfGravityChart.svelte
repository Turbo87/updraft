<!--
@component
A chart of the total mass over the arm. It shows the limits, the caution zone, the
current center of gravity, and its path during a water dump. Lines lead from the current point to its values on both
axes.
-->

<script lang="ts">
  import type { CenterOfGravityDump } from '#lib/protocol/generated/CenterOfGravityDump.js';
  import type { CenterOfGravityLimits } from '#lib/protocol/generated/CenterOfGravityLimits.js';
  import type { CenterOfGravityPoint } from '#lib/protocol/generated/CenterOfGravityPoint.js';
  import type { CenterOfGravityRange } from '#lib/protocol/generated/CenterOfGravityRange.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { m } from '#lib/paraglide/messages.js';
  import { centerOfGravityQuantity, formatDisplayNumber, massQuantity } from '#lib/quantity.js';
  import { roundedArm } from './center-of-gravity.js';

  type Props = {
    limits: CenterOfGravityLimits;
    /**
     * The lowest and the highest mass in kilograms for limits that are valid for all masses. An
     * unknown mass is `null`.
     */
    masses: [number | null, number | null];
    current?: CenterOfGravityPoint;
    dump?: CenterOfGravityDump | null;
    /** Whether the current point is outside the limits. */
    outside?: boolean;
    units: UnitSettings;
  };

  let { limits, masses, current, dump = null, outside = false, units }: Props = $props();

  const HEIGHT = 216;
  const MARGIN = { left: 48, right: 24, top: 14, bottom: 32 };
  /** The size of the marks on the axes for the values of the current point. */
  const MARK = { width: 44, height: 22 };

  let width = $state(320);

  let massUnit = $derived(massQuantity(units.mass));
  let armUnit = $derived(centerOfGravityQuantity(units.centerOfGravity));
  let points = $derived([current, ...(dump?.path ?? []), dump?.end].filter((point) => !!point));

  /** The corners of the limits, from the lowest to the highest mass. */
  let corners = $derived.by(() => {
    let pointMasses = points.map(({ kilograms }) => kilograms);
    if (limits.type === 'byMass') {
      let [lowest] = limits.limits;
      let corners = limits.limits.map(({ mass, range }) => ({ mass, ...range }));
      // Below the lowest mass, its limits are still valid.
      let start = Math.min(lowest!.mass, ...pointMasses);
      return start < lowest!.mass ? [{ mass: start, ...lowest!.range }, ...corners] : corners;
    }
    let [lowest, highest] = masses;
    let to = highest ?? Math.max(500, ...pointMasses);
    let from = Math.min(lowest ?? to / 2, ...pointMasses);
    return [from, to].map((mass) => ({ mass, ...limits.range }));
  });

  let massAxis = $derived(
    axis([...corners, ...points].map((item) => ('mass' in item ? item.mass : item.kilograms))),
  );
  let armAxis = $derived(
    axis([
      ...corners.flatMap(({ forwardMeters, aftMeters }) => [forwardMeters, aftMeters]),
      ...points.map(({ armMeters }) => armMeters),
    ]),
  );
  let outline = $derived(area(({ forwardMeters }) => forwardMeters));
  let cautionOutline = $derived(
    corners.some(({ cautionMeters }) => cautionMeters !== null)
      ? area(({ cautionMeters, aftMeters }) => cautionMeters ?? aftMeters)
      : null,
  );

  /** Returns the corners of the area from a start at each mass to the aft limit. */
  function area(start: (range: CenterOfGravityRange) => number): string {
    let points = [
      ...corners.map((corner) => [start(corner), corner.mass] as const),
      ...corners.map(({ mass, aftMeters }) => [aftMeters, mass] as const).reverse(),
    ];
    return points.map(([arm, mass]) => `${x(arm)},${y(mass)}`).join(' ');
  }

  /** Adds some space at both ends, so that no point is at the edge of the chart. */
  function axis(values: number[]): { from: number; to: number } {
    let from = Math.min(...values);
    let to = Math.max(...values);
    let space = (to - from || 1) * 0.07;
    return { from: from - space, to: to + space };
  }

  /** Returns round numbers in the display unit with their values in SI units. */
  function ticks(
    { from, to }: { from: number; to: number },
    factor: number,
    count: number,
  ): { value: number; text: string }[] {
    let smallest = ((to - from) * factor) / count;
    let power = 10 ** Math.floor(Math.log10(smallest));
    let step = [1, 2, 5, 10].map((size) => size * power).find((step) => step >= smallest)!;
    let first = Math.ceil((from * factor) / step);
    let last = Math.floor((to * factor) / step);
    return Array.from({ length: last - first + 1 }, (_, index) => {
      let number = (first + index) * step;
      return { value: number / factor, text: formatDisplayNumber(number, { min: 0, max: 1 }) };
    });
  }

  function x(arm: number): number {
    let share = (arm - armAxis.from) / (armAxis.to - armAxis.from);
    return MARGIN.left + share * (width - MARGIN.left - MARGIN.right);
  }

  function y(mass: number): number {
    let share = (mass - massAxis.from) / (massAxis.to - massAxis.from);
    return HEIGHT - MARGIN.bottom - share * (HEIGHT - MARGIN.top - MARGIN.bottom);
  }

  function isOutside({ armMeters, range }: CenterOfGravityPoint): boolean {
    return armMeters < range.forwardMeters || armMeters > range.aftMeters;
  }

  /** A label below the mark of the current value is not readable. */
  function isBesideMark(position: number, mark: number | null, distance: number): boolean {
    return mark === null || Math.abs(position - mark) >= distance;
  }

  let markX = $derived(current ? x(current.armMeters) : null);
  let markY = $derived(current ? y(current.kilograms) : null);
</script>

<div bind:clientWidth={width}>
  <svg {width} height={HEIGHT} role="img" aria-label={m.center_of_gravity_chart_label()}>
    {#each ticks(massAxis, massUnit.factor, 5) as { value, text } (text)}
      {@const position = y(value)}
      <line class="grid" x1={MARGIN.left} x2={width - MARGIN.right} y1={position} y2={position} />
      {#if isBesideMark(position, markY, MARK.height)}
        <text x={MARGIN.left - 6} y={position + 5} text-anchor="end">{text}</text>
      {/if}
    {/each}
    {#each ticks(armAxis, armUnit.factor, width / 70) as { value, text } (text)}
      {@const position = x(value)}
      <line class="grid" x1={position} x2={position} y1={MARGIN.top} y2={HEIGHT - MARGIN.bottom} />
      {#if isBesideMark(position, markX, MARK.width)}
        <text x={position} y={HEIGHT - 10} text-anchor="middle">{text}</text>
      {/if}
    {/each}
    <polygon points={outline} />
    {#if cautionOutline}<polygon class="caution" points={cautionOutline} />{/if}
    {#if current && markX !== null && markY !== null}
      {@const bottom = HEIGHT - MARGIN.bottom}
      <g class={['current', { outside }]}>
        <path class="lines" d="M{MARGIN.left},{markY}H{markX}V{bottom}" />
        <rect
          x={MARGIN.left - MARK.width - 2}
          y={markY - MARK.height / 2}
          width={MARK.width}
          height={MARK.height}
          rx="4"
        />
        <text x={MARGIN.left - MARK.width / 2 - 2} y={markY + 5} text-anchor="middle">
          {formatDisplayNumber(current.kilograms * massUnit.factor, { min: 0, max: 0 })}
        </text>
        <rect
          x={markX - MARK.width / 2}
          y={bottom + 5}
          width={MARK.width}
          height={MARK.height}
          rx="4"
        />
        <text x={markX} y={bottom + 21} text-anchor="middle">
          {roundedArm(current.armMeters, units.centerOfGravity)}
        </text>
        {#if dump}
          <polyline
            points={dump.path
              .map(({ armMeters, kilograms }) => `${x(armMeters)},${y(kilograms)}`)
              .join(' ')}
          />
          <circle
            class={['end', { outside: isOutside(dump.end) }]}
            cx={x(dump.end.armMeters)}
            cy={y(dump.end.kilograms)}
            r="6"
          />
        {/if}
        <circle class="point" cx={markX} cy={markY} r="8" />
      </g>
    {/if}
  </svg>
</div>

<style>
  div {
    --mark: var(--color-text);
    min-width: 0;
    overflow: hidden;
  }

  svg {
    display: block;
  }

  text {
    fill: var(--color-text-muted);
    font: 500 0.875rem var(--font-numeric);
  }

  .grid {
    stroke: var(--color-separator);
  }

  polygon {
    fill: light-dark(var(--color-emerald-100), var(--color-emerald-950));
    fill-opacity: 0.7;
    stroke: light-dark(var(--color-emerald-700), var(--color-emerald-400));
    stroke-linejoin: round;
    stroke-width: 2;
  }

  polygon.caution {
    fill: light-dark(var(--color-yellow-100), var(--color-yellow-950));
    stroke: light-dark(var(--color-yellow-500), var(--color-yellow-400));
  }

  .outside {
    --mark: light-dark(var(--color-red-700), var(--color-red-400));
  }

  .lines {
    fill: none;
    stroke: var(--mark);
    stroke-dasharray: 3 4;
    stroke-width: 1.5;
  }

  rect,
  .point {
    fill: var(--mark);
  }

  .current text {
    fill: var(--color-card-surface);
    font-weight: 700;
  }

  .point {
    stroke: var(--color-card-surface);
    stroke-width: 2;
  }

  polyline {
    fill: none;
    stroke: light-dark(var(--color-sky-600), var(--color-sky-400));
    stroke-linejoin: round;
    stroke-width: 2;
  }

  .end {
    fill: var(--color-card-surface);
    stroke: light-dark(var(--color-sky-600), var(--color-sky-400));
    stroke-width: 3;
  }

  .end.outside {
    stroke: var(--mark);
  }
</style>
