<script lang="ts">
  import { beforeNavigate, goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import ConfigurationScreen from './ConfigurationScreen.svelte';

  const { aircraft, client, settings } = getAppContext();

  const current = $derived(aircraft.current?.aircraft.find(({ id }) => id === page.params.id));
  const configuration = $derived(
    current?.configurations.find(({ id }) => id === page.params.configurationId),
  );

  // The system Back button does not take the focus from a field. Without this, the name is lost.
  beforeNavigate(() => {
    if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur();
  });

  async function remove(id: string, configurationId: string): Promise<void> {
    await client.removeAircraftConfiguration(id, configurationId);
    await goto(resolve('/aircraft/[id]', { id }), { replaceState: true });
  }
</script>

{#if current && configuration}
  <ConfigurationScreen
    aircraft={current}
    {configuration}
    active={configuration.id === aircraft.current?.activeConfigurationId}
    units={settings.current.units}
    onChange={(change) => client.changeAircraft(current.id, change)}
    onRemove={() => remove(current.id, configuration.id)}
  />
{:else}
  <ScreenScaffold
    backHref={resolve('/aircraft')}
    backLabel={m.back_to_aircraft_list()}
    title={m.aircraft_title()}
  >
    {#if aircraft.current}<p>{m.aircraft_configuration_not_found()}</p>{/if}
  </ScreenScaffold>
{/if}
