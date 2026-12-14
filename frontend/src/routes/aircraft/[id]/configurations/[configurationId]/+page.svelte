<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import ConfigurationScreen from './ConfigurationScreen.svelte';

  const { aircraft, settings } = getAppContext();

  const current = $derived(aircraft.current?.aircraft.find(({ id }) => id === page.params.id));
  const configuration = $derived(
    current?.configurations.find(({ id }) => id === page.params.configurationId),
  );
</script>

{#if current && configuration}
  <ConfigurationScreen aircraft={current} {configuration} units={settings.current.units} />
{:else}
  <ScreenScaffold
    backHref={resolve('/aircraft')}
    backLabel={m.back_to_aircraft_list()}
    title={m.aircraft_title()}
  >
    {#if aircraft.current}<p>{m.aircraft_configuration_not_found()}</p>{/if}
  </ScreenScaffold>
{/if}
