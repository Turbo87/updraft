<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { openMasses } from '../open-masses.js';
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
    onEnterEmptyMass={() => void openMasses(profiles)}
  />
{/if}
