<script lang="ts">
  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import { getAppContext } from '#lib/app-context.js';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { FlarmnetSearch } from '../../flarmnet-search.svelte.js';
  import IdentityScreen from './IdentityScreen.svelte';

  const { aircraft, client, externalDevices } = getAppContext();
  const search = new FlarmnetSearch((registration) => client.suggestAircraft(registration));

  const current = $derived(aircraft.current?.aircraft.find(({ id }) => id === page.params.id));
  const registration = $derived(current?.registration);
  const otherRegistrations = $derived(
    aircraft.current?.aircraft.flatMap((entry) =>
      entry.id === page.params.id ? [] : (entry.registration ?? []),
    ) ?? [],
  );

  const flarmRadioIds = $derived(
    externalDevices.current.flatMap((device) => device.flarmRadioId ?? []),
  );

  $effect(() => {
    if (registration) void search.run(registration);
  });
</script>

{#if current}
  <IdentityScreen
    aircraft={current}
    {otherRegistrations}
    records={search.suggestions?.records ?? []}
    {flarmRadioIds}
    onChange={(change) => client.changeAircraft(current.id, change)}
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
