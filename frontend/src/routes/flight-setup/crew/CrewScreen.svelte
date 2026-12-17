<script lang="ts">
  import type { LoadChange } from '#lib/protocol/generated/LoadChange.js';
  import type { Pilot } from '#lib/protocol/generated/Pilot.js';
  import type { PilotChange } from '#lib/protocol/generated/PilotChange.js';
  import type { PublishedLoad } from '#lib/protocol/generated/PublishedLoad.js';
  import type { SeatLayout } from '#lib/protocol/generated/SeatLayout.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { AircraftValue } from '../open-aircraft-value.js';

  import { resolve } from '$app/paths';

  import Checkbox from '#lib/Checkbox.svelte';
  import InlineChoiceGroup from '#lib/InlineChoiceGroup.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import ResponsiveCard from '#lib/ResponsiveCard.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import TakeoffMassCard from '../TakeoffMassCard.svelte';
  import MassStepper from './MassStepper.svelte';

  type Props = {
    /** `null` if the seats are not known. */
    seats: SeatLayout | null;
    pilot: Pilot;
    load: PublishedLoad;
    /** The wing loading in kg/m², or `null` without a wing area. */
    wingLoading: number | null;
    units: UnitSettings;
    onChangeLoad: (change: LoadChange) => Promise<void>;
    onChangePilot: (change: PilotChange) => Promise<void>;
    onEnterValue: (value: AircraftValue) => void;
  };

  const name = $props.id();

  let { seats, pilot, load, wingLoading, units, onChangeLoad, onChangePilot, onEnterValue }: Props =
    $props();

  /** The selected values until the change succeeds or fails. */
  let pending = $state<{ rear?: boolean; onBoard?: boolean }>({});
  let failed = $state(false);

  let { secondPerson } = $derived(load);
  let rear = $derived(pending.rear ?? secondPerson?.inFront ?? false);
  let onBoard = $derived(pending.onBoard ?? secondPerson !== null);

  async function change(change: LoadChange, selected: typeof pending): Promise<void> {
    pending = selected;
    failed = false;
    try {
      await onChangeLoad(change);
    } catch {
      failed = true;
    } finally {
      pending = {};
    }
  }
</script>

<ScreenScaffold
  backHref={resolve('/flight-setup')}
  backLabel={m.back_to_flight_setup()}
  title={m.crew_heading()}
>
  <div class="sections">
    <TakeoffMassCard takeoffMass={load.takeoffMass} {wingLoading} {units} {onEnterValue} />
    <ResponsiveCard>
      <div class="rows">
        {#if seats === 'tandem'}
          <div class="seat">
            <InlineChoiceGroup
              name="{name}-seat"
              legend={m.pilot_seat_legend()}
              options={[
                { value: 'front', label: m.pilot_seat_front() },
                { value: 'rear', label: m.pilot_seat_rear() },
              ]}
              value={rear ? 'rear' : 'front'}
              onChange={(value) => {
                let rear = value === 'rear';
                void change({ type: 'pilotSeat', rear }, { rear });
              }}
            />
          </div>
        {/if}
        <!-- With the pilot in the rear seat, the second person is always on board. -->
        {#if seats === 'sideBySide' || (seats === 'tandem' && !rear)}
          <label>
            {m.second_person_on_board_label()}
            <Checkbox
              checked={onBoard}
              onchange={(event) => {
                let onBoard = event.currentTarget.checked;
                void change({ type: 'secondPersonOnBoard', onBoard }, { onBoard });
              }}
            />
          </label>
        {/if}
        {#if failed}<p role="alert">{m.change_failed()}</p>{/if}
        <MassStepper
          label={m.own_mass_label()}
          detail={m.own_mass_hint()}
          kilograms={pilot.mass}
          unit={units.mass}
          onChange={(mass) => onChangePilot({ type: 'mass', mass })}
        />
        {#if secondPerson}
          <MassStepper
            label={m.second_person_label()}
            kilograms={secondPerson.mass}
            unit={units.mass}
            onChange={(mass) => onChangeLoad({ type: 'secondPersonMass', mass })}
          />
        {/if}
        <MassStepper
          label={m.baggage_label()}
          kilograms={load.baggage}
          unit={units.mass}
          allowZero
          onChange={(baggage) => onChangeLoad({ type: 'baggage', baggage })}
        />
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

  .seat {
    padding: var(--space-4) var(--space-5);
  }

  label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: 4rem;
    padding-inline: var(--space-5);
    font: var(--text-row-label);
    cursor: pointer;
  }

  p {
    margin: 0;
    padding: var(--space-3) var(--space-5);
    color: var(--color-error-text);
    font: var(--text-caption);
  }
</style>
