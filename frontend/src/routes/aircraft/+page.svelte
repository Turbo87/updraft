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
</script>

<AircraftListScreen
  aircraft={aircraft.current}
  {openedFromFlightSetup}
  onSelect={(aircraftId, configurationId) => client.selectAircraft(aircraftId, configurationId)}
  onAdd={() => void goto(resolve('/aircraft/add/[[page]]', {}))}
/>
