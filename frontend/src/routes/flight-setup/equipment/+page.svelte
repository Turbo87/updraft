<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { openAircraftValue } from '../open-aircraft-value.js';
  import EquipmentOnBoardScreen from './EquipmentOnBoardScreen.svelte';

  const { aircraft, client, glidePerformance, load, settings } = getAppContext();

  const profiles = $derived(aircraft.current);
  const active = $derived(profiles?.aircraft.find(({ id }) => id === profiles.activeAircraftId));
</script>

{#if profiles && active}
  <EquipmentOnBoardScreen
    aircraft={active}
    takeoffMass={load.current.takeoffMass}
    wingLoading={glidePerformance.current.wingLoadingKilogramsPerSquareMeter}
    units={settings.current.units}
    onChange={(change) => client.changeAircraft(active.id, change)}
    onEnterValue={(value) => void openAircraftValue(profiles, value)}
  />
{/if}
