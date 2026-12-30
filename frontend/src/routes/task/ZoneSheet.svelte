<!--
@component
The sheet that changes the type and the values of the zone of a point. It replaces `PointSheet` while it
is open.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { RuleSetZones } from '#lib/protocol/generated/RuleSetZones.js';
  import type { TaskPoint } from '#lib/protocol/generated/TaskPoint.js';
  import type { Zone } from '#lib/protocol/generated/Zone.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';
  import type { ZoneType } from '#lib/task/zone-types.js';

  import InlineChoiceGroup from '#lib/InlineChoiceGroup.svelte';
  import { zoneAxis } from '#lib/map/task-zones.js';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { pointRole } from '#lib/task/points.js';
  import {
    withBearing,
    withOuterLimit,
    withoutOuterLimit,
    zoneOfType,
    zoneType,
  } from '#lib/task/zone-types.js';
  import {
    isCylinder,
    zoneLength,
    zoneOf,
    zoneRole,
    zonesMatch,
    zoneText,
  } from '#lib/task/zones.js';
  import FailureNotice from './FailureNotice.svelte';
  import { pointName } from './free-point';
  import HistoryButtons from './HistoryButtons.svelte';
  import PointBadge from './PointBadge.svelte';
  import ZoneDrawing from './ZoneDrawing.svelte';
  import ZoneValueField from './ZoneValueField.svelte';

  type Props = {
    /** The ID of a point of `taskEditor`. */
    id: TaskPoint['id'];
    /** The zones of the rule set. */
    zones: RuleSetZones;
    /** Has the points with the changes that the core has not published yet. */
    taskEditor: TaskEditor;
    /** See `FailureNotice`. */
    onSave?: () => void;
    /** See `FailureNotice`. */
    saving?: boolean;
    size: SheetSize;
    /** Whether the sheet has the buttons for undo and redo. */
    showsHistory?: boolean;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    /** Runs when the pilot starts to type in a field. */
    onFocus: () => void;
    /** Gives the point the zone of the rule set. */
    onReset: () => void;
    /** Returns to the details of the point. */
    onBack: () => void;
    onClose: () => void;
  };

  let {
    id,
    zones,
    taskEditor,
    onSave,
    saving,
    size = $bindable(),
    showsHistory = false,
    onCoveredArea,
    onFocus,
    onReset,
    onBack,
    onClose,
  }: Props = $props();

  /** The usual sizes in km and angles in degrees. */
  const SIZES = [0.5, 1, 2, 3, 5, 10, 15, 20, 25, 30, 40, 50, 75, 100, 150, 200];
  const INNER_SIZES = [0, 0.5, 1, 2, 3, 5, 10, 20];
  const ANGLES = [30, 45, 60, 90, 120, 150, 180, 270, 360];
  const BEARINGS = Array.from({ length: 36 }, (_, index) => index * 10);

  /**
   * The limits of the core in km. A line also has at least 0.1 km, because the limits of the core are for
   * one half.
   */
  const MIN_SIZE = 0.1;
  const MAX_LENGTH = 100;
  const MAX_RADIUS = 200;
  const MAX_INNER_RADIUS = 50;
  /** The largest angle that is not a full circle, in full degrees. */
  const MAX_SECTOR_ANGLE = 359;

  const points = $derived(taskEditor.points);
  const index = $derived(points.findIndex((point) => point.id === id));
  const point = $derived(points[index]);
  const role = $derived(zoneRole(index, points.length));
  const zone = $derived(zoneOf(point, index, points.length, zones));
  const ruleZone = $derived(zones[role]);
  const isArea = $derived(taskEditor.rules.ruleSet === 'aat' && role === 'turnpoint');

  /**
   * Whether the page stays "Custom", also when the zone gets the values of another type. The rows would
   * otherwise change below the finger, for example with the step from 60° to 90°.
   */
  let isCustom = $state(false);
  const type = $derived(isCustom && !zone.line ? 'custom' : zoneType(zone, { isArea }));
  const types = $derived<{ value: ZoneType; label: string }[]>([
    { value: 'cylinder', label: m.task_zone_cylinder() },
    ...(role === 'turnpoint' ? [] : [{ value: 'line' as const, label: m.task_zone_line() }]),
    isArea
      ? { value: 'sector', label: m.task_zone_sector() }
      : { value: 'keyhole', label: m.task_zone_keyhole() },
    { value: 'custom', label: m.task_zone_custom() },
  ]);
  const outerLimits = $derived([
    { value: 'yes' as const, label: m.task_zone_outer_limit_yes() },
    { value: 'no' as const, label: m.task_zone_outer_limit_no() },
  ]);
  const directions = $derived([
    { value: 'legs' as const, label: m.task_zone_direction_legs() },
    { value: 'fixed' as const, label: m.task_zone_direction_fixed() },
  ]);
  const distanceEnds = $derived([
    { value: 'edge' as const, label: m.task_zone_distance_edge() },
    { value: 'center' as const, label: m.task_zone_distance_center() },
  ]);

  // The inner radius is at least 1 m smaller than the outer one. In km, the difference would have a
  // rounding error.
  const minOuterRadius = $derived(Math.max(MIN_SIZE, (zone.r2Meters + 1) / 1000));
  const maxInnerRadius = $derived(
    Math.min(MAX_INNER_RADIUS, ((zone.r1Meters ?? Infinity) - 1) / 1000),
  );
  /** A sector of 360° would be a cylinder, and without an outer limit, it would be the whole Earth. */
  const maxAngle = $derived(type === 'sector' || zone.r1Meters === null ? MAX_SECTOR_ANGLE : 360);

  /** Changes the zone, but not the type on the page. */
  function change(values: Partial<Zone>) {
    isCustom = type === 'custom';
    taskEditor.setZone(point, { ...zone, ...values });
  }

  function selectType(type: ZoneType) {
    isCustom = type === 'custom';
    let next = zoneOfType(type, zone, { ruleZone, isArea });
    if (next !== zone) taskEditor.setZone(point, next);
  }

  function selectDirection(direction: 'legs' | 'fixed') {
    if (direction === 'legs') return change({ style: 'symmetrical', a12Degrees: 0 });
    // Without another place in the task, the zone has no direction yet.
    let bearing = Math.round(zoneAxis(points, index, zone) ?? 0);
    change(withBearing(zone, bearing));
  }

  function reset() {
    isCustom = false;
    onReset();
  }

  function meters(kilometers: number): number {
    return Math.round(kilometers * 1000);
  }
</script>

{#snippet radius(label: string, min: number)}
  {#if zone.r1Meters !== null}
    <ZoneValueField
      {label}
      unit="km"
      value={zone.r1Meters / 1000}
      {min}
      max={MAX_RADIUS}
      steps={SIZES}
      onChange={(radius) => change({ r1Meters: meters(radius) })}
      {onFocus}
    />
  {/if}
{/snippet}

{#snippet angle(label: string)}
  <ZoneValueField
    {label}
    unit="°"
    value={2 * zone.a1Degrees}
    min={1}
    max={maxAngle}
    steps={ANGLES}
    onChange={(angle) => change({ a1Degrees: angle / 2 })}
    {onFocus}
  />
{/snippet}

{#snippet innerSize(label: string, min: number)}
  <ZoneValueField
    {label}
    unit="km"
    value={zone.r2Meters / 1000}
    {min}
    max={maxInnerRadius}
    steps={INNER_SIZES}
    onChange={(radius) => change({ r2Meters: meters(radius) })}
    {onFocus}
  />
{/snippet}

{#snippet outerLimit()}
  <div class="choice">
    <InlineChoiceGroup
      name="zone-outer-limit"
      legend={m.task_zone_outer_limit()}
      legendPosition="beside"
      options={outerLimits}
      value={zone.r1Meters === null ? 'no' : 'yes'}
      onChange={(limit) => change(limit === 'no' ? withoutOuterLimit(zone) : withOuterLimit(zone))}
    />
  </div>
{/snippet}

{#snippet direction()}
  <div class="choice">
    <InlineChoiceGroup
      name="zone-direction"
      legend={m.task_zone_direction()}
      legendPosition="beside"
      options={directions}
      value={zone.style === 'fixed' ? 'fixed' : 'legs'}
      onChange={selectDirection}
    />
  </div>
  {#if zone.style === 'fixed'}
    <ZoneValueField
      label={m.task_zone_bearing()}
      detail={m.task_zone_bearing_hint()}
      unit="°"
      value={(zone.a12Degrees + 180) % 360}
      min={0}
      max={360}
      steps={BEARINGS}
      wraps
      onChange={(bearing) => change(withBearing(zone, bearing))}
      {onFocus}
    />
  {/if}
{/snippet}

<!--
  The header has no space for these buttons next to a long name. Below the values, an undo would move them,
  because each type has other rows.
-->
{#snippet history()}
  <div class="history"><HistoryButtons {taskEditor} /></div>
{/snippet}

<MapSheet
  label={m.task_zone()}
  bind:size
  {onCoveredArea}
  actions={showsHistory && taskEditor.hasSteps ? history : undefined}
>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader {compact} back={{ label: m.back(), onclick: onBack }} {onClose}>
      <PointBadge {index} count={points.length} />
      <div class="identity">
        <span class="sr-only">{pointRole(index, points.length, taskEditor.rules.ruleSet)}</span>
        <h1>{pointName(point)}</h1>
        <p>{zoneText(zone)}</p>
      </div>
    </SheetHeader>
  {/snippet}

  <FailureNotice rejected={taskEditor.failed} {onSave} {saving} />
  <div class="types">
    <InlineChoiceGroup
      name="zone-type"
      legend={m.task_type()}
      legendPosition="hidden"
      options={types}
      value={type}
      onChange={selectType}
    >
      {#snippet drawing(type)}<ZoneDrawing {type} />{/snippet}
    </InlineChoiceGroup>
  </div>

  {#if type === 'line' && zone.r1Meters !== null}
    <ZoneValueField
      label={m.task_zone_length()}
      detail={m.task_zone_sides({ length: zoneLength(zone.r1Meters) })}
      unit="km"
      value={zone.r1Meters / 500}
      min={MIN_SIZE}
      max={MAX_LENGTH}
      steps={SIZES}
      onChange={(length) => change({ r1Meters: meters(length) / 2 })}
      {onFocus}
    />
  {:else if type === 'cylinder' && zone.r1Meters !== null}
    <ZoneValueField
      label={m.task_zone_radius()}
      unit="km"
      value={zone.r1Meters / 1000}
      min={MIN_SIZE}
      max={MAX_RADIUS}
      steps={SIZES}
      onChange={(radius) => change({ r1Meters: meters(radius), r2Meters: 0, a2Degrees: 0 })}
      {onFocus}
    />
  {:else if type === 'keyhole'}
    {@render outerLimit()}
    {@render radius(m.task_zone_radius(), minOuterRadius)}
    {@render innerSize(m.task_zone_inner_cylinder(), MIN_SIZE)}
  {:else if type === 'sector'}
    {@render radius(m.task_zone_radius(), MIN_SIZE)}
    {@render angle(m.task_zone_angle())}
    {@render direction()}
  {:else if type === 'custom'}
    {#if !isArea}{@render outerLimit()}{/if}
    {@render radius(m.task_zone_outer_radius(), minOuterRadius)}
    {@render angle(m.task_zone_outer_angle())}
    {@render innerSize(m.task_zone_inner_radius(), 0)}
    {#if zone.r2Meters > 0}
      <ZoneValueField
        label={m.task_zone_inner_angle()}
        unit="°"
        value={2 * zone.a2Degrees}
        min={0}
        max={360}
        steps={[0, ...ANGLES]}
        onChange={(angle) => change({ a2Degrees: angle / 2 })}
        {onFocus}
      />
    {/if}
    {@render direction()}
  {/if}

  {#if role === 'finish' && !zone.line && isCylinder(zone)}
    <div class="choice">
      <InlineChoiceGroup
        name="zone-distance"
        legend={m.task_zone_distance()}
        legendPosition="beside"
        options={distanceEnds}
        value={zone.distanceToEdge ? 'edge' : 'center'}
        onChange={(end) => change({ distanceToEdge: end === 'edge' })}
      />
    </div>
  {/if}

  {#if !zonesMatch(zone, ruleZone)}
    <button class="reset" type="button" onclick={reset}>
      <span class="i-mdi-restore" aria-hidden="true"></span>
      {m.task_zone_reset()}
    </button>
  {/if}
</MapSheet>

<style>
  .identity {
    flex: 1;
    min-width: 0;
    margin-inline-start: var(--space-2);
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font: var(--text-row-label);
    overflow-wrap: anywhere;
  }

  p {
    color: var(--color-text-muted);
    font: var(--text-caption);
  }

  .types {
    padding: var(--space-3) var(--space-5) var(--space-2);
  }

  /* The options are in line with the rows of `StepperRow`. */
  .choice {
    padding: var(--space-2) var(--space-5);
  }

  .reset {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    width: 100%;
    min-height: var(--target-min);
    border: 0;
    background: transparent;
    color: var(--color-link);
    font: var(--text-button);
    cursor: pointer;
  }

  .reset:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  .reset span {
    font-size: 1.5rem;
  }

  .history {
    display: flex;
    justify-content: flex-end;
  }
</style>
