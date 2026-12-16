<script lang="ts">
  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ConfigurationFrame from '../ConfigurationFrame.svelte';
  import HandicapsScreen from './HandicapsScreen.svelte';

  const { client } = getAppContext();
</script>

<ConfigurationFrame title={m.handicaps_heading()}>
  {#snippet children({ aircraft, configuration, ...frame })}
    <HandicapsScreen
      {...frame}
      {configuration}
      onChange={(change) => client.changeAircraft(aircraft.id, change)}
    />
  {/snippet}
</ConfigurationFrame>
