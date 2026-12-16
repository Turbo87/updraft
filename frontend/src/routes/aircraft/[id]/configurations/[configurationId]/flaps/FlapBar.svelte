<script module lang="ts">
  /** The speeds in m/s at the two ends of all bars on a page. */
  export type SpeedAxis = { from: number; to: number };
</script>

<script lang="ts">
  import type { FlapSetting } from '#lib/protocol/generated/FlapSetting.js';

  import { isHigher } from '../speeds/speed-warnings.js';
  import { bestUpTo } from './flap-settings.js';

  type Props = { settings: FlapSetting[]; index: number; axis: SpeedAxis; vne: number | null };

  let { settings, index, axis, vne }: Props = $props();

  let { bestFromMetersPerSecond: bestFrom, maxMetersPerSecond: max } = $derived(settings[index]!);
  let end = $derived(max ?? axis.to);
  let upTo = $derived(bestUpTo(settings, index));
  let bestTo = $derived(Math.min(upTo ?? end, end));
  // A setting without a best speed can be a faster one, unless its maximum speed is lower.
  let bestEndKnown = $derived(
    upTo !== null ||
      (max !== null &&
        settings.every(({ bestFromMetersPerSecond: otherBest, maxMetersPerSecond: otherMax }) => {
          return otherBest !== null || (otherMax !== null && isHigher(max, otherMax));
        })),
  );

  function percent(speed: number): number {
    return ((speed - axis.from) / (axis.to - axis.from)) * 100;
  }

  function position(from: number, to: number): string {
    return `inset-inline: ${percent(from)}% ${100 - percent(to)}%`;
  }
</script>

<!-- The speeds of a setting on a straight scale. An end fades when its speed is not known. -->
<span class="bar" aria-hidden="true">
  {#if bestFrom !== null || max !== null}
    <span
      class={['permitted', { 'fade-start': bestFrom === null, 'fade-end': max === null }]}
      style={position(bestFrom ?? axis.from, end)}
    ></span>
  {/if}
  {#if bestFrom !== null && bestTo > bestFrom}
    <span class={['best', { 'fade-end': !bestEndKnown }]} style={position(bestFrom, bestTo)}></span>
  {/if}
  {#if vne !== null && max !== null && isHigher(max, vne)}
    <span class="above-vne" style={position(Math.max(vne, bestFrom ?? vne), max)}></span>
  {/if}
  {#if vne !== null}<span class="vne" style:inset-inline-start="{percent(vne)}%"></span>{/if}
</span>

<style>
  .bar {
    position: relative;
    display: block;
    height: 1rem;
  }

  .bar > span {
    position: absolute;
  }

  .permitted,
  .best,
  .above-vne {
    inset-block: 3px;
    border-radius: 2px;
  }

  .permitted {
    background: light-dark(var(--color-slate-300), var(--color-slate-600));
  }

  .best {
    background: light-dark(var(--color-emerald-600), var(--color-emerald-500));
  }

  .above-vne {
    background: var(--color-red-600);
  }

  .fade-start {
    mask-image: linear-gradient(to right, transparent, black 2rem);
  }

  .fade-end {
    mask-image: linear-gradient(to left, transparent, black 2rem);
  }

  .vne {
    inset-block: 0;
    width: 3px;
    margin-inline-start: -1.5px;
    background: var(--color-red-600);
  }
</style>
