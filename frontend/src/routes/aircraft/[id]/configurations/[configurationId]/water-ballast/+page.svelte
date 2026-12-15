<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ConfigurationFrame from '../ConfigurationFrame.svelte';
  import WaterBallastScreen from './WaterBallastScreen.svelte';

  const { client, settings } = getAppContext();
</script>

<ConfigurationFrame title={m.water_ballast_heading()}>
  {#snippet children({ aircraft, configuration, ...frame })}
    <WaterBallastScreen
      {...frame}
      {configuration}
      units={settings.current.units}
      onChange={(change) => client.changeAircraft(aircraft.id, change)}
    />
  {/snippet}
</ConfigurationFrame>
