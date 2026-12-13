<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import AircraftListScreen from './AircraftListScreen.svelte';

  const { aircraft, client } = getAppContext();
</script>

<AircraftListScreen
  aircraft={aircraft.current}
  onSelect={(aircraftId, configurationId) => client.selectAircraft(aircraftId, configurationId)}
/>
