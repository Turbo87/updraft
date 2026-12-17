<script lang="ts">
  import type { AircraftId } from '#lib/protocol/generated/AircraftId.js';

  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';
  import { openAircraftValue } from '../open-aircraft-value.js';
  import FuelScreen from './FuelScreen.svelte';

  const { aircraft, client, glidePerformance, load, settings } = getAppContext();

  const profiles = $derived(aircraft.current);
  const active = $derived(profiles?.aircraft.find(({ id }) => id === profiles.activeAircraftId));

  /** Opens the page with the fuel capacity. Its Back button returns to this page. */
  async function openEngine(id: AircraftId): Promise<void> {
    await goto(resolve('/aircraft/[id]/engine', { id }), {
      state: { openedFromFlightSetup: true },
    });
  }
</script>

{#if profiles && active}
  <FuelScreen
    aircraft={active}
    load={load.current}
    wingLoading={glidePerformance.current.wingLoadingKilogramsPerSquareMeter}
    units={settings.current.units}
    onChange={(change) => client.changeAircraft(active.id, change)}
    onEnterCapacity={() => void openEngine(active.id)}
    onEnterValue={(value) => void openAircraftValue(profiles, value)}
  />
{/if}
