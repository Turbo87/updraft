<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import AircraftScreen from './AircraftScreen.svelte';

  const { aircraft, client, settings } = getAppContext();

  const current = $derived(aircraft.current?.aircraft.find(({ id }) => id === page.params.id));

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
