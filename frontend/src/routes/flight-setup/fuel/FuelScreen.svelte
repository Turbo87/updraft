<script lang="ts">
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { PublishedLoad } from '#lib/protocol/generated/PublishedLoad.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { AircraftValue } from '../open-aircraft-value.js';

  import { resolve } from '$app/paths';

  import Button from '#lib/Button.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ResponsiveCard from '#lib/ResponsiveCard.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import TankRow from '#lib/TankRow.svelte';
  import { needsFuel } from '../../aircraft/engine-label.js';
  import TakeoffMassCard from '../TakeoffMassCard.svelte';

  type Props = {
    /** The active aircraft. */
    aircraft: PublishedAircraft;
    load: PublishedLoad;
    /** The wing loading in kg/m², or `null` without a wing area. */
    wingLoading: number | null;
    units: UnitSettings;
    /** Changes the active aircraft. Rejects if the change failed. */
    onChange: (change: AircraftChange) => Promise<void>;
    onEnterCapacity: () => void;
    onEnterValue: (value: AircraftValue) => void;
  };

  let { aircraft, load, wingLoading, units, onChange, onEnterCapacity, onEnterValue }: Props =
    $props();

  let { capacityLiters } = $derived(aircraft.fuel);
</script>

<ScreenScaffold
  backHref={resolve('/flight-setup')}
  backLabel={m.back_to_flight_setup()}
  title={m.fuel_label()}
>
  <div class="sections">
    <TakeoffMassCard takeoffMass={load.takeoffMass} {wingLoading} {units} {onEnterValue} />
    <ResponsiveCard>
      <div class="fuel">
        {#if !needsFuel(aircraft.engine)}
          <p>{m.fuel_not_needed()}</p>
        {:else if capacityLiters === null}
          <h2>{m.fuel_capacity_unknown_title()}</h2>
          <p>{m.fuel_capacity_unknown_hint()}</p>
          <Button size="large" onclick={onEnterCapacity}>{m.enter_fuel_capacity()}</Button>
        {:else}
          <TankRow
            tank={{ name: m.fuel_label(), capacityLiters, liters: aircraft.fuelOnBoardLiters }}
            unit={units.volume}
            contents="fuel"
            setLiters={(liters) => onChange({ type: 'fuelOnBoard', liters })}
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

  .fuel {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    padding: var(--space-4) calc(var(--space-5) + var(--card-safe-area-end)) var(--space-5)
      calc(var(--space-5) + var(--card-safe-area-start));
  }

  h2 {
    margin: 0;
    font: 700 1.25rem / 1.3 var(--font-ui);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  h2 + p {
    margin-block-end: var(--space-2);
  }
</style>
