<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { openAircraftValue } from '../open-aircraft-value.js';
  import CrewScreen from './CrewScreen.svelte';

  const { aircraft, client, glidePerformance, load, pilots, settings } = getAppContext();

  const profiles = $derived(aircraft.current);
  const active = $derived(profiles?.aircraft.find(({ id }) => id === profiles.activeAircraftId));
</script>

{#if profiles && active && pilots.active}
  {let pilot = $derived(pilots.active)}
  <CrewScreen
    seats={active.seats}
    {pilot}
    load={load.current}
    wingLoading={glidePerformance.current.wingLoadingKilogramsPerSquareMeter}
    units={settings.current.units}
    onChangeLoad={(change) => client.changeLoad(active.id, change)}
    onChangePilot={(change) => client.changePilot(pilot.id, change)}
    onEnterValue={(value) => void openAircraftValue(profiles, value)}
  />
{/if}
