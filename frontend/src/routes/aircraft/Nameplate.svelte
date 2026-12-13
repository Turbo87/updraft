<script lang="ts">
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';

  import { aircraftRegistration, aircraftType } from '#lib/aircraft-label.js';
  import TailFin from './TailFin.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    size?: 'medium' | 'large';
    /** Uses the colors for the filled surface of the active aircraft. */
    active?: boolean;
  };

  let { aircraft, size = 'medium', active = false }: Props = $props();
</script>

<div class={['nameplate', size, { active }]}>
  <TailFin competitionId={aircraft.competitionId} {active} />
  <div class="text">
    <strong>{aircraftRegistration(aircraft)}</strong>
    <span>{aircraftType(aircraft)}</span>
  </div>
</div>

<style>
  .nameplate {
    display: flex;
    flex: 1 1 0;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
    color: var(--color-text);
  }

  .large {
    --tail-fin-width: 5rem;
  }

  .active {
    color: var(--color-white);
  }

  /* With large text, the text moves below the fin, so that the registration does not break. */
  .text {
    display: grid;
    flex: 1 1 6.5rem;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  strong {
    font: 700 1.75rem / 1.1 var(--font-numeric);
  }

  .large strong {
    font-size: 2.375rem;
  }

  .text span {
    color: var(--color-text-muted);
    font: var(--text-row-label);
  }

  .active .text span {
    color: var(--color-blue-100);
  }
</style>
