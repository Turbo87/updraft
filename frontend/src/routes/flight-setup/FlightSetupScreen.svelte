<script lang="ts">
  import type { AircraftConfigurationId } from '#lib/protocol/generated/AircraftConfigurationId.js';
  import type { Pilot } from '#lib/protocol/generated/Pilot.js';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { PublishedGlidePerformance } from '#lib/protocol/generated/PublishedGlidePerformance.js';
  import type { PublishedLoad } from '#lib/protocol/generated/PublishedLoad.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { AircraftValue } from './open-aircraft-value.js';

  import { resolve } from '$app/paths';

  import { aircraftRegistration, aircraftType } from '#lib/aircraft-label.js';
  import ListRow from '#lib/ListRow.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayQuantity, massQuantity } from '#lib/quantity.js';
  import ResponsiveCard from '#lib/ResponsiveCard.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { formatTankVolume } from '#lib/tank-volume.js';
  import { configurationName } from '../aircraft/configuration-label.js';
  import { needsFuel } from '../aircraft/engine-label.js';
  import { equipmentOnBoardHeading, equipmentOnBoardSummary } from '../aircraft/equipment-label.js';
  import TakeoffMassCard from './TakeoffMassCard.svelte';

  type Props = {
    /** The active aircraft. */
    aircraft: PublishedAircraft;
    configurationId: AircraftConfigurationId;
    pilot: Pilot;
    load: PublishedLoad;
    performance: PublishedGlidePerformance;
    units: UnitSettings;
    onEnterValue: (value: AircraftValue) => void;
  };

  let { aircraft, configurationId, pilot, load, performance, units, onEnterValue }: Props =
    $props();

  let configuration = $derived(
    aircraft.configurations.length > 1
      ? aircraft.configurations.find(({ id }) => id === configurationId)
      : undefined,
  );
  let aircraftDetail = $derived(
    configuration
      ? `${aircraftType(aircraft)}, ${configurationName(configuration)}`
      : aircraftType(aircraft),
  );
  let crewDetail = $derived.by(() => {
    let { secondPerson, baggage } = load;
    let persons = [pilot.mass, ...(secondPerson ? [secondPerson.mass] : [])];
    let text = persons.map(massText).join(' + ');
    return baggage > 0 ? `${text}, ${m.crew_summary_baggage({ mass: massText(baggage) })}` : text;
  });
  let waterDetail = $derived.by(() => {
    let liters = performance.water.reduce((total, tank) => total + tank.liters, 0);
    let capacity = performance.water.reduce((total, tank) => total + tank.capacityLiters, 0);
    if (liters === 0) return m.water_empty();
    return `${formatTankVolume(liters, capacity, units.volume)}\u00a0${units.volume}`;
  });

  let fuelDetail = $derived.by(() => {
    let { capacityLiters } = aircraft.fuel;
    if (capacityLiters === null) return m.fuel_capacity_unknown();
    if (load.fuelLiters === 0) return m.fuel_empty();
    let liters = formatTankVolume(load.fuelLiters, capacityLiters, units.volume);
    return `${liters}\u00a0${units.volume}`;
  });

  function massText(kilograms: number): string {
    let quantity = massQuantity(units.mass);
    return `${formatDisplayQuantity(kilograms, quantity)}\u00a0${quantity.unit}`;
  }
</script>

<ScreenScaffold
  backHref={resolve('/menu')}
  backLabel={m.back_to_main_menu()}
  title={m.flight_setup_heading()}
>
  <div class="sections">
    <TakeoffMassCard
      takeoffMass={load.takeoffMass}
      wingLoading={performance.wingLoadingKilogramsPerSquareMeter}
      {units}
      {onEnterValue}
    />
    <ResponsiveCard>
      <div class="rows">
        <ListRow
          href={resolve('/aircraft')}
          icon="i-mdi-airplane"
          label={aircraftRegistration(aircraft)}
          detail={aircraftDetail}
          size="large"
        />
        <ListRow
          href={resolve('/flight-setup/crew')}
          icon="i-mdi-account"
          label={m.crew_heading()}
          detail={crewDetail}
          size="large"
        />
        {#if performance.water.length > 0}
          <ListRow
            href={resolve('/flight-setup/water')}
            icon="i-mdi-water"
            label={m.water_label()}
            detail={waterDetail}
            size="large"
          />
        {/if}
        {#if needsFuel(aircraft.engine)}
          <ListRow
            href={resolve('/flight-setup/fuel')}
            icon="i-mdi-gas-station"
            label={m.fuel_label()}
            detail={fuelDetail}
            size="large"
          />
        {/if}
        {#if aircraft.equipment.length > 0 || aircraft.trimBallast.length > 0}
          <ListRow
            href={resolve('/flight-setup/equipment')}
            icon="i-mdi-toolbox-outline"
            label={equipmentOnBoardHeading(aircraft)}
            detail={equipmentOnBoardSummary(aircraft, units)}
            size="large"
          />
        {/if}
      </div>
    </ResponsiveCard>
  </div>
</ScreenScaffold>

<style>
  .sections {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
  }

  .rows {
    padding-inline: var(--card-safe-area-start) var(--card-safe-area-end);
  }

  .rows > :global(* + *) {
    border-block-start: 1px solid var(--color-separator);
  }
</style>
