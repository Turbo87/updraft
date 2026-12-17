<script lang="ts">
  import type { AircraftId } from '#lib/protocol/generated/AircraftId.js';
  import type { PublishedAircraftConfiguration } from '#lib/protocol/generated/PublishedAircraftConfiguration.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { resolve } from '$app/paths';

  import ListRow from '#lib/ListRow.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SpeedSymbols from '#lib/SpeedSymbols.svelte';
  import {
    configurationSummary,
    flapsSummary,
    handicapsSummary,
    limitsSummary,
    massesSummary,
    speedsSummary,
    waterTanksSummary,
  } from '../configuration-label.js';

  type Props = {
    aircraftId: AircraftId;
    configuration: PublishedAircraftConfiguration;
    units: UnitSettings;
  };

  let { aircraftId, configuration, units }: Props = $props();

  let parameters = $derived({ id: aircraftId, configurationId: configuration.id });
</script>

{#snippet symbols(text: string)}<SpeedSymbols {text} />{/snippet}

<!-- One row for each page with values of the configuration. -->
<ListRow
  href={resolve('/aircraft/[id]/configurations/[configurationId]/polar', parameters)}
  icon="i-updraft-polar"
  label={m.polar_and_wing_area_heading()}
  detail={configurationSummary(configuration, units)}
  size="large"
/>
<div class="separator"></div>
<ListRow
  href={resolve('/aircraft/[id]/configurations/[configurationId]/water-ballast', parameters)}
  icon="i-mdi-water"
  label={m.water_ballast_heading()}
  detail={waterTanksSummary(configuration.waterTanks, units)}
  size="large"
/>
<div class="separator"></div>
<ListRow
  href={resolve('/aircraft/[id]/configurations/[configurationId]/speeds', parameters)}
  icon="i-mdi-speedometer"
  label={m.speeds_heading()}
  detail={speedsSummary(configuration.speeds, units)}
  formatDetail={symbols}
  size="large"
/>
<div class="separator"></div>
<ListRow
  href={resolve('/aircraft/[id]/configurations/[configurationId]/flaps', parameters)}
  icon="i-updraft-flaps"
  label={m.flaps_heading()}
  detail={flapsSummary(configuration.flaps)}
  size="large"
/>
<div class="separator"></div>
<ListRow
  href={resolve('/aircraft/[id]/configurations/[configurationId]/masses', parameters)}
  icon="i-mdi-weight-kilogram"
  label={m.masses_heading()}
  detail={massesSummary(configuration, units)}
  size="large"
/>
<div class="separator"></div>
<ListRow
  href={resolve('/aircraft/[id]/configurations/[configurationId]/center-of-gravity', parameters)}
  icon="i-mdi-scale-balance"
  label={m.center_of_gravity_label()}
  detail={limitsSummary(configuration.centerOfGravityLimits, units)}
  size="large"
/>
<div class="separator"></div>
<ListRow
  href={resolve('/aircraft/[id]/configurations/[configurationId]/handicaps', parameters)}
  icon="i-mdi-trophy-outline"
  label={m.handicaps_heading()}
  detail={handicapsSummary(configuration)}
  size="large"
/>

<style>
  .separator {
    border-block-start: 1px solid var(--color-separator);
  }
</style>
