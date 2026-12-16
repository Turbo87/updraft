<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { openMasses } from '../open-masses.js';
  import WaterScreen from './WaterScreen.svelte';

  const { aircraft, client, glidePerformance, load, settings } = getAppContext();

  const profiles = $derived(aircraft.current);
</script>

{#if profiles}
  <WaterScreen
    performance={glidePerformance.current}
    takeoffMass={load.current.takeoffMass}
    units={settings.current.units}
    setWater={(total, start) => client.setWater(total, start)}
    setTankWater={(tank, liters) => client.setTankWater(tank, liters)}
    onEnterEmptyMass={() => void openMasses(profiles)}
  />
{/if}
