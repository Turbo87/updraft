<script lang="ts">
  import { beforeNavigate } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import SeatsScreen from './SeatsScreen.svelte';

  const { aircraft, client, settings } = getAppContext();

  const current = $derived(aircraft.current?.aircraft.find(({ id }) => id === page.params.id));

  // The system Back button does not take the focus from a field. Without this, the value is lost.
  beforeNavigate(() => {
    if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur();
  });
</script>

{#if current}
  <SeatsScreen
    aircraft={current}
    units={settings.current.units}
    backHref={resolve('/aircraft/[id]', { id: current.id })}
    backLabel={m.back_to_aircraft()}
    onChange={(change) => client.changeAircraft(current.id, change)}
  />
{:else}
  <ScreenScaffold
    backHref={resolve('/aircraft')}
    backLabel={m.back_to_aircraft_list()}
    title={m.seats_and_baggage_heading()}
  >
    {#if aircraft.current}<p>{m.aircraft_not_found()}</p>{/if}
  </ScreenScaffold>
{/if}
