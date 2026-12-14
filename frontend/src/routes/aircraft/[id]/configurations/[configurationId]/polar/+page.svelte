<script lang="ts">
  import { beforeNavigate, goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { configurationName } from '../../../../configuration-label.js';
  import PolarScreen from './PolarScreen.svelte';

  const { aircraft, client, settings } = getAppContext();

  const current = $derived(aircraft.current?.aircraft.find(({ id }) => id === page.params.id));
  const configuration = $derived(
    current?.configurations.find(({ id }) => id === page.params.configurationId),
  );
  const several = $derived((current?.configurations.length ?? 0) > 1);

  // The system Back button does not take the focus from a field. Without this, the wing area is lost.
  beforeNavigate(() => {
    if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur();
  });

  function leave(id: string, configurationId: string): void {
    void goto(
      several
        ? resolve('/aircraft/[id]/configurations/[configurationId]', { id, configurationId })
        : resolve('/aircraft/[id]', { id }),
    );
  }
</script>

{#if current && configuration}
  <PolarScreen
    {configuration}
    subtitle={several
      ? `${aircraftRegistration(current)}, ${configurationName(configuration)}`
      : aircraftRegistration(current)}
    units={settings.current.units}
    backLabel={several ? m.back_to_aircraft_configuration() : m.back_to_aircraft()}
    onLeave={() => leave(current.id, configuration.id)}
    previewPolar={(polar) => client.previewPolar(polar)}
    onChange={(change) => client.changeAircraft(current.id, change)}
  />
{:else}
  <ScreenScaffold
    backHref={resolve('/aircraft')}
    backLabel={m.back_to_aircraft_list()}
    title={m.polar_and_wing_area_heading()}
  >
    {#if aircraft.current}<p>{m.aircraft_configuration_not_found()}</p>{/if}
  </ScreenScaffold>
{/if}
