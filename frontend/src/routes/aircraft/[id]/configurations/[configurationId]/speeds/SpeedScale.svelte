<script lang="ts">
  import type { AircraftSpeeds } from '#lib/protocol/generated/AircraftSpeeds.js';
  import type { SpeedUnit } from '#lib/units.js';

  import { m } from '#lib/paraglide/messages.js';
  import { convertSpeed } from '#lib/units.js';

  type Props = { speeds: AircraftSpeeds; unit: SpeedUnit };

  let { speeds, unit }: Props = $props();

  const HEIGHT = 80;
  const BAR = { y: 30, height: 14 };
  /** The space for half of the text at each end. */
  const MARGIN = 24;

  let width = $state(320);

  let stall = $derived(convert(speeds.stallSpeed?.speedMetersPerSecond));
  let approach = $derived(convert(speeds.minApproach));
  let vra = $derived(convert(speeds.vra));
  let vne = $derived(convert(speeds.vne?.speedMetersPerSecond));
  let marked = $derived([stall, approach, vra, vne].filter((speed) => speed !== null));

  let from = $derived(Math.floor((Math.min(...marked) - 10) / 10) * 10);
  let to = $derived(Math.max(...marked));
  let ticks = $derived.by(() => {
    let step = [10, 20, 50, 100].find((step) => (to - from) / step <= 6) ?? 200;
    let first = Math.ceil(from / step);
    let last = Math.floor(to / step);
    return Array.from({ length: last - first + 1 }, (_, index) => (first + index) * step);
  });

  function convert(metersPerSecond: number | null | undefined): number | null {
    return metersPerSecond == null ? null : convertSpeed(metersPerSecond, unit);
  }

  function x(speed: number): number {
    return MARGIN + ((speed - from) / (to - from)) * (width - 2 * MARGIN);
  }
</script>

{#snippet arc(color: string, start: number | null, end: number | null)}
  {#if start !== null && end !== null && end > start}
    <rect class={color} x={x(start)} width={x(end) - x(start)} y={BAR.y} height={BAR.height} />
  {/if}
{/snippet}

<!-- The markings of the airspeed indicator on a straight scale. Each one shows a stored speed. -->
{#if new Set(marked).size > 1}
  <div bind:clientWidth={width}>
    <svg {width} height={HEIGHT} role="img" aria-label={m.speed_scale_label()}>
      <rect class="base" x={MARGIN} width={x(to) - MARGIN} y={BAR.y} height={BAR.height} />
      {@render arc('green', stall, vra)}
      {@render arc('yellow', vra, vne)}
      {#if approach !== null}
        <path class="triangle" d={`M${x(approach)} ${BAR.y - 2}l-8 -14h16z`} />
      {/if}
      {#if vne !== null}
        <rect class="red" x={x(vne) - 2.5} width="5" y={BAR.y - 10} height={BAR.height + 20} />
        <text x={x(vne)} y="14">V<tspan class="index" dy="3">NE</tspan></text>
      {/if}
      {#each ticks as speed (speed)}
        <text x={x(speed)} y={HEIGHT - 6}>{speed}</text>
      {/each}
    </svg>
  </div>
{/if}

<style>
  div {
    min-width: 0;
    overflow: hidden;
  }

  svg {
    display: block;
  }

  .base {
    fill: light-dark(var(--color-slate-300), var(--color-slate-600));
  }

  .green {
    fill: light-dark(var(--color-emerald-600), var(--color-emerald-500));
  }

  .yellow,
  .triangle {
    fill: var(--color-yellow-400);
  }

  .triangle {
    stroke: light-dark(var(--color-slate-950), transparent);
  }

  .red {
    fill: var(--color-red-600);
  }

  text {
    fill: var(--color-text);
    font: 600 0.9375rem var(--font-numeric);
    text-anchor: middle;
  }

  .index {
    font-size: 0.75em;
  }
</style>
