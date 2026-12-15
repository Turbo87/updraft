<script lang="ts">
  import { goto } from '$app/navigation';

  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ConfigurationFrame from '../ConfigurationFrame.svelte';
  import PolarScreen from './PolarScreen.svelte';

  const { client, settings } = getAppContext();
</script>

<ConfigurationFrame title={m.polar_and_wing_area_heading()}>
  {#snippet children({ aircraft, configuration, subtitle, backHref, backLabel })}
    <PolarScreen
      {configuration}
      {subtitle}
      units={settings.current.units}
      {backLabel}
      onLeave={() => void goto(backHref)}
      previewPolar={(polar) => client.previewPolar(polar)}
      onChange={(change) => client.changeAircraft(aircraft.id, change)}
    />
  {/snippet}
</ConfigurationFrame>
