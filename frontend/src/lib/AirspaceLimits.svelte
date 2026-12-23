<script lang="ts">
  import type { AirspaceLimit } from '#lib/airspace.js';
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';

  import { formatAirspaceLimit } from '#lib/airspace.js';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    upper: AirspaceLimit;
    lower: AirspaceLimit;
    altitudeUnit: AltitudeUnit;
    /** Uses large type, for the airspace details. */
    large?: boolean;
  };

  let { upper, lower, altitudeUnit, large = false }: Props = $props();
</script>

<span class={['airspace-limits', { large }]}>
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

  .large {
    min-width: 5.5rem;
    font: 700 1.25rem / 1.25 var(--font-numeric);
    font-variant-numeric: tabular-nums;
  }

  .rule {
    align-self: stretch;
    height: 1px;
    margin-block: 2px;
    background: var(--color-border-strong);
  }

  .large .rule {
    height: 2px;
    margin-inline: var(--space-2);
    background: var(--color-text-muted);
  }
</style>
