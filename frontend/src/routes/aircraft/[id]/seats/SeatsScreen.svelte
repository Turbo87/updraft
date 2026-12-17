<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { SeatLayout } from '#lib/protocol/generated/SeatLayout.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import Card from '#lib/Card.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import RadioList from '#lib/RadioList.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { seatsLabel } from '../../seats-label.js';
  import SavedArmField from '../SavedArmField.svelte';

  type Props = {
    aircraft: PublishedAircraft;
    units: UnitSettings;
    backHref: ResolvedPathname;
    backLabel: string;
    onChange: (change: AircraftChange) => Promise<void>;
  };

  const name = $props.id();
  const LAYOUTS: SeatLayout[] = ['one', 'tandem', 'sideBySide'];

  let { aircraft, units, backHref, backLabel, onChange }: Props = $props();

  /** The selected seats until the change succeeds or fails. */
  let pending = $state<SeatLayout | null>(null);
  let failed = $state(false);

  /** The empty text stands for seats that are not known. */
  let selected = $derived<SeatLayout | ''>(pending ?? aircraft.seats ?? '');
  let options = $derived(
    LAYOUTS.map((value) => ({
      value,
      label: seatsLabel(value),
      ...(value === aircraft.presetSeats && { description: m.seats_from_preset() }),
    })),
  );

  let frontArmLabel = $derived.by(() => {
    if (aircraft.seats === 'tandem') return m.seat_arm_front();
    return aircraft.seats === 'sideBySide' ? m.seat_arm_both() : m.seat_arm_one();
  });

  async function select(seats: SeatLayout | ''): Promise<void> {
    if (seats === '') return;
    pending = seats;
    failed = false;
    try {
      await onChange({ type: 'seats', seats });
    } catch {
      failed = true;
    } finally {
      pending = null;
    }
  }
</script>

<ScreenScaffold
  {backHref}
  {backLabel}
  title={m.seats_and_baggage_heading()}
  subtitle={aircraftRegistration(aircraft)}
>
  <RadioList
    {name}
    legend={m.seats_heading()}
    hideLegend
    {options}
    value={selected}
    disabled={pending !== null}
    {...failed && { error: m.change_failed() }}
    onChange={(seats) => void select(seats)}
  />
  {#if aircraft.seats === null}<p class="unknown">{m.seats_unknown_hint()}</p>{/if}
  <section aria-labelledby="{name}-arms">
    <h2 id="{name}-arms">{m.arms_heading()}</h2>
    <Card>
      <div class="fields">
        <p>{m.arms_hint()}</p>
        <SavedArmField
          label={frontArmLabel}
          value={aircraft.seatArms.frontMeters}
          presetValue={aircraft.presetSeatArms.frontMeters}
          unit={units.centerOfGravity}
          onSave={(armMeters) => onChange({ type: 'seatArm', seat: 'front', armMeters })}
        />
        {#if aircraft.seats === 'tandem'}
          <SavedArmField
            label={m.seat_arm_rear()}
            value={aircraft.seatArms.rearMeters}
            presetValue={aircraft.presetSeatArms.rearMeters}
            unit={units.centerOfGravity}
            onSave={(armMeters) => onChange({ type: 'seatArm', seat: 'rear', armMeters })}
          />
        {/if}
        <SavedArmField
          label={m.baggage_arm_label()}
          value={aircraft.baggageArmMeters}
          presetValue={aircraft.presetBaggageArmMeters}
          unit={units.centerOfGravity}
          onSave={(armMeters) => onChange({ type: 'baggageArm', armMeters })}
        />
      </div>
    </Card>
  </section>
</ScreenScaffold>

<style>
  section {
    margin-block-start: var(--space-5);
  }

  h2 {
    margin: 0 var(--space-1) var(--space-2);
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  .fields {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-5);
    padding: var(--space-4) var(--space-5) var(--space-5);
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }

  .unknown {
    margin: var(--space-4) var(--space-1) 0;
  }
</style>
