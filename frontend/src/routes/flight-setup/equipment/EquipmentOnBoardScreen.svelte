<script lang="ts">
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { TakeoffMass } from '#lib/protocol/generated/TakeoffMass.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { AircraftValue } from '../open-aircraft-value.js';

  import { resolve } from '$app/paths';

  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayQuantity, massQuantity } from '#lib/quantity.js';
  import ResponsiveCard from '#lib/ResponsiveCard.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { equipmentOnBoardHeading } from '../../aircraft/equipment-label.js';
  import TakeoffMassCard from '../TakeoffMassCard.svelte';
  import EquipmentRow from './EquipmentRow.svelte';
  import TrimBallastStepper from './TrimBallastStepper.svelte';

  type Props = {
    /** The active aircraft. */
    aircraft: PublishedAircraft;
    /** `null` if neither the pilot nor the preset supplies the empty mass. */
    takeoffMass: TakeoffMass | null;
    /** The wing loading in kg/m², or `null` without a wing area. */
    wingLoading: number | null;
    units: UnitSettings;
    onChange: (change: AircraftChange) => Promise<void>;
    onEnterValue: (value: AircraftValue) => void;
  };

  let { aircraft, takeoffMass, wingLoading, units, onChange, onEnterValue }: Props = $props();

  let { equipment, trimBallast } = $derived(aircraft);
  /** With one part, the title of the page already names it. */
  let hasBoth = $derived(equipment.length > 0 && trimBallast.length > 0);

  function massText(kilograms: number): string {
    let quantity = massQuantity(units.mass);
    return `${formatDisplayQuantity(kilograms, quantity)}\u00a0${quantity.unit}`;
  }
</script>

<ScreenScaffold
  backHref={resolve('/flight-setup')}
  backLabel={m.back_to_flight_setup()}
  title={equipmentOnBoardHeading(aircraft)}
>
  <div class="sections">
    <TakeoffMassCard {takeoffMass} {wingLoading} {units} {onEnterValue} />
    {#if equipment.length > 0}
      <section>
        {#if hasBoth}<h2>{m.equipment_heading()}</h2>{/if}
        <ResponsiveCard>
          <div class="rows">
            {#each equipment as { item, onBoard } (item.name)}
              <EquipmentRow
                label={item.name}
                mass={massText(item.mass)}
                {onBoard}
                onChange={(onBoard) =>
                  onChange({ type: 'equipmentOnBoard', name: item.name, onBoard })}
              />
            {/each}
          </div>
        </ResponsiveCard>
      </section>
    {/if}
    {#if trimBallast.length > 0}
      <section>
        {#if hasBoth}<h2>{m.trim_ballast_heading()}</h2>{/if}
        <ResponsiveCard>
          <div class="rows">
            {#each trimBallast as ballast (ballast.ballast.name)}
              <TrimBallastStepper
                trimBallast={ballast}
                unit={units.mass}
                onChange={(pieces) =>
                  onChange({ type: 'trimBallastPieces', name: ballast.ballast.name, pieces })}
              />
            {/each}
          </div>
        </ResponsiveCard>
      </section>
    {/if}
  </div>
</ScreenScaffold>

<style>
  .sections {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
  }

  h2 {
    margin: 0 0 var(--space-2);
    font: var(--text-row-label);
  }

  .rows {
    padding-inline: var(--card-safe-area-start) var(--card-safe-area-end);
  }

  .rows > :global(* + *) {
    border-block-start: 1px solid var(--color-separator);
  }
</style>
