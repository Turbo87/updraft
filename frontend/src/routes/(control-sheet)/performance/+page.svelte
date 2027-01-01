<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { closeControlSheet } from '#lib/control-sheet-history.js';
  import { getControlSheet } from '../control-sheet';
  import PerformanceSheet from './PerformanceSheet.svelte';

  const { client, glidePerformance, settings } = getAppContext();
  const { setCoveredArea } = getControlSheet();
</script>

<PerformanceSheet
  performance={glidePerformance.current}
  units={settings.current.units}
  setMacCready={(value) => client.setMacCready(value)}
  useAutomaticMacCready={() => client.useAutomaticMacCready()}
  setBugs={(value) => client.setBugs(value)}
  setWater={(total, start) => client.setWater(total, start)}
  setTankWater={(tank, liters) => client.setTankWater(tank, liters)}
  setWaterDump={(running) => client.setWaterDump(running)}
  onCoveredArea={setCoveredArea}
  onClose={closeControlSheet}
/>
