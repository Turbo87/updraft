<!--
@component
The altitudes of the flight, as the scrub bar. The played part has the color of the replay. The area
below the line has a deeper shade while the engine runs.

The drawing continues to the sides of the card, beyond the start and the end of the flight.
-->

<script lang="ts">
  import type { HTMLAttributes } from 'svelte/elements';
  import type { ReplayProfile } from '#lib/client/index.js';
  import type { TimeWindow } from './scrubber.svelte';

  import { cubicOut } from 'svelte/easing';
  import { prefersReducedMotion, Tween } from 'svelte/motion';

  import { altitudeAt } from './altitude-profile';

  /** The other attributes belong to the graph element. */
  type Props = HTMLAttributes<HTMLDivElement> & {
    profile: ReplayProfile;
    /** The replay clock in Unix milliseconds. */
    clock: number;
    /** The time at the finger or the target of a seek in Unix milliseconds, or `null`. */
    target: number | null;
    /** The visible part of the flight. A change is animated. */
    window: TimeWindow;
    /** The space between each side of the graph and the ends of the flight, in CSS pixels. */
    inset: number;
    /** Whether the graph shows the engine runs. */
    hasEngine: boolean;
    /** The IDs of the engine runs that the pilot removed. */
    removedEngineRuns: number[];
    /** Whether the graph has times below its line. */
    showTimes: boolean;
  };

  let {
    profile,
    clock,
    target,
    window,
    inset,
    hasEngine,
    removedEngineRuns,
    showTimes,
    ...attributes
  }: Props = $props();

  /** The steps between two times below the graph, in milliseconds. */
  const LABEL_STEPS = [1, 2, 5, 10, 15, 30, 60, 120, 180, 240, 360].map((it) => it * 60_000);
  const MIN_ALTITUDE_RANGE = 400;
  /** The space above the highest and below the lowest altitude, in CSS pixels. */
  const TOP = 8;
  const BOTTOM = 5;
  /** The width that keeps a short engine run visible, in CSS pixels. */
  const MIN_RUN_WIDTH = 3;
  /** An altitude in meters below the visible area. */
  const FLOOR = -50_000;

  const uid = $props.id();

  let width = $state(0);
  let height = $state(0);
  let labelWidth = $state(0);
  let labelHeight = $state(0);

  /** The visible times, and the altitudes of the flight in them. */
  const view = $derived.by(() => {
    let { start, span } = window;
    let altitudes = profile.points
      .filter((it) => it.unixMilliseconds > start && it.unixMilliseconds < start + span)
      .map(({ altitudeMeters }) => altitudeMeters);
    for (let time of [start, start + span]) {
      let altitude = altitudeAt(profile, time);
      if (altitude !== null) altitudes.push(altitude);
    }
    let low = altitudes.length > 0 ? Math.min(...altitudes) : 0;
    return { start, span, low, range: Math.max(Math.max(...altitudes) - low, MIN_ALTITUDE_RANGE) };
  });
  const shown = Tween.of(() => view, {
    duration: () => (prefersReducedMotion.current ? 0 : 180),
    easing: cubicOut,
  });
  const scale = $derived(Math.max(0, width - 2 * inset) / shown.current.span);
  const verticalScale = $derived(Math.max(0, height - TOP - BOTTOM) / shown.current.range);

  /** The altitudes as path coordinates, in seconds since the start and meters. */
  const line = $derived(
    profile.points.map((it) => `${seconds(it.unixMilliseconds)},${it.altitudeMeters}`).join('L'),
  );
  const area = $derived.by(() => {
    let [first] = profile.points;
    if (!first) return '';
    let { start, end, firstFix } = profile;
    // A file with only one fix has a length of 0.
    let margin = Math.max(end - start, 1) / 1000;
    let left = firstFix !== null && firstFix > start ? seconds(firstFix) : -margin;
    return `M${left},${FLOOR}V${first.altitudeMeters}L${line}H${2 * margin}V${FLOOR}Z`;
  });
  const transform = $derived(
    `translate(${x(profile.start)} ${y(0)}) scale(${scale * 1000} ${-verticalScale})`,
  );
  const shownRuns = $derived(
    hasEngine ? profile.engineRuns.filter(({ id }) => !removedEngineRuns.includes(id)) : [],
  );
  const engineRuns = $derived(
    shownRuns.map(({ start, stop }) => {
      let width = Math.max((stop - start) * scale, MIN_RUN_WIDTH);
      return { start, x: (x(start) + x(stop) - width) / 2, width };
    }),
  );
  /** The right side of the time without a position, in CSS pixels. */
  const gap = $derived.by(() => {
    if (profile.firstFix === null) return width;
    return profile.firstFix > profile.start ? x(profile.firstFix) : 0;
  });

  const labels = $derived.by(() => {
    if (!showTimes || scale === 0 || labelWidth === 0) return [];
    let { start, span } = shown.current;
    let step =
      LABEL_STEPS.find((value) => value * scale >= 1.5 * labelWidth) ?? LABEL_STEPS.at(-1)!;
    let first = Math.ceil(start / step) * step;
    let count = Math.max(0, Math.floor((start + span - first) / step) + 1);
    return Array.from({ length: count }, (_, index) => first + index * step).filter(hasSpace);
  });

  function seconds(unixMilliseconds: number): number {
    return (unixMilliseconds - profile.start) / 1000;
  }

  function x(unixMilliseconds: number): number {
    return inset + (unixMilliseconds - shown.current.start) * scale;
  }

  function y(altitudeMeters: number): number {
    return height - BOTTOM - (altitudeMeters - shown.current.low) * verticalScale;
  }

  /** A time needs space below the line of the graph and beside the marks. */
  function hasSpace(time: number): boolean {
    let left = x(time);
    let half = labelWidth / 2 + 4;
    if (left < half + 4 || left > width - half - 4) return false;
    if ([clock, target].some((it) => it !== null && Math.abs(x(it) - left) < half)) return false;
    let bottom = height - labelHeight - 3;
    let near = profile.points.filter((it) => Math.abs(x(it.unixMilliseconds) - left) <= half);
    return near.length > 0 && near.every(({ altitudeMeters }) => y(altitudeMeters) < bottom);
  }
</script>

{#snippet mark(time: number, name: string)}
  <div class={['mark', name]} style:transform="translateX({x(time)}px)">
    <span style:transform="translateY({y(altitudeAt(profile, time) ?? shown.current.low)}px)"
    ></span>
  </div>
{/snippet}

<div {...attributes} class="graph" bind:clientWidth={width} bind:clientHeight={height}>
  <svg aria-hidden="true" {width} {height}>
    <clipPath id="{uid}-played">
      <rect width={Math.max(0, x(clock))} {height} />
    </clipPath>
    <clipPath id="{uid}-area"><path d={area} {transform} /></clipPath>
    {#if line && scale > 0}
      {#each ['ahead', 'played'] as part (part)}
        <g class={part} clip-path={part === 'played' ? `url(#${uid}-played)` : undefined}>
          <path class="area" d={area} {transform} />
          <g clip-path="url(#{uid}-area)">
            {#each engineRuns as run (run.start)}
              <rect class="engine" x={run.x} width={run.width} {height} />
            {/each}
          </g>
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
  {#if x(clock) >= 0 && x(clock) <= width}{@render mark(clock, 'playhead')}{/if}
  {#if target !== null}{@render mark(target, 'target')}{/if}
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
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
    cursor: pointer;
  }

  .graph:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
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

  .ahead .engine {
    fill: light-dark(var(--color-slate-400), var(--color-slate-500));
  }

  .played .area {
    fill: light-dark(var(--color-violet-300), var(--color-violet-800));
  }

  .played .engine {
    fill: var(--color-violet-500);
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

  .target {
    background: var(--accent-line);
  }

  .target span {
    top: -9px;
    left: -7.5px;
    width: 18px;
    height: 18px;
    border-color: var(--accent-line);
  }
</style>
