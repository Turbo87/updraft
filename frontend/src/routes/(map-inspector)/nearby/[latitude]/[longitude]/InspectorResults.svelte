<script lang="ts">
  import type { AirspaceFeature } from '#lib/airspace.js';
  import type { ClimbAverageMethod } from '#lib/protocol/generated/ClimbAverageMethod.js';
  import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
  import type { LatLon } from '#lib/protocol/generated/LatLon.js';
  import type { Locale } from '#lib/protocol/generated/Locale.js';
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
  import type { TrafficRecords } from '#lib/protocol/generated/TrafficRecords.js';
  import type { TrailEngineRun } from '#lib/protocol/generated/TrailEngineRun.js';
  import type { UnitSettings } from '#lib/protocol/generated/UnitSettings.js';
  import type { TrafficStore } from '#lib/stores/traffic.svelte.js';
  import type { WaypointArrival } from './arrivals.svelte';
  import type {
    InspectionResult,
    RetainedTraffic,
    WaypointInspectionResult,
  } from './inspection.svelte';

  import { m } from '#lib/paraglide/messages.js';
  import AirspaceRow from './AirspaceRow.svelte';
  import AreaRow from './AreaRow.svelte';
  import EngineRunRow from './EngineRunRow.svelte';
  import TrafficRow from './TrafficRow.svelte';
  import WaypointRow from './WaypointRow.svelte';

  type Props = {
    /** The selected position. */
    position: LatLon;
    task: Pick<PublishedTask, 'points' | 'zones'>;
    /** The indexes of the areas of the task at the position. */
    areas: number[];
    engineRuns: TrailEngineRun[];
    /** The UTC of the newest sample of the flight recording in Unix milliseconds. */
    now: number;
    waypoints: WaypointInspectionResult;
    /** The arrivals at the landable waypoints, by waypoint ID. */
    arrivals: ReadonlyMap<string, WaypointArrival>;
    airspaces: InspectionResult<AirspaceFeature>;
    traffic: InspectionResult<RetainedTraffic>;
    /** The store that the targets of `traffic` come from. */
    trafficStore: TrafficStore;
    /** The records with the colors of the buddies. */
    trafficRecords?: TrafficRecords;
    locale: Locale;
    ownship: GpsInstruments | null;
    units: UnitSettings;
    climbAverageMethod: ClimbAverageMethod;
  };

  let {
    position,
    task,
    areas,
    engineRuns,
    now,
    waypoints,
    arrivals,
    airspaces,
    traffic,
    trafficStore,
    trafficRecords = {},
    locale,
    ownship,
    units,
    climbAverageMethod,
  }: Props = $props();

  const sectionId = $props.id();

  // All results appear together, so that no row moves while the user taps it.
  const loading = $derived(
    waypoints.type === 'loading' || airspaces.type === 'loading' || traffic.type === 'loading',
  );
  const showWaypoints = $derived(
    waypoints.type === 'failed' || (waypoints.type === 'ready' && waypoints.items.length > 0),
  );
  const showAirspaces = $derived(airspaces.type === 'ready' && airspaces.items.length > 0);
  const showTraffic = $derived(traffic.type === 'ready' && traffic.items.length > 0);
</script>

{#if loading}
  <p class="status">{m.inspector_loading()}</p>
{:else if areas.length === 0 && engineRuns.length === 0 && !showWaypoints && !showAirspaces && !showTraffic}
  <div class="empty">
    <span aria-hidden="true" class="i-mdi-map-marker-off-outline empty-icon"></span>
    <p class="empty-title">{m.inspector_empty_title()}</p>
    <p class="status">{m.inspector_empty_detail()}</p>
  </div>
{:else}
  {#if areas.length > 0}
    <section aria-labelledby={`${sectionId}-task`}>
      <h2 id={`${sectionId}-task`}>{m.task_heading()}</h2>
      <ul>
        {#each areas as index (index)}
          <li><AreaRow {task} {index} /></li>
        {/each}
      </ul>
    </section>
  {/if}
  {#if engineRuns.length > 0}
    <section aria-labelledby={`${sectionId}-engine-runs`}>
      <h2 id={`${sectionId}-engine-runs`}>{m.engine_runs_heading()}</h2>
      <ul>
        {#each engineRuns as run (run.start)}
          <li><EngineRunRow {run} {now} /></li>
        {/each}
      </ul>
    </section>
  {/if}
  {#if showWaypoints}
    <section aria-labelledby={`${sectionId}-waypoints`}>
      <h2 id={`${sectionId}-waypoints`}>{m.waypoints_heading()}</h2>
      {#if waypoints.type === 'ready'}
        <ul>
          {#each waypoints.items as waypoint (waypoint.properties.id)}
            <li>
              <WaypointRow
                {waypoint}
                {ownship}
                arrival={arrivals.get(String(waypoint.properties.id))}
                {units}
              />
            </li>
          {/each}
        </ul>
      {:else}
        <p class="error" role="alert">{m.waypoint_load_failed()}</p>
      {/if}
    </section>
  {/if}
  {#if showAirspaces}
    <section aria-labelledby={`${sectionId}-airspaces`}>
      <h2 id={`${sectionId}-airspaces`}>{m.airspaces_heading()}</h2>
      {#if airspaces.type === 'ready'}
        <ul>
          {#each airspaces.items as airspace (airspace.properties.id)}
            <!-- TODO: Show the warning level (https://github.com/Turbo87/updraft/issues/679). -->
            <li><AirspaceRow {airspace} {position} altitudeUnit={units.altitude} {locale} /></li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}
  {#if showTraffic}
    <section aria-labelledby={`${sectionId}-traffic`}>
      <h2 id={`${sectionId}-traffic`}>{m.traffic_heading()}</h2>
      {#if traffic.type === 'ready'}
        <ul>
          {#each traffic.items as retained, index (index)}
            <li>
              <TrafficRow
                traffic={retained}
                {trafficStore}
                buddyColor={trafficRecords[retained.id]?.buddyColor}
                {ownship}
                {units}
                {climbAverageMethod}
                {locale}
              />
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}
{/if}

<style>
  p {
    margin: 0;
  }

  .status {
    padding: var(--space-5) var(--space-4);
    color: var(--color-text-muted);
    font: var(--text-body);
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 100%;
    padding: var(--space-6) var(--space-4);
    text-align: center;
  }

  .error {
    padding: 0 var(--space-4) var(--space-2);
    color: var(--color-error-text);
    font: var(--text-body);
  }

  .empty .status {
    padding: 0;
  }

  .empty-icon {
    margin-bottom: var(--space-2);
    color: var(--color-text-faint);
    font-size: 2.5rem;
  }

  .empty-title {
    font: var(--text-row-label);
  }

  section {
    padding-block-start: var(--space-4);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li + li {
    border-block-start: 1px solid var(--color-separator);
  }

  h2 {
    margin: 0 var(--space-4) var(--space-2);
    color: var(--color-text-muted);
    font: var(--text-section-title);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
</style>
