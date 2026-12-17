<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { Snippet } from 'svelte';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';

  import { beforeNavigate } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { configurationName } from '../../../configuration-label.js';

  type Content = {
    aircraft: PublishedAircraft;
    configuration: PublishedAircraftConfiguration;
    /** Names the aircraft and the configuration. */
    subtitle: string;
    backHref: ResolvedPathname;
    backLabel: string;
  };

  type Props = {
    /** The title without a configuration. */
    title: string;
    children: Snippet<[Content]>;
  };

  let { title, children }: Props = $props();

  const { aircraft } = getAppContext();

  const current = $derived(aircraft.current?.aircraft.find(({ id }) => id === page.params.id));
  const configuration = $derived(
    current?.configurations.find(({ id }) => id === page.params.configurationId),
  );

  // The system Back button does not take the focus from a field. Without this, the value is lost.
  beforeNavigate(() => {
    if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur();
  });

  /** With one configuration, no page links to the page of the configuration. */
  function content(
    aircraft: PublishedAircraft,
    configuration: PublishedAircraftConfiguration,
  ): Content {
    let { id } = aircraft;
    let registration = aircraftRegistration(aircraft);
    if (aircraft.configurations.length === 1) {
      return {
        aircraft,
        configuration,
        subtitle: registration,
        backHref: resolve('/aircraft/[id]', { id }),
        backLabel: m.back_to_aircraft(),
      };
    }
    return {
      aircraft,
      configuration,
      subtitle: `${registration}, ${configurationName(configuration)}`,
      backHref: resolve('/aircraft/[id]/configurations/[configurationId]', {
        id,
        configurationId: configuration.id,
      }),
      backLabel: m.back_to_aircraft_configuration(),
    };
  }
</script>

<!-- Finds the configuration of the route for a page with values of this configuration. -->
{#if current && configuration}
  {@render children({
    ...content(current, configuration),
    ...(page.state.openedFromFlightSetup && {
      backHref: resolve('/flight-setup'),
      backLabel: m.back_to_flight_setup(),
    }),
  })}
{:else}
  <ScreenScaffold backHref={resolve('/aircraft')} backLabel={m.back_to_aircraft_list()} {title}>
    {#if aircraft.current}<p>{m.aircraft_configuration_not_found()}</p>{/if}
  </ScreenScaffold>
{/if}
