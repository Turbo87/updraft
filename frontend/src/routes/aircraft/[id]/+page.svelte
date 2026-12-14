<script lang="ts">
  import type { AircraftConfigurationSource } from '#lib/protocol/generated/AircraftConfigurationSource.js';
  import type { AircraftPresetFamily } from '#lib/protocol/generated/AircraftPresetFamily.js';

  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import AircraftScreen from './AircraftScreen.svelte';

  const { aircraft, client, settings } = getAppContext();

  const current = $derived(aircraft.current?.aircraft.find(({ id }) => id === page.params.id));

  let families = $state.raw<AircraftPresetFamily[]>([]);

  const preset = $derived(
    families.flatMap(({ presets }) => presets).find(({ id }) => id === current?.presetId),
  );
  /** A configuration of the aircraft that refers to the preset counts, also with another name. */
  const presetConfigurations = $derived(
    preset?.configurations.filter(
      ({ id }) =>
        !current?.configurations.some(({ presetConfigurationId }) => presetConfigurationId === id),
    ) ?? [],
  );

  onMount(async () => {
    try {
      families = await client.getAircraftPresets();
    } catch (error) {
      // The pilot can still copy a configuration.
      console.error('Could not load aircraft presets', error);
    }
  });

  async function addConfiguration(
    id: string,
    name: string,
    source: AircraftConfigurationSource,
  ): Promise<void> {
    let configurationId = await client.addAircraftConfiguration(id, name, source);
    await goto(resolve('/aircraft/[id]/configurations/[configurationId]', { id, configurationId }));
  }

  async function remove(id: string): Promise<void> {
    await client.removeAircraft(id);
    await goto(resolve('/aircraft'), { replaceState: true });
  }
</script>

{#if current}
  <AircraftScreen
    aircraft={current}
    active={current.id === aircraft.current?.activeAircraftId}
    units={settings.current.units}
    {presetConfigurations}
    onAddConfiguration={(name, source) => addConfiguration(current.id, name, source)}
    onRemove={() => remove(current.id)}
  />
{:else}
  <ScreenScaffold
    backHref={resolve('/aircraft')}
    backLabel={m.back_to_aircraft_list()}
    title={m.aircraft_title()}
  >
    {#if aircraft.current}<p>{m.aircraft_not_found()}</p>{/if}
  </ScreenScaffold>
{/if}
