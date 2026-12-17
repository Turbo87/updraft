<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import FlightSetupScreen from './FlightSetupScreen.svelte';
  import { openAircraftValue } from './open-aircraft-value.js';

  const { aircraft, glidePerformance, load, pilots, settings } = getAppContext();

  const profiles = $derived(aircraft.current);
  const active = $derived(profiles?.aircraft.find(({ id }) => id === profiles.activeAircraftId));
</script>

{#if profiles && active && pilots.active}
  <FlightSetupScreen
    aircraft={active}
    configurationId={profiles.activeConfigurationId}
    pilot={pilots.active}
    load={load.current}
    performance={glidePerformance.current}
    units={settings.current.units}
    onEnterValue={(value) => void openAircraftValue(profiles, value)}
  />
{/if}
