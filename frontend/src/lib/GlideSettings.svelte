<script lang="ts">
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { TimeReserve } from '#lib/protocol/generated/TimeReserve.js';

  import { resolve } from '$app/paths';

  import AsyncNumberField from './AsyncNumberField.svelte';
  import { m } from './paraglide/messages.js';
  import ScreenScaffold from './ScreenScaffold.svelte';
  import { convertAltitude } from './units';

  type Props = {
    arrivalReserve: number;
    altitudeUnit: AltitudeUnit;
    setArrivalReserve: (reserve: number) => Promise<void>;
    timeReserve: TimeReserve;
    setTimeReserve: (reserve: TimeReserve) => Promise<void>;
  };

  let { arrivalReserve, altitudeUnit, setArrivalReserve, timeReserve, setTimeReserve }: Props =
    $props();
</script>

<ScreenScaffold
  backHref={resolve('/settings')}
  backLabel={m.back_to_settings()}
  title={m.glide_heading()}
>
  <div class="settings">
    <AsyncNumberField
      label={`${m.arrival_reserve_label()} (${altitudeUnit})`}
      value={Math.round(convertAltitude(arrivalReserve, altitudeUnit))}
      min={0}
      onChange={(reserve) => setArrivalReserve(reserve / convertAltitude(1, altitudeUnit))}
      invalidMessage={m.arrival_reserve_invalid}
      errorMessage={m.arrival_reserve_save_failed}
    />
    <AsyncNumberField
      label={m.time_reserve_label()}
      description={m.time_reserve_description()}
      value={timeReserve}
      min={0}
      max={30}
      step={1}
      onChange={setTimeReserve}
      invalidMessage={m.time_reserve_invalid}
      errorMessage={m.time_reserve_save_failed}
    />
  </div>
</ScreenScaffold>

<style>
  .settings {
    display: grid;
    gap: var(--space-5);
  }
</style>
