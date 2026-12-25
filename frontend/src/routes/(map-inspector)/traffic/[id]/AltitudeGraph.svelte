<!--
@component
The altitude of a traffic target in the last 2, 5, or 10 minutes.

The line has the climb colors of the map labels. A time without reception and a change of the
altitude source are a dotted line without an area below it. The altitudes are on the right. The thin
line is the altitude of the ownship, while it does not make the line of the target too flat.

A label below the line shows the average climb and the gain of each climb, and the loss of each glide.
Without enough space, a climb has no gain, and then no label.

The graph is as wide as its container and has the height `--altitude-graph-height`.
-->

<script lang="ts">
  import type { AltitudeSample, TrafficAltitudeSample } from '#lib/map/traffic-trail.js';
  import type { AltitudeUnit, VerticalSpeedUnit } from '#lib/units.js';
  import type { AltitudeChange } from './altitude-changes';
  import type { ClimbSample } from './altitude-graph';
  import type { Point } from './change-labels';

  import { formatAge } from '#lib/age.js';
  import { MAX_LINE_MILLISECONDS } from '#lib/map/traffic-trail.js';
  import { trafficClimbColor } from '#lib/map/traffic.js';
  import { m } from '#lib/paraglide/messages.js';
  import { formatClimb } from '#lib/quantity.js';
  import { convertAltitude, formatAltitude } from '#lib/units.js';
  import { altitudeChanges } from './altitude-changes';
  import { graphWindow, splitAtGaps, withClimb } from './altitude-graph';
  import { AltitudeScale } from './altitude-scale';
  import { ChangeLabels } from './change-labels';

  type Props = {
    /** The altitudes of the target with the oldest first. There must be at least one. */
    altitudes: readonly TrafficAltitudeSample[];
    /** The altitudes of the ownship with the oldest first. */
    ownship: readonly AltitudeSample[];
    /** The time at the right edge on the clock of the altitudes. */
    end: number;
    /** The time since the last contact, or `null` while the right edge is the current time. */
    lostSeconds: number | null;
    /** Whether the line shows climb and sink with colors. */
    colored: boolean;
    /** Whether the last altitude is not current. */
    stale: boolean;
    altitudeUnit: AltitudeUnit;
    verticalSpeedUnit: VerticalSpeedUnit;
  };

  let {
    altitudes,
    ownship,
    end,
    lostSeconds,
    colored,
    stale,
    altitudeUnit,
    verticalSpeedUnit,
  }: Props = $props();

  const uid = $props.id();
  const altitudeScale = new AltitudeScale();
  const changeLabels = new ChangeLabels();

  let width = $state(0);
  let height = $state(0);
  /** The space that each label in the column on the right needs, in CSS pixels. */
  let labelHeight = $state(0);
  /** The size of the label of a climb with its gain, in CSS pixels. */
  let changeLabelWidth = $state(0);
  let changeLabelHeight = $state(0);

  const span = $derived(graphWindow(end - altitudes[0]!.milliseconds));
  const parts = $derived(splitAtGaps(altitudes).map(withClimb));
  const last = $derived(parts.at(-1)!.at(-1)!);
  const visibleOwnship = $derived(
    ownship.filter(({ milliseconds }) => milliseconds >= end - span && milliseconds <= end),
  );
  const scale = $derived(
    altitudeScale.update(
      altitudes.map(({ altitudeMeters }) => altitudeMeters),
      visibleOwnship.map(({ altitudeMeters }) => altitudeMeters),
      convertAltitude(1, altitudeUnit),
    ),
  );
  const ownshipParts = $derived(scale.showsOwnship ? splitAtGaps(visibleOwnship) : []);

  function x(milliseconds: number): number {
    return (1 + (milliseconds - end) / span) * width;
  }

  function y(altitudeMeters: number): number {
    return ((scale.high - altitudeMeters) / (scale.high - scale.low)) * height;
  }

  function toPoint({ milliseconds, altitudeMeters }: AltitudeSample): Point {
    return { x: x(milliseconds), y: y(altitudeMeters) };
  }

  /** Returns the path of a line. A single altitude gives a line without a length, which is a dot. */
  function linePath(samples: AltitudeSample[]): string {
    let points = samples.map(
      ({ milliseconds, altitudeMeters }) =>
        `${x(milliseconds).toFixed(1)} ${y(altitudeMeters).toFixed(1)}`,
    );
    return `M${points[0]}L${points.join('L')}`;
  }

  function areaPath(samples: AltitudeSample[]): string {
    return `${linePath(samples)}V${height}H${x(samples[0]!.milliseconds).toFixed(1)}Z`;
  }

  /**
   * Returns the samples for the color stops of a part. A stop for each altitude would look the same,
   * but it makes a fast replay slow.
   */
  function colorStops(part: ClimbSample[]): ClimbSample[] {
    let previous = -Infinity;
    return part.filter((sample, index) => {
      let used = sample.milliseconds - previous >= span / 100 || index === part.length - 1;
      if (used) previous = sample.milliseconds;
      return used;
    });
  }

  function color({ climb }: ClimbSample): string {
    return trafficClimbColor(colored ? climb : 0);
  }

  const changes = $derived(altitudeChanges(altitudes));
  const placedChangeLabels = $derived.by(() => {
    if (!width || !changeLabelWidth) return [];
    return changeLabels.update(changes, {
      width,
      height,
      x,
      target: altitudes.map(toPoint),
      ownship: scale.showsOwnship ? visibleOwnship.map(toPoint) : [],
      labelWidth: changeLabelWidth,
      labelHeight: changeLabelHeight,
    });
  });

  function formatAverage({ from, to, meters }: AltitudeChange): string {
    return formatClimb((meters / (to - from)) * 1000, verticalSpeedUnit);
  }

  /** Formats the gain or loss in steps of 10. The last digit would be noise. */
  function formatChange({ meters }: AltitudeChange): string {
    let change = Math.round(convertAltitude(meters, altitudeUnit) / 10) * 10;
    return `${change} ${altitudeUnit}`.replace('-', '−');
  }

  /**
   * The vertical positions in the column on the right. The label of the ownship moves away from the
   * altitude of the target. A label of a line is hidden when it would touch one of them.
   */
  const labels = $derived.by(() => {
    let limit = (top: number) => Math.min(Math.max(top, labelHeight / 2), height - labelHeight / 2);
    let target = limit(y(last.altitudeMeters));
    let ownship = null;
    let lastOwnship = visibleOwnship.at(-1);
    let isCurrent = end - (lastOwnship?.milliseconds ?? -Infinity) <= MAX_LINE_MILLISECONDS;
    if (scale.showsOwnship && lastOwnship && isCurrent) {
      ownship = limit(y(lastOwnship.altitudeMeters));
      if (Math.abs(ownship - target) < labelHeight) {
        let below = ownship >= target;
        // Without space on its side, the label moves to the other side of the target.
        if (below && target + 1.5 * labelHeight > height) below = false;
        if (!below && target - 1.5 * labelHeight < 0) below = true;
        ownship = target + (below ? labelHeight : -labelHeight);
      }
    }
    let lines = scale.lines
      .map((altitude) => ({ altitude, top: y(altitude) }))
      .filter(({ top }) =>
        [target, ownship].every((it) => it === null || Math.abs(top - it) >= labelHeight),
      );
    return { target, ownship, lines };
  });

  type Times = { unit: 's' | 'min'; secondsPerUnit: number; values: number[] };
  /** The times below the graph, for each window in minutes. Only the first one shows the unit. */
  const TIMES: Record<number, Times> = {
    2: { unit: 's', secondsPerUnit: 1, values: [90, 60, 30] },
    5: { unit: 'min', secondsPerUnit: 60, values: [4, 3, 2, 1] },
    10: { unit: 'min', secondsPerUnit: 60, values: [8, 6, 4, 2] },
  };
  /** The minutes before the last contact. They leave space for the age at the right edge. */
  const LOST_MINUTES: Record<number, number[]> = { 2: [1], 5: [4, 3, 2], 10: [8, 6, 4] };

  const spanMinutes = $derived(span / 60_000);
  const times = $derived.by((): { milliseconds: number; text: string }[] => {
    if (lostSeconds === null) {
      let { unit, secondsPerUnit, values } = TIMES[spanMinutes]!;
      return values.map((value, index) => ({
        milliseconds: end - value * secondsPerUnit * 1000,
        text: index === 0 ? m.altitude_graph_ago({ age: `${value} ${unit}` }) : `${value}`,
      }));
    }
    // From 1 hour, the age at the right edge is in hours, and the minutes would not fit to it.
    if (lostSeconds >= 3600) return [];
    let lostMinutes = Math.floor(lostSeconds / 60);
    return LOST_MINUTES[spanMinutes]!.map((minutes) => ({
      milliseconds: end - minutes * 60_000,
      text: `${lostMinutes + minutes}`,
    }));
  });
</script>

<figure>
  <figcaption class="sr-only">
    {#if lostSeconds === null}
      {m.altitude_graph_caption({ minutes: spanMinutes })}
    {:else}
      {m.altitude_graph_caption_old({ minutes: spanMinutes })}
    {/if}
  </figcaption>
  <div class="plot" aria-hidden="true" bind:clientWidth={width} bind:clientHeight={height}>
    <svg {width} {height}>
      {#each scale.lines as altitude (altitude)}
        <line class="grid" x2={width} y1={y(altitude)} y2={y(altitude)} />
      {/each}
      {#each parts as part, index (part[0]!.milliseconds)}
        {let from = $derived(part[0]!.milliseconds)}
        {let to = $derived(part.at(-1)!.milliseconds)}
        <!-- A gradient without a width shows only its last color. -->
        <linearGradient
          id="{uid}-{index}"
          gradientUnits="userSpaceOnUse"
          x1={x(from)}
          x2={x(to) + 0.01}
        >
          {#each colorStops(part) as sample (sample.milliseconds)}
            <stop
              offset={(sample.milliseconds - from) / (to - from || 1)}
              stop-color={color(sample)}
            />
          {/each}
        </linearGradient>
        <path class="area" d={areaPath(part)} fill="url(#{uid}-{index})" />
      {/each}
      {#each ownshipParts as part (part[0]!.milliseconds)}
        <path class="ownship" d={linePath(part)} />
      {/each}
      {#each parts.slice(1) as part, index (part[0]!.milliseconds)}
        <path class="gap" d={linePath([parts[index]!.at(-1)!, part[0]!])} />
      {/each}
      {#each parts as part, index (part[0]!.milliseconds)}
        <path class="target" d={linePath(part)} stroke="url(#{uid}-{index})" />
        <path class="target light" d={linePath(part)} />
      {/each}
      <circle
        class={['end', { stale }]}
        cx={x(last.milliseconds)}
        cy={y(last.altitudeMeters)}
        r="5"
        fill={color(last)}
      />
      {#if !stale}
        <circle class="end light" cx={x(last.milliseconds)} cy={y(last.altitudeMeters)} r="5" />
      {/if}
    </svg>
    <!-- The longest text gives the size of all labels, so that a new digit does not move them. -->
    <p
      class="change measure"
      bind:clientWidth={changeLabelWidth}
      bind:clientHeight={changeLabelHeight}
    >
      <strong>+8.8</strong>
      −8880 {altitudeUnit}
    </p>
    {#each placedChangeLabels as { change, center, top, withGain } (change.from)}
      {let isClimb = $derived(change.meters > 0)}
      <p class="change" style:left="{x(center)}px" style:top="{top}px">
        {#if isClimb}
          <strong>{formatAverage(change)}</strong>
        {/if}
        {#if withGain || !isClimb}
          {formatChange(change)}
        {/if}
      </p>
    {/each}
  </div>
  <div class="altitudes" aria-hidden="true">
    <div class="sizer" bind:clientHeight={labelHeight}></div>
    {#each labels.lines as { altitude, top } (altitude)}
      <span style:top="{top}px">{formatAltitude(altitude, altitudeUnit)}</span>
    {/each}
    {#if labels.ownship !== null}
      <span class="you" style:top="{labels.ownship}px">{m.altitude_graph_ownship()}</span>
    {/if}
    <span class={['last', { stale }]} style:top="{labels.target}px">
      {formatAltitude(last.altitudeMeters, altitudeUnit)}<span class="unit">{altitudeUnit}</span>
    </span>
  </div>
  <div class="times" aria-hidden="true">
    {#each times as { milliseconds, text } (milliseconds)}
      <span style:left="{x(milliseconds)}px">{text}</span>
    {/each}
    <span class={{ lost: lostSeconds !== null }} style:left="{width}px">
      {lostSeconds === null
        ? m.altitude_graph_now()
        : m.altitude_graph_ago({ age: formatAge(lostSeconds) })}
    </span>
  </div>
</figure>

<style>
  figure {
    display: grid;
    grid-template: var(--altitude-graph-height, 9rem) 1.375rem / minmax(0, 1fr) 4.25rem;
    margin: 0;
    color: var(--color-text-muted);
    font: 500 0.8125rem / 1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  .plot,
  .altitudes,
  .times {
    position: relative;
  }

  .plot {
    border-bottom: 1px solid var(--color-border);
  }

  svg {
    display: block;
    overflow: visible;
  }

  .grid {
    stroke: var(--color-separator);
  }

  .area {
    fill-opacity: 0.16;
  }

  .target,
  .ownship,
  .gap {
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .target {
    stroke-width: 3.5;
  }

  /* The climb colors are too dark for the dark theme. */
  .target.light {
    stroke: light-dark(transparent, var(--color-white));
    stroke-opacity: 0.45;
  }

  .ownship {
    stroke: var(--color-text-faint);
    stroke-width: 1.5;
  }

  .gap {
    stroke: var(--color-text-faint);
    stroke-width: 2.5;
    stroke-dasharray: 0.1 6;
  }

  .end {
    stroke: var(--color-card-surface);
    stroke-width: 2;
  }

  .end.light {
    fill: light-dark(transparent, var(--color-white));
    fill-opacity: 0.45;
  }

  .end.stale {
    fill: var(--color-card-surface);
    stroke: var(--color-value-stale);
    stroke-width: 2.5;
  }

  .change {
    position: absolute;
    margin: 0;
    font-size: 0.875rem;
    font-weight: 600;
    line-height: 1.2;
    text-align: center;
    white-space: nowrap;
    transform: translateX(-50%);
  }

  .change strong {
    display: block;
    color: var(--color-value-text);
    font-size: 1.125rem;
    font-weight: 700;
    line-height: 1.15;
  }

  .measure {
    visibility: hidden;
  }

  .sizer {
    height: 1.125rem;
  }

  .altitudes > span {
    position: absolute;
    left: 0.625rem;
    white-space: nowrap;
    transform: translateY(-50%);
  }

  .you {
    font-weight: 600;
  }

  .last {
    color: var(--color-value-text);
    font-size: 1.0625rem;
    font-weight: 700;
  }

  .last.stale {
    color: var(--color-value-stale);
  }

  .unit {
    margin-inline-start: 0.125rem;
    font-size: 0.75rem;
    font-weight: 600;
  }

  .times span {
    position: absolute;
    top: 0.375rem;
    white-space: nowrap;
    transform: translateX(-50%);
  }

  /* A mark connects each time to its place in the graph. */
  .times span::before {
    position: absolute;
    bottom: calc(100% + 0.125rem);
    left: 50%;
    height: 0.25rem;
    border-left: 1px solid var(--color-border-strong);
    content: '';
  }

  .times .lost {
    color: var(--color-caution-text);
    font-weight: 700;
  }
</style>
