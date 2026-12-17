<script lang="ts">
  import type { PublishedAircraftProfiles } from '#lib/protocol/generated/PublishedAircraftProfiles.js';

  import { resolve } from '$app/paths';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import AircraftCard from './AircraftCard.svelte';

  type Props = {
    /** `null` until the first topic arrives. */
    aircraft: PublishedAircraftProfiles | null;
    /** The Back button returns to the flight setup instead of the Main Menu. */
    openedFromFlightSetup?: boolean;
    onSelect: (aircraftId: string, configurationId: string) => Promise<void>;
    onAdd: () => void;
  };

  let { aircraft, openedFromFlightSetup = false, onSelect, onAdd }: Props = $props();

  let failed = $state(false);
  let sorted = $derived(
    [...(aircraft?.aircraft ?? [])].sort((a, b) =>
      aircraftRegistration(a).localeCompare(aircraftRegistration(b)),
    ),
  );

  async function select(aircraftId: string, configurationId: string): Promise<void> {
    failed = false;
    try {
      await onSelect(aircraftId, configurationId);
    } catch {
      failed = true;
    }
  }
</script>

<ScreenScaffold
  backHref={openedFromFlightSetup ? resolve('/flight-setup') : resolve('/menu')}
  backLabel={openedFromFlightSetup ? m.back_to_flight_setup() : m.back_to_main_menu()}
  title={m.aircraft_heading()}
>
  {#if failed}<p role="alert">{m.aircraft_select_failed()}</p>{/if}
  {#if aircraft}
    <div class="list">
      {#each sorted as entry (entry.id)}
        <AircraftCard
          aircraft={entry}
          activeConfigurationId={entry.id === aircraft.activeAircraftId
            ? aircraft.activeConfigurationId
            : null}
          onSelect={(configurationId) => void select(entry.id, configurationId)}
        />
      {/each}
      <Button size="large" variant="secondary" onclick={onAdd}>
        <span aria-hidden="true" class="i-mdi-plus"></span>
        {m.add_aircraft()}
      </Button>
    </div>
  {/if}
</ScreenScaffold>

<style>
  .list {
    display: grid;
    gap: var(--space-4);
  }

  p {
    margin: 0 0 var(--space-4);
    color: var(--color-error-text);
    font: var(--text-row-detail);
  }
</style>
