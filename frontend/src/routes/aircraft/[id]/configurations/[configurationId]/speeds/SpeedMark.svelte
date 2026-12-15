<script lang="ts">
  import type { AircraftSpeeds } from '#lib/protocol/generated/AircraftSpeeds.js';

  type Props = { kind: keyof AircraftSpeeds };

  let { kind }: Props = $props();
</script>

<!-- The marking of the airspeed indicator for one speed. It is empty for a speed without a marking. -->
<svg aria-hidden="true" viewBox="0 0 24 24">
  {#if kind === 'stallSpeed'}
    <path class="green" d="M4 20A18 18 0 0 1 20 4" />
  {:else if kind === 'minApproach'}
    <path class="triangle" d="M12 20 3 5h18z" />
  {:else if kind === 'vra'}
    <path class="green" d="M4 20A18 18 0 0 1 10.5 9.5" />
    <path class="yellow" d="M10.5 9.5A18 18 0 0 1 20 4" />
  {:else if kind === 'vne'}
    <path class="red" d="M5 19 19 5" />
  {/if}
</svg>

<style>
  svg {
    display: block;
    width: 1.625rem;
    height: 1.625rem;
  }

  path {
    fill: none;
    stroke-width: 6;
  }

  .green {
    stroke: light-dark(var(--color-emerald-600), var(--color-emerald-500));
  }

  .yellow {
    stroke: var(--color-yellow-400);
  }

  .red {
    stroke: var(--color-red-600);
  }

  .triangle {
    fill: var(--color-yellow-400);
    stroke: light-dark(var(--color-slate-950), transparent);
    stroke-linejoin: round;
    stroke-width: 1.5;
  }
</style>
