<script lang="ts">
  import { beforeNavigate } from '$app/navigation';

  import { getAppContext } from '#lib/app-context.js';
  import { openAircraftValue } from '../open-aircraft-value.js';
  import CrewScreen from './CrewScreen.svelte';

  const { aircraft, client, glidePerformance, load, pilots, settings } = getAppContext();

  const profiles = $derived(aircraft.current);
  const active = $derived(profiles?.aircraft.find(({ id }) => id === profiles.activeAircraftId));

  // The system Back button does not take the focus from a field. Without this, the mass is lost.
  beforeNavigate(() => {
    if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur();
  });
</script>

{#if profiles && active && pilots.active}
  {@const pilot = pilots.active}
  <CrewScreen
    seats={active.seats}
    {pilot}
    load={load.current}
    wingLoading={glidePerformance.current.wingLoadingKilogramsPerSquareMeter}
    units={settings.current.units}
    onChangeLoad={(change) => client.changeLoad(change)}
    onChangePilot={(change) => client.changePilot(pilot.id, change)}
    onEnterValue={(value) => void openAircraftValue(profiles, value)}
  />
{/if}
