<script lang="ts">
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';

  import { resolve } from '$app/paths';

  import AsyncNumberField from './AsyncNumberField.svelte';
  import { m } from './paraglide/messages.js';
  import ScreenScaffold from './ScreenScaffold.svelte';
  import { convertAltitude } from './units';

  type Props = {
    arrivalReserve: number;
    altitudeUnit: AltitudeUnit;
    setArrivalReserve: (reserve: number) => Promise<void>;
  };

  let { arrivalReserve, altitudeUnit, setArrivalReserve }: Props = $props();
</script>

<ScreenScaffold
  backHref={resolve('/settings')}
  backLabel={m.back_to_settings()}
  title={m.glide_heading()}
>
  <AsyncNumberField
    label={`${m.arrival_reserve_label()} (${altitudeUnit})`}
    value={Math.round(convertAltitude(arrivalReserve, altitudeUnit))}
    min={0}
    onChange={(reserve) => setArrivalReserve(reserve / convertAltitude(1, altitudeUnit))}
    invalidMessage={m.arrival_reserve_invalid}
    errorMessage={m.arrival_reserve_save_failed}
  />
</ScreenScaffold>
