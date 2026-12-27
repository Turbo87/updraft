<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { UpdraftClient } from '#lib/client/index.js';
  import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
  import type { EnteredValues } from '#lib/protocol/generated/EnteredValues.js';
  import type { PublishedTrafficTarget } from '#lib/protocol/generated/PublishedTrafficTarget.js';
  import type { TrafficUpdate } from '#lib/protocol/generated/TrafficUpdate.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import type { SourcedValues } from './entered-fields';
  import type { WeglideData } from './weglide-data.svelte';

  import { onMount } from 'svelte';

  import { HISTORY_MILLISECONDS } from '#lib/map/traffic-trail.js';
  import { climbsInThermals } from '#lib/map/traffic.js';
  import { m } from '#lib/paraglide/messages.js';
  import SwitchRow from '#lib/SwitchRow.svelte';
  import { formatTrafficId } from '#lib/traffic-id.js';
  import AltitudeGraph from './AltitudeGraph.svelte';
  import BuddyColors from './BuddyColors.svelte';
  import EditTraffic from './EditTraffic.svelte';
  import FlightFacts from './FlightFacts.svelte';
  import { PositionAge } from './position-age.svelte';
  import { recordedAltitudes } from './recorded-altitudes';
  import { TargetAltitudes } from './target-altitudes.svelte';
  import { TerrainElevation } from './terrain-elevation.svelte';
  import TrafficValues from './TrafficValues.svelte';
  import WeglideLink from './WeglideLink.svelte';

  type OwnAircraft = {
    /** Whether the target is marked as the own aircraft. */
    marked: boolean;
    onChange: (marked: boolean) => Promise<void>;
  };

  type Entered = {
    /** The stored values, or `undefined` for an aircraft without a record. */
    values: EnteredValues | undefined;
    onSave: (values: EnteredValues) => Promise<void>;
  };

  type Props = {
    id: string;
    client: UpdraftClient;
    traffic: TrafficStore;
    units: UnitSettings;
    climbAverageMethod: ClimbAverageMethod;
    /**
     * Receives the target with its last values, also after it leaves the traffic. `undefined` while
     * the traffic loads and for a target that is not in the traffic when the details open.
     */
    selected?: PublishedTrafficTarget;
    /** The buddy colors. `undefined` hides them for a target that cannot be a buddy. */
    buddy?: Omit<ComponentProps<typeof BuddyColors>, 'name'>;
    /** The data from the pilot. `undefined` hides the edit row for a target that cannot have it. */
    entered?: Entered;
    /** The "This is me" switch. `undefined` hides it. */
    ownAircraft?: OwnAircraft;
    /** The data from WeGlide. `undefined` hides it and its placeholders. */
    weglide?: Pick<WeglideData, 'glider' | 'picture' | 'loading' | 'flightTrack'>;
  };

  let {
    id,
    client,
    traffic,
    units,
    climbAverageMethod,
    selected = $bindable(),
    buddy,
    entered,
    ownAircraft,
    weglide,
  }: Props = $props();

  /**
   * The latest state of the target. The store finds the age of a target by its object identity, so
   * this must not be a proxy.
   */
  let target = $state.raw<PublishedTrafficTarget>();
  const available = $derived(traffic.current.has(id));
  const stale = $derived(target?.stale || !available);
  const inputs = { traffic: () => traffic, target: () => target };
  const positionAge = new PositionAge(inputs);
  const targetAltitudes = new TargetAltitudes();
  const terrainElevation = new TerrainElevation({ client: () => client, ...inputs });

  /** The received values for the edit form, with the pilot from WeGlide if they have none. */
  const received = $derived.by((): SourcedValues => {
    let name = weglide?.glider?.pilot?.name;
    if (!name) return target?.received ?? {};
    return { pilot: { text: name, source: 'weglide' }, ...target?.received };
  });

  /** The altitudes from WeGlide before the first received one. */
  const earlierAltitudes = $derived.by(() => {
    let track = weglide?.flightTrack;
    let { first } = targetAltitudes;
    return track && first ? recordedAltitudes(track.recordedAltitudes, first) : [];
  });

  /** The values of the altitude graph, or `undefined` with fewer than two altitudes in its time. */
  const graph = $derived.by(() => {
    let { old, seconds } = positionAge;
    if (!target || seconds === null) return undefined;
    // The graph ends now, or at the last contact of an old target.
    let end = target.positionTimeMilliseconds + (old ? 0 : seconds * 1000);
    let start = end - HISTORY_MILLISECONDS;
    let altitudes = [...earlierAltitudes, ...targetAltitudes.current].filter(
      ({ milliseconds }) => milliseconds >= start,
    );
    return altitudes.length < 2
      ? undefined
      : { altitudes, end, lostSeconds: old ? seconds : null, colored: climbsInThermals(target) };
  });

  $effect.pre(() => {
    selected = target;
  });

  function handleTrafficUpdate(
    _update: TrafficUpdate,
    currentTargets: ReadonlyMap<string, PublishedTrafficTarget>,
  ) {
    target = currentTargets.get(id) ?? target;
    targetAltitudes.update(traffic.trails, id);
  }

  onMount(() => {
    target = traffic.current.get(id);
    targetAltitudes.update(traffic.trails, id);
    let unsubscribe = traffic.subscribe(handleTrafficUpdate);
    return () => {
      unsubscribe();
      selected = undefined;
    };
  });
</script>

<div class="details">
  {#if !traffic.initialized}
    <p>{m.traffic_details_loading()}</p>
  {:else if !target}
    <p>{m.traffic_not_found()}</p>
  {:else}
    {let flight = $derived(weglide?.glider?.flight)}
    {#if graph}
      <div class={['graph', weglide && (flight || weglide.loading ? 'with-flight' : 'tall')]}>
        <!-- The store changes the array of the ownship. The graph reads it again with each new end. -->
        <AltitudeGraph
          {...graph}
          ownship={traffic.trails.ownshipAltitudes}
          stale={stale || target.altitudeMslMeters === null}
          altitudeUnit={units.altitude}
          verticalSpeedUnit={units.verticalSpeed}
        />
      </div>
    {/if}
    {#if flight}
      <FlightFacts {flight} {units} />
    {:else if weglide && (weglide.loading || !graph)}
      <div class={['flight-space', { placeholder: weglide.loading }]}></div>
    {/if}
    {let { competitionId, registration, frequency } = $derived(target.identity)}
    {let name = $derived(competitionId ?? registration ?? formatTrafficId(id))}
    {#if buddy}<BuddyColors {...buddy} {name} />{/if}
    {#if entered?.values?.note}<p class="note">{entered.values.note}</p>{/if}
    {#if frequency}
      <dl class="frequency">
        <dt class="sr-only">{m.frequency_label()}</dt>
        <dd>
          <span class="i-mdi-radio-handheld icon" aria-hidden="true"></span>
          <span>{frequency} <span class="unit">MHz</span></span>
        </dd>
      </dl>
    {/if}
    {#if !traffic.isFromBeforeSeek(target)}
      <TrafficValues
        {target}
        terrainElevation={terrainElevation.meters}
        {stale}
        old={positionAge.old}
        {units}
        {climbAverageMethod}
      />
    {/if}
    {#if weglide}
      {let pilot = $derived(weglide.glider?.pilot ?? null)}
      {#if pilot || flight}
        <WeglideLink radioId={id} {pilot} picture={weglide.picture} />
      {:else if weglide.loading}
        <div class="link-space placeholder"></div>
      {/if}
    {/if}
    {#if entered}
      <!-- The core publishes no new names of a target that left the traffic. -->
      <EditTraffic
        {name}
        entered={entered.values}
        {received}
        disabled={!available}
        onSave={entered.onSave}
      />
    {/if}
    <div class="rows">
      <dl>
        <div>
          <dt>{m.traffic_receiver_label()}</dt>
          <dd>{target.source === 'ogn' ? 'WeGlide Live' : 'FLARM'}</dd>
        </div>
        <div>
          <dt>{m.traffic_id_label()}</dt>
          <dd class="numeric">{formatTrafficId(id)}</dd>
        </div>
      </dl>
      {#if ownAircraft}
        {let { marked, onChange } = $derived(ownAircraft)}
        <div class="switch">
          <SwitchRow
            label={m.own_aircraft_label()}
            description={marked ? m.own_aircraft_hidden() : m.own_aircraft_description()}
            checked={marked}
            {onChange}
          />
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .details {
    /* The flight and the link have the same space while they load, so they do not move the other parts. */
    --graph-height-with-flight: min(7.625rem, 15.6vh);
    --flight-facts-height: 3.375rem;
    --weglide-link-height: 3.75rem;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4) var(--space-6);
  }

  /* The graph starts at the edge of the sheet. */
  .graph {
    --altitude-graph-height: min(11.25rem, 23vh);
    margin-inline: calc(-1 * var(--space-4));
  }

  .graph.with-flight {
    --altitude-graph-height: var(--graph-height-with-flight);
  }

  /* Without a flight, the graph also uses its space. */
  .graph.tall {
    --altitude-graph-height: calc(
      var(--graph-height-with-flight) + var(--space-2) + var(--flight-facts-height)
    );
  }

  .flight-space {
    height: var(--flight-facts-height);
  }

  .link-space {
    height: var(--weglide-link-height);
  }

  .placeholder {
    border-radius: var(--radius-card);
    background: var(--color-control-surface-raised);
    opacity: 0.5;
  }

  p,
  dl,
  dd {
    margin: 0;
  }

  p {
    color: var(--color-text-muted);
    font: var(--text-body);
  }

  .note {
    padding-block: var(--space-1);
    color: var(--color-text);
    font: var(--text-row-detail);
    overflow-wrap: anywhere;
  }

  .frequency dd {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-height: var(--target-min);
    color: var(--color-value-text);
    font: var(--text-value-sm);
    font-size: 1.625rem;
    font-variant-numeric: tabular-nums;
  }

  .icon {
    flex: none;
    width: 1.375rem;
    height: 1.375rem;
    color: var(--color-text-muted);
  }

  .unit {
    color: var(--color-text-muted);
    font-size: 0.6em;
    font-weight: 600;
  }

  .rows {
    display: grid;
    gap: 2px;
    overflow: hidden;
    border-radius: var(--radius-card);
  }

  .rows dl {
    display: grid;
    gap: 2px;
  }

  .rows dl > div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: 2.75rem;
    padding: var(--space-2) var(--space-3);
  }

  .rows dl > div,
  .switch {
    background: var(--color-control-surface-raised);
  }

  .switch {
    --switch-row-inset: var(--space-3);
    /* The default border has the same color as this surface in the dark theme. */
    --checkbox-border: var(--color-text-muted);
  }

  .rows dt {
    font: var(--text-row-label);
  }

  .rows dd {
    color: var(--color-normal-text);
    font: var(--text-row-detail);
  }

  .rows .numeric {
    font-family: var(--font-numeric);
    font-weight: 600;
  }
</style>
