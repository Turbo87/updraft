<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ConfigurationFrame from '../ConfigurationFrame.svelte';
  import SpeedsScreen from './SpeedsScreen.svelte';

  const { client, settings } = getAppContext();
</script>

<ConfigurationFrame title={m.speeds_heading()}>
  {#snippet children({ aircraft, configuration, ...frame })}
    <SpeedsScreen
      {...frame}
      {configuration}
      units={settings.current.units}
      calculateVneTable={(vne, altitudes) => client.calculateVneTable(vne, altitudes)}
      onChange={(change) => client.changeAircraft(aircraft.id, change)}
    />
  {/snippet}
</ConfigurationFrame>
