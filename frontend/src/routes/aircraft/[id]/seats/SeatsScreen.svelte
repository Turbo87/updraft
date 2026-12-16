<script lang="ts">
  import type { AircraftChange } from '#lib/protocol/generated/AircraftChange.js';
  import type { PublishedAircraft } from '#lib/protocol/generated/PublishedAircraft.js';
  import type { SeatLayout } from '#lib/protocol/generated/SeatLayout.js';

  import { resolve } from '$app/paths';

  import { aircraftRegistration } from '#lib/aircraft-label.js';
  import { m } from '#lib/paraglide/messages.js';
  import RadioList from '#lib/RadioList.svelte';
  import ScreenScaffold from '#lib/ScreenScaffold.svelte';
  import { seatsLabel } from '../../seats-label.js';

  type Props = {
    aircraft: PublishedAircraft;
    onChange: (change: AircraftChange) => Promise<void>;
  };

  const name = $props.id();
  const LAYOUTS: SeatLayout[] = ['one', 'tandem', 'sideBySide'];

  let { aircraft, onChange }: Props = $props();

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
  backHref={resolve('/aircraft/[id]', { id: aircraft.id })}
  backLabel={m.back_to_aircraft()}
  title={m.seats_heading()}
  subtitle={aircraftRegistration(aircraft)}
>
  <RadioList
    {name}
    legend={m.seats_heading()}
    hideLegend
    {options}
    value={selected}
    disabled={pending !== null}
    {...failed && { error: m.aircraft_change_failed() }}
    onChange={(seats) => void select(seats)}
  />
  {#if aircraft.seats === null}<p>{m.seats_unknown_hint()}</p>{/if}
</ScreenScaffold>

<style>
  p {
    margin: var(--space-4) var(--space-1) 0;
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }
</style>
