<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { Navigation } from '#lib/protocol/generated/Navigation.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';

  import { resolve } from '$app/paths';

  import { navigationLabel } from '#lib/navigation.js';
  import { m } from '#lib/paraglide/messages.js';
  import { getLocale } from '#lib/paraglide/runtime.js';
  import { convertAltitude, convertDistance } from '#lib/units.js';

  type Props = {
    navigation: Navigation;
    units: UnitSettings;
    href?: ResolvedPathname;
    label?: string;
    compact?: boolean;
  };
  let {
    navigation,
    units,
    href = resolve('/navigation'),
    label = m.navigation_details(),
    compact = false,
  }: Props = $props();
  const guidance = $derived(navigation.guidance);
  const relative = $derived(guidance?.relativeBearingDegrees);
  // Near the target, the direction changes with each position error. The target of an AAT area is often at the glider.
  const hasDirection = $derived(guidance !== null && guidance.distanceMeters >= 50);
  const altitude = $derived(
    new Intl.NumberFormat(getLocale(), { maximumFractionDigits: 0, signDisplay: 'always' }),
  );
  const number = $derived(new Intl.NumberFormat(getLocale(), { maximumFractionDigits: 1 }));

  function formatReportAge(seconds: number): string {
    if (seconds >= 3600) return `${Math.floor(seconds / 3600)}h`;
    if (seconds >= 60) return `${Math.floor(seconds / 60)}m`;
    return `${Math.floor(seconds)}s`;
  }
</script>

<a {href} aria-label={label} class={{ compact, stale: guidance?.stale }}>
  {#if compact}<span
      aria-hidden="true"
      class={navigation.target.type === 'task'
        ? 'i-mdi-flag-checkered'
        : navigation.target.type === 'traffic'
          ? 'i-mdi-airplane'
          : navigation.target.type === 'waypoint'
            ? 'i-mdi-map-marker-outline'
            : 'i-mdi-rhombus-outline'}
    ></span>{/if}
  <strong>
    {navigationLabel(navigation)}
    {#if navigation.target.type === 'traffic'}
      {#if !navigation.traffic}<small class="report-age">(n/a)</small>
      {:else if navigation.traffic.stale}<small class="report-age">
          ({formatReportAge(navigation.traffic.ageSeconds)})
        </small>{/if}
    {/if}
  </strong>
  <span aria-label={relative == null ? m.navigation_true() : m.navigation_relative()}>
    {#if guidance && hasDirection}
      {#if relative == null}{Math.round(guidance.bearingDegrees) % 360}° T
      {:else}{relative <= 0 ? '◁' : ''}
        {Math.round(Math.abs(relative))}° {relative >= 0 ? '▷' : ''}{/if}
    {:else}–{/if}
  </span>
  <span>
    {guidance
      ? `${number.format(convertDistance(guidance.distanceMeters, units.distance))} ${units.distance}`
      : '–'}
  </span>
  {#if navigation.target.type === 'traffic'}
    <span
      aria-label={m.navigation_relative_altitude()}
      class={{ stale: navigation.traffic?.relativeAltitude?.stale }}
    >
      {navigation.traffic?.relativeAltitude
        ? `${altitude.format(convertAltitude(navigation.traffic.relativeAltitude.meters, units.altitude))} ${units.altitude}`
        : '–'}
    </span>
  {:else}
    <span aria-label={m.navigation_arrival()} class={{ stale: navigation.arrival?.stale }}>
      {navigation.arrival
        ? `${altitude.format(convertAltitude(navigation.arrival.marginMeters, units.altitude))} ${units.altitude}`
        : '–'}
    </span>
  {/if}
</a>

<style>
  a {
    font-family: var(--font-numeric);
    display: grid;
    grid-template-columns: minmax(0, 1fr) 5ch 7ch 9ch;
    gap: var(--space-3);
    align-items: center;
    padding: calc(var(--space-2) + var(--safe-area-top))
      calc(var(--space-3) + var(--safe-area-right)) var(--space-2)
      calc(var(--space-3) + var(--safe-area-left));
    background: var(--color-screen-surface);
    color: var(--color-text);
    text-decoration: none;
    min-height: 3rem;
    border-bottom: 1px solid var(--color-separator);
  }
  a.compact {
    grid-template-columns: 1em minmax(0, 1fr) 5ch 7ch 9ch;
    padding-top: var(--space-2);
    font-size: 0.875rem;
    gap: var(--space-2);
  }
  strong {
    font-family: var(--font-ui);
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small.report-age {
    display: inline;
    margin-left: var(--space-1);
    font: inherit;
    font-size: smaller;
  }
  span {
    white-space: nowrap;
  }
  strong ~ span {
    font-variant-numeric: tabular-nums;
    text-align: end;
  }
  .stale {
    color: var(--color-value-stale);
  }
</style>
