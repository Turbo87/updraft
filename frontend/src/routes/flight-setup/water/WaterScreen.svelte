<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { PublishedGlidePerformance } from '#lib/protocol/generated/PublishedGlidePerformance.js';
  import type { TakeoffMass } from '#lib/protocol/generated/TakeoffMass.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { AircraftValue } from '../open-aircraft-value.js';

  import { resolve } from '$app/paths';

  import { m } from '#lib/paraglide/messages.js';
  import ResponsiveCard from '#lib/ResponsiveCard.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import TankRow from '#lib/TankRow.svelte';
  import TotalWaterBar from '#lib/TotalWaterBar.svelte';
  import TakeoffMassCard from '../TakeoffMassCard.svelte';

  type Props = {
    performance: PublishedGlidePerformance;
    takeoffMass: TakeoffMass | null;
    units: UnitSettings;
    /** Sets the water in all tanks together. See `TotalWaterBar`. */
    setWater: ComponentProps<typeof TotalWaterBar>['setWater'];
    /** Sets the water in the tank with this name, in liters. Rejects if the change failed. */
    setTankWater: (tank: string, liters: number) => Promise<void>;
    onEnterValue: (value: AircraftValue) => void;
  };

  let { performance, takeoffMass, units, setWater, setTankWater, onEnterValue }: Props = $props();

  let tanks = $derived(performance.water);
</script>

<ScreenScaffold
  backHref={resolve('/flight-setup')}
  backLabel={m.back_to_flight_setup()}
  title={m.water_label()}
>
  <div class="sections">
    <TakeoffMassCard
      {takeoffMass}
      wingLoading={performance.wingLoadingKilogramsPerSquareMeter}
      {units}
      {onEnterValue}
    />
    <ResponsiveCard>
      <div class="water">
        {#if tanks.length === 0}
          <p>{m.water_tanks_none()}</p>
        {:else}
          <TotalWaterBar {tanks} unit={units.volume} {setWater} />
        {/if}
        <!-- With one tank, the bar above already changes this tank. -->
        {#if tanks.length > 1}
          {#each tanks as tank (tank.name)}
            <TankRow
              {tank}
              unit={units.volume}
              setLiters={(liters) => setTankWater(tank.name, liters)}
            />
          {/each}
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

  .water {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
    padding: var(--space-4) calc(var(--space-5) + var(--card-safe-area-end)) var(--space-5)
      calc(var(--space-5) + var(--card-safe-area-start));
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }
</style>
