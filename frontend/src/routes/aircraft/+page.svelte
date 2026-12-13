<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';

  import { getAppContext } from '#lib/app-context.js';
  import AircraftListScreen from './AircraftListScreen.svelte';

  const { aircraft, client } = getAppContext();
</script>

<AircraftListScreen
  aircraft={aircraft.current}
  onSelect={(aircraftId, configurationId) => client.selectAircraft(aircraftId, configurationId)}
  onAdd={() => void goto(resolve('/aircraft/add/[[page]]', {}))}
/>
