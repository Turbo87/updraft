<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ConfigurationFrame from '../ConfigurationFrame.svelte';
  import MassesScreen from './MassesScreen.svelte';

  const { client, settings } = getAppContext();
</script>

<ConfigurationFrame title={m.masses_heading()}>
  {#snippet children({ aircraft, configuration, ...frame })}
    <MassesScreen
      {...frame}
      {configuration}
      units={settings.current.units}
      onChange={(change) => client.changeAircraft(aircraft.id, change)}
    />
  {/snippet}
</ConfigurationFrame>
