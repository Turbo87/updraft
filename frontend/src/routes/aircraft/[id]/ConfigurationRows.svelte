<script lang="ts">
  import type { AircraftId } from '#lib/protocol/generated/AircraftId.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { resolve } from '$app/paths';

  import ListRow from '#lib/ListRow.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { configurationSummary } from '../configuration-label.js';

  type Props = {
    aircraftId: AircraftId;
    configuration: PublishedAircraftConfiguration;
    units: UnitSettings;
  };

  let { aircraftId, configuration, units }: Props = $props();
</script>

<!-- One row for each page with values of the configuration. -->
<ListRow
  href={resolve('/aircraft/[id]/configurations/[configurationId]/polar', {
    id: aircraftId,
    configurationId: configuration.id,
  })}
  icon="i-mdi-chart-bell-curve"
  label={m.polar_and_wing_area_heading()}
  detail={configurationSummary(configuration, units)}
  size="large"
/>
