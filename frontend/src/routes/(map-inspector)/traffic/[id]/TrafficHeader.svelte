<script lang="ts">
  import type { Locale } from '#lib/protocol/generated/Locale.js';
  import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
  import type { TrafficStore } from '#lib/stores/traffic.svelte.js';

  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { formatTrafficId } from '#lib/traffic-id.js';
  import {
    formatTrafficAlarmLevel,
    formatTrafficType,
  } from '../../nearby/[latitude]/[longitude]/nearby-traffic';
  import FinPlate from './FinPlate.svelte';
  import TrafficReceiver from './TrafficReceiver.svelte';

  type Props = {
    id: string;
    /** The target with its last values, or `undefined` while it is not available. */
    target: PublishedTrafficTarget | undefined;
    /** The store that `target` comes from. */
    traffic: TrafficStore;
    locale: Locale;
    /** Shows only the plate and the first line, while the details are scrolled. */
    compact: boolean;
    /** Returns to the list. `undefined` hides the button. */
    onBack: (() => void) | undefined;
    onClose: () => void;
  };

  let { id, target, traffic, locale, compact, onBack, onClose }: Props = $props();

  /** The title, and then the names for the second line. */
  const [title, ...otherNames] = $derived.by(() => {
    if (!target) return [formatTrafficId(id)];
    let { competitionId, registration, pilot, aircraftModel } = target.identity;
    // Without a competition ID, the plate shows the registration.
    let otherRegistration = competitionId ? registration : undefined;
    if (!pilot && !aircraftModel) {
      return [aircraftTitle(target), otherRegistration ?? formatTrafficId(id)];
    }
    return [pilot, aircraftModel, otherRegistration].filter((name) => name !== undefined);
  });

  /** A target that left the traffic keeps its last values, which are no longer current. */
  const stale = $derived(target !== undefined && (target.stale || !traffic.current.has(id)));

  /** The level of a current FLARM warning, or `undefined` without one. */
  const warningLevel = $derived.by(() => {
    if (!target || stale) return undefined;
    let { alarmLevel } = target;
    return alarmLevel === 'none' || alarmLevel === 'unknown' ? undefined : alarmLevel;
  });

  /** The time of `traffic.now()`, which is not reactive, at the last refresh of the age. */
  let now = $state(0);
  $effect.pre(() => {
    void target;
    now = traffic.now();
    let clock = setInterval(() => (now = traffic.now()), 1000);
    return () => clearInterval(clock);
  });

  function aircraftTitle({ trafficType }: PublishedTrafficTarget): string {
    if (trafficType === 'unknown') return m.unknown_aircraft({}, { locale });
    return formatTrafficType(trafficType, locale);
  }
</script>

<SheetHeader {compact} back={onBack && { label: m.traffic_back(), onclick: onBack }} {onClose}>
  {#if target}
    <div class={['plate', { compact }]}><FinPlate {target} {warningLevel} /></div>
    {#if warningLevel}
      <span class="sr-only">
        {m.alarm_level_label({}, { locale })}
        {formatTrafficAlarmLevel(warningLevel, locale)}
      </span>
    {/if}
  {/if}
  <div class="identity">
    <h1 class={{ long: title.length > 17 }}>{title}</h1>
    {#if target && !compact}
      <p>
        {#if otherNames.length > 0}
          <span class="names">{otherNames.join(' · ')}</span>
        {/if}
        <TrafficReceiver
          ageSeconds={traffic.positionAgeSeconds(target, now)}
          source={target.source}
          {stale}
          {locale}
        />
      </p>
    {/if}
  </div>
</SheetHeader>

<style>
  .plate {
    margin-inline-end: var(--space-2);
  }

  .plate.compact {
    --fin-plate-height: 2.25rem;
  }

  .identity {
    flex: 1;
    min-width: 0;
  }

  h1,
  p {
    margin: 0;
  }

  h1,
  .names {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  h1 {
    font: 700 1.3125rem / 1.2 var(--font-ui);
  }

  /* A smaller text shows more of a long name. */
  h1.long {
    font-size: 1.0625rem;
  }

  p {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--color-text-muted);
    font: var(--text-row-detail);
  }
</style>
