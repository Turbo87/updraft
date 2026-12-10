<script lang="ts">
  import type { AirspaceLimit } from '#lib/airspace.js';
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';

  import { formatAirspaceLimit } from '#lib/airspace.js';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    upper: AirspaceLimit;
    lower: AirspaceLimit;
    altitudeUnit: AltitudeUnit;
  };

  let { upper, lower, altitudeUnit }: Props = $props();
</script>

<span class="airspace-limits">
  <span>
    <span class="sr-only">{m.upper_limit_label()}</span>
    <span>{formatAirspaceLimit(upper, altitudeUnit)}</span>
  </span>
  <span class="rule" aria-hidden="true"></span>
  <span>
    <span class="sr-only">{m.lower_limit_label()}</span>
    <span>{formatAirspaceLimit(lower, altitudeUnit)}</span>
  </span>
</span>

<style>
  .airspace-limits {
    display: flex;
    flex: none;
    flex-direction: column;
    align-items: center;
    font: 600 0.9375rem / 1.25 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }

  .rule {
    align-self: stretch;
    height: 1px;
    margin-block: 2px;
    background: var(--color-border-strong);
  }
</style>
