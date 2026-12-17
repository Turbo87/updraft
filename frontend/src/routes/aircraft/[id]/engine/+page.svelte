<script lang="ts">
  import type { AircraftId } from '#lib/protocol/generated/AircraftId.js';

  import { beforeNavigate } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import EngineScreen from './EngineScreen.svelte';

  const { aircraft, client, settings } = getAppContext();

  const current = $derived(aircraft.current?.aircraft.find(({ id }) => id === page.params.id));

  function back(id: AircraftId) {
    return page.state.openedFromFlightSetup
      ? { backHref: resolve('/flight-setup/fuel'), backLabel: m.back_to_fuel() }
      : { backHref: resolve('/aircraft/[id]', { id }), backLabel: m.back_to_aircraft() };
  }

  // The system Back button does not take the focus from a field. Without this, the value is lost.
  beforeNavigate(() => {
    if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur();
  });
</script>

{#if current}
  <EngineScreen
    aircraft={current}
    units={settings.current.units}
    {...back(current.id)}
    onChange={(change) => client.changeAircraft(current.id, change)}
  />
{:else}
  <ScreenScaffold
    backHref={resolve('/aircraft')}
    backLabel={m.back_to_aircraft_list()}
    title={m.engine_heading()}
  >
    {#if aircraft.current}<p>{m.aircraft_not_found()}</p>{/if}
  </ScreenScaffold>
{/if}
