<!--
@component
The altitudes of the complete flight. The played part has the color of the replay.

The drawing continues to the sides of the card, beyond the start and the end of the flight.
-->

<script lang="ts">
  import type { ReplayProfile } from '#lib/client/index.js';

  import { altitudeAt } from './altitude-profile';

  type Props = {
    profile: ReplayProfile;
    /** The replay clock in Unix milliseconds. */
    clock: number;
    /** The space between each side of the graph and the ends of the flight, in CSS pixels. */
    inset: number;
    /** Whether the graph has times below its line. */
    showTimes: boolean;
  };

  let { profile, clock, inset, showTimes }: Props = $props();

  /** The steps between two times below the graph, in milliseconds. */
  const LABEL_STEPS = [1, 2, 5, 10, 15, 30, 60, 120, 180, 240, 360].map((it) => it * 60_000);
  const MIN_ALTITUDE_RANGE = 400;
  /** The space above the highest and below the lowest altitude, in CSS pixels. */
  const TOP = 8;
  const BOTTOM = 5;
  /** An altitude in meters below the visible area. */
  const FLOOR = -50_000;

  const uid = $props.id();

  let width = $state(0);
  let height = $state(0);
  let labelWidth = $state(0);
  let labelHeight = $state(0);

  /** The length of the flight in milliseconds. A file with only one fix has a length of 0. */
  const span = $derived(Math.max(profile.end - profile.start, 1));
  const altitudes = $derived(profile.points.map(({ altitudeMeters }) => altitudeMeters));
  const low = $derived(altitudes.length > 0 ? Math.min(...altitudes) : 0);
  const range = $derived(Math.max(Math.max(...altitudes) - low, MIN_ALTITUDE_RANGE));
  const scale = $derived(Math.max(0, width - 2 * inset) / span);
  const verticalScale = $derived(Math.max(0, height - TOP - BOTTOM) / range);

  /** The altitudes as path coordinates, in seconds since the start and meters. */
  const line = $derived(
    profile.points.map((it) => `${seconds(it.unixMilliseconds)},${it.altitudeMeters}`).join('L'),
  );
  const area = $derived.by(() => {
    let [first] = profile.points;
    if (!first) return '';
    let margin = span / 1000;
    let { start, firstFix } = profile;
    let left = firstFix !== null && firstFix > start ? seconds(firstFix) : -margin;
    return `M${left},${FLOOR}V${first.altitudeMeters}L${line}H${2 * margin}V${FLOOR}Z`;
  });
  const transform = $derived(
    `translate(${x(profile.start)} ${y(0)}) scale(${scale * 1000} ${-verticalScale})`,
  );
  /** The right side of the time without a position, in CSS pixels. */
  const gap = $derived.by(() => {
    if (profile.firstFix === null) return width;
    return profile.firstFix > profile.start ? x(profile.firstFix) : 0;
  });

  const labels = $derived.by(() => {
    if (!showTimes || scale === 0 || labelWidth === 0) return [];
    let { start, end } = profile;
    let step =
      LABEL_STEPS.find((value) => value * scale >= 1.5 * labelWidth) ?? LABEL_STEPS.at(-1)!;
    let first = Math.ceil(start / step) * step;
    let count = Math.max(0, Math.floor((end - first) / step) + 1);
    return Array.from({ length: count }, (_, index) => first + index * step).filter(hasSpace);
  });

  function seconds(unixMilliseconds: number): number {
    return (unixMilliseconds - profile.start) / 1000;
  }

  function x(unixMilliseconds: number): number {
    return inset + (unixMilliseconds - profile.start) * scale;
  }

  function y(altitudeMeters: number): number {
    return height - BOTTOM - (altitudeMeters - low) * verticalScale;
  }

  /** A time needs space below the line of the graph and beside the mark. */
  function hasSpace(time: number): boolean {
    let left = x(time);
    let half = labelWidth / 2 + 4;
    if (left < half + 4 || left > width - half - 4 || Math.abs(x(clock) - left) < half) {
      return false;
    }
    let bottom = height - labelHeight - 3;
    let near = profile.points.filter((it) => Math.abs(x(it.unixMilliseconds) - left) <= half);
    return near.length > 0 && near.every(({ altitudeMeters }) => y(altitudeMeters) < bottom);
  }
</script>

<div class="graph" bind:clientWidth={width} bind:clientHeight={height}>
  <svg aria-hidden="true" {width} {height}>
    <clipPath id="{uid}-played">
      <rect width={Math.max(0, x(clock))} {height} />
    </clipPath>
    {#if line && scale > 0}
      {#each ['ahead', 'played'] as part (part)}
        <g class={part} clip-path={part === 'played' ? `url(#${uid}-played)` : undefined}>
          <path class="area" d={area} {transform} />
          <path class="line" d="M{line}" {transform} />
        </g>
      {/each}
    {/if}
  </svg>
  {#if gap > 0}
    <div class="gap" style:width="{gap}px"></div>
  {/if}
  <span class="label sizer" bind:offsetWidth={labelWidth} bind:offsetHeight={labelHeight}>
    00:00
  </span>
  {#each labels as time (time)}
    <span
      aria-hidden="true"
      class="label"
      style:transform="translateX({x(time)}px) translateX(-50%)"
    >
      {new Date(time).toISOString().slice(11, 16)}
    </span>
  {/each}
  <div class="mark" style:transform="translateX({x(clock)}px)">
    <span style:transform="translateY({y(altitudeAt(profile, clock) ?? low)}px)"></span>
  </div>
</div>

<style>
  .graph {
    position: relative;
    height: 48px;
    overflow: hidden;
    border-radius: var(
      --graph-radius,
      calc(var(--radius-sheet) - 2px) calc(var(--radius-sheet) - 2px) 0 0
    );
  }

  svg {
    position: absolute;
    top: 0;
    left: 0;
  }

  .line {
    fill: none;
    stroke-width: 2;
    stroke-linejoin: round;
    vector-effect: non-scaling-stroke;
  }

  .ahead .area {
    fill: light-dark(var(--color-slate-200), var(--color-slate-700));
  }

  .ahead .line {
    stroke: light-dark(var(--color-slate-500), var(--color-slate-400));
  }

  .played .area {
    fill: light-dark(var(--color-violet-300), var(--color-violet-800));
  }

  .played .line {
    stroke: var(--accent-line);
  }

  .gap {
    position: absolute;
    bottom: 0;
    left: 0;
    height: 24px;
    background: repeating-linear-gradient(
      -45deg,
      var(--color-border-strong) 0 2px,
      transparent 2px 6px
    );
  }

  .label {
    position: absolute;
    bottom: 1px;
    left: 0;
    color: var(--color-map-overlay-text);
    font: 600 0.9375rem / 1.1 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    pointer-events: none;
  }

  .sizer {
    visibility: hidden;
  }

  .mark {
    position: absolute;
    top: 0;
    bottom: 0;
    left: -1.5px;
    width: 3px;
    background: var(--color-map-overlay-text);
    box-shadow:
      1.5px 0 var(--color-map-overlay-surface),
      -1.5px 0 var(--color-map-overlay-surface);
    pointer-events: none;
  }

  .mark span {
    position: absolute;
    top: -7px;
    left: -5.5px;
    box-sizing: border-box;
    width: 14px;
    height: 14px;
    border: 3px solid var(--color-map-overlay-text);
    border-radius: 50%;
    background: var(--color-map-overlay-surface);
  }
</style>
