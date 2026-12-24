<!--
@component
The competition ID of a traffic target, as on the fin of a glider. Without one, the plate shows the
registration, and without both the symbol of the aircraft type.

`--fin-plate-height` sets the size. The default is 3rem.
-->

<script lang="ts">
  import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';

  import TrafficSymbol from '#lib/TrafficSymbol.svelte';

  type Props = { target: PublishedTrafficTarget };

  let { target }: Props = $props();

  const text = $derived(target.identity.competitionId ?? target.identity.registration);
  const length = $derived(text?.length ?? 0);
</script>

<span class={['fin-plate', { medium: length > 3, long: length > 5 }]}>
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
    color: var(--color-value-text);
    font: 700 calc(0.83 * var(--height)) / 1 var(--font-numeric);
  }

  /* The slanted shape of a fin. */
  .fin-plate::before {
    position: absolute;
    z-index: -1;
    border-radius: 0.375rem;
    background: var(--color-control-surface-raised);
    content: '';
    inset: 0 0.1875rem;
    transform: skewX(-8deg);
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
