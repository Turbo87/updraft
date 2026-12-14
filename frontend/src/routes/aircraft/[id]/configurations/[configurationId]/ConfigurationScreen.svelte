<script lang="ts">
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { resolve } from '$app/paths';

  import { aircraftRegistration, aircraftType } from '#lib/aircraft-label.js';
  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { configurationName } from '../../../configuration-label.js';
  import ConfigurationRows from '../../ConfigurationRows.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    configuration: PublishedAircraftConfiguration;
    units: UnitSettings;
  };

  let { aircraft, configuration, units }: Props = $props();
</script>

<ScreenScaffold
  backHref={resolve('/aircraft/[id]', { id: aircraft.id })}
  backLabel={m.back_to_aircraft()}
  title={configurationName(configuration)}
  subtitle={`${aircraftRegistration(aircraft)}, ${aircraftType(aircraft)}`}
>
  <Card>
    <ConfigurationRows aircraftId={aircraft.id} {configuration} {units} />
  </Card>
</ScreenScaffold>
