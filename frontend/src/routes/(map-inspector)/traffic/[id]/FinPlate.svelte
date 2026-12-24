<!--
@component
The competition ID of a traffic target, as on the fin of a glider. Without one, the plate shows the
registration, and without both the symbol of the aircraft type. A FLARM warning gives the plate the
color that the symbol of the target has on the map.

`--fin-plate-height` sets the size. The default is 3rem.
-->

<script lang="ts">
  import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
  import type { TrafficAlarmLevel } from '#lib/protocol/generated/TrafficAlarmLevel.js';

  import TrafficSymbol from '#lib/TrafficSymbol.svelte';

  type Props = {
    target: PublishedTrafficTarget;
    /** The level of a current warning. Screen readers do not get it from the plate. */
    warningLevel?: Exclude<TrafficAlarmLevel, 'none' | 'unknown'>;
  };

  let { target, warningLevel }: Props = $props();

  const text = $derived(target.identity.competitionId ?? target.identity.registration);
  const length = $derived(text?.length ?? 0);
</script>

<span class={['fin-plate', warningLevel, { medium: length > 3, long: length > 5 }]}>
  {#if text}
    <span class="text">{text}</span>
  {:else}
    <TrafficSymbol trafficType={target.trafficType} />
  {/if}
</span>

<style>
  .fin-plate {
    --height: var(--fin-plate-height, 3rem);
    --traffic-symbol-size: calc(0.75 * var(--height));

    position: relative;
    z-index: 0;
    display: grid;
    flex: none;
    place-items: center;
    box-sizing: border-box;
    min-width: calc(1.17 * var(--height));
    height: var(--height);
    padding-inline: calc(0.21 * var(--height));
    color: var(--color-text);
    font: 700 calc(0.83 * var(--height)) / 1 var(--font-numeric);
  }

  /* The slanted shape of a fin. */
  .fin-plate::before {
    position: absolute;
    z-index: -1;
    border-radius: 0.375rem;
    background: var(--surface, var(--color-control-surface-raised));
    content: '';
    inset: 0 0.1875rem;
    transform: skewX(-8deg);
  }

  /* The aircraft symbol also uses `--color-text`. */
  .low {
    --surface: var(--color-amber-500);
    --color-text: var(--color-slate-950);
  }

  .important {
    --surface: var(--color-orange-500);
    --color-text: var(--color-slate-950);
  }

  .urgent {
    --surface: var(--color-red-600);
    --color-text: var(--color-white);
  }

  /* A long text is smaller, so that a registration leaves space for the names. */
  .medium {
    font-size: calc(0.58 * var(--height));
  }

  .long {
    font-size: calc(0.42 * var(--height));
  }

  .text {
    max-width: 5rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
