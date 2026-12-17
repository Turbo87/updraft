<script module lang="ts">
  // The pages of an aircraft link back here, so the origin outlives this component.
  let openedFromFlightSetup = $state(false);
</script>

<script lang="ts">
  import { afterNavigate, goto } from '$app/navigation';
  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';
  import AircraftListScreen from './AircraftListScreen.svelte';

  const { aircraft, client } = getAppContext();

  afterNavigate(({ from, type }) => {
    if (type === 'enter') openedFromFlightSetup = false;
    else if (from?.url.pathname === resolve('/flight-setup')) openedFromFlightSetup = true;
    else if (from?.url.pathname === resolve('/menu')) openedFromFlightSetup = false;
  });

  async function select(aircraftId: string, configurationId: string): Promise<void> {
    await client.selectAircraft(aircraftId, configurationId);
    if (openedFromFlightSetup) await goto(resolve('/flight-setup'), { replace: true });
  }
</script>

<AircraftListScreen
  aircraft={aircraft.current}
  {openedFromFlightSetup}
  onSelect={select}
  onAdd={() => void goto(resolve('/aircraft/add/[[page]]', {}))}
/>
