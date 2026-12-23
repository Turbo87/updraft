<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ConfigurationFrame from '../ConfigurationFrame.svelte';
  import CenterOfGravityScreen from './CenterOfGravityScreen.svelte';

  const { aircraft: profiles, client, load, settings } = getAppContext();
</script>

<ConfigurationFrame title={m.center_of_gravity_label()}>
  {#snippet children({ aircraft, configuration, ...frame })}
    {let active = $derived(configuration.id === profiles.current?.activeConfigurationId)}
    <CenterOfGravityScreen
      {...frame}
      {configuration}
      centerOfGravity={(active && load.current.takeoffMass?.centerOfGravity) || null}
      units={settings.current.units}
      onChange={(change) => client.changeAircraft(aircraft.id, change)}
    />
  {/snippet}
</ConfigurationFrame>
