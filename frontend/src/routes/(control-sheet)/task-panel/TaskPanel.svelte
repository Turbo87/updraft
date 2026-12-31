<!--
@component
The sheet that shows the next point and the values of the open task. The arrows in its header go to the
previous and to the next point.

The arrows ignore taps for 600 ms after the sheet opens, after each tap, and after each change of the next
point. A second tap in turbulence, or a tap while the glider reaches the next point, then does not skip a
point.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { DerivedAltitudeInstruments } from '#lib/protocol/generated/DerivedAltitudeInstruments.js';
  import type { DistanceUnit } from '#lib/protocol/generated/DistanceUnit.js';
  import type { GpsInstruments } from '#lib/protocol/generated/GpsInstruments.js';
  import type { PublishedTask } from '#lib/protocol/generated/PublishedTask.js';
  import type { SpeedUnit } from '#lib/protocol/generated/SpeedUnit.js';
  import type { TaskTime } from '#lib/protocol/generated/TaskTime.js';
  import type { TaskValues } from '#lib/protocol/generated/TaskValues.js';
  import type { Quantity } from '#lib/quantity.js';

  import Button from '#lib/Button.svelte';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { altitudeQuantity, formatDisplayQuantity, speedQuantity } from '#lib/quantity.js';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { TapLock } from '#lib/tap-lock.js';
  import { distanceRange } from '#lib/task/distance-range.js';
  import { formatMinimumTime, timeLeftText } from '#lib/task/minimum-time.js';
  import { pointRole, pointSymbol } from '#lib/task/points.js';
  import {
    elapsedTimeText,
    requiredSpeedText,
    skippedPoints,
    startProblemTexts,
    taskSpeedText,
    taskTimeText,
    tooLowText,
  } from '#lib/task/progress.js';
  import { formatAltitude, formatArrivalHeight, formatDistance } from '#lib/units.js';
  import { pointName } from '../../task/free-point';

  type Props = {
    task: PublishedTask;
    values: TaskValues;
    distanceUnit: DistanceUnit;
    altitudeUnit: AltitudeUnit;
    speedUnit: SpeedUnit;
    altitude: DerivedAltitudeInstruments | null;
    gps: Pick<GpsInstruments, 'groundSpeedMetersPerSecond' | 'stale'> | null;
    /** Whether the task is the primary navigation target. */
    guiding: boolean;
    /** The next point and the last start can change, so the arrows must have no effect. */
    disabled?: boolean;
    /** Makes the point with this ID the next one. Rejects if this failed. */
    onSelect: (id: number) => Promise<unknown>;
    /** Makes the task the primary navigation target. Gives `false` or rejects if this failed. */
    onFly: () => Promise<boolean>;
    onEdit: () => void;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    onClose: () => void;
  };

  let {
    task,
    values,
    distanceUnit,
    altitudeUnit,
    speedUnit,
    altitude,
    gps,
    guiding,
    disabled = false,
    onSelect,
    onFly,
    onEdit,
    onCoveredArea,
    onClose,
  }: Props = $props();

  /** A line below a value. */
  type Line = { text: string; caution: boolean };

  /** A value with its name. Without a unit, the text is a dash, a time, a duration, or a word. */
  type NamedValue = {
    name: string;
    text: string;
    unit?: string;
    stale?: boolean;
    lines?: Line[];
  };

  const tapLock = new TapLock();
  let error = $state<string | null>(null);

  const isAat = $derived(task.rules.ruleSet === 'aat');
  const points = $derived(task.points);
  const flyable = $derived(points.length >= 2);
  /** Separate from the other values, so that a new position does not start this slow calculation again. */
  const range = $derived(distanceRange(points, task.zones));
  const next = $derived(points.findIndex(({ id }) => id === task.target));
  const finished = $derived(flyable && next < 0);
  const finish = $derived(task.progress.reached.at(-1) ?? null);
  const previousPoint = $derived(finished ? points.at(-1) : points[next - 1]);
  const nextPoint = $derived(next < 0 ? undefined : points[next + 1]);
  // A finish that the pilot selects stays the next point when it counts at once.
  const isReachedFinish = $derived(next === points.length - 1 && finish !== null);
  const showsResult = $derived(finished || isReachedFinish);
  const shownValues = $derived(flyable ? phaseValues() : []);
  /** The skipped points in the result. The value of the start tells when the start is one of them. */
  const notReached = $derived(
    showsResult
      ? skippedPoints(task)
          .filter((index) => index > 0)
          .map((index) => `${pointSymbol(index, points.length)} · ${pointName(points[index])}`)
      : [],
  );

  /** Returns the values of the present phase: before the start, on the task, or after the finish. */
  function phaseValues(): NamedValue[] {
    let { distanceMeters, remainingDistance, lastStart, timing } = values;
    let { minimumMinutes } = task.rules;
    let total = distanceValue(m.task_distance(), distanceMeters);
    let startProblems = startProblemTexts(values, altitudeUnit, speedUnit).map(warning);
    if (next === 0) {
      let start = { ...timeValue(m.task_last_start(), lastStart), lines: startProblems };
      let startValues = [start, ...limitedValues()];
      return isAat ? [...planValues(), ...startValues] : [...startValues, total];
    }

    let speed = speedValue(m.task_speed(), timing?.speedMetersPerSecond ?? null);
    if (showsResult) {
      let tooLow = values.belowMinimumFinishHeightMeters;
      let lines = tooLow === null ? [] : [warning(tooLowText(tooLow, altitudeUnit))];
      return [
        speed,
        durationValue(),
        { ...timeValue(m.task_start(), lastStart, m.task_no_start()), lines: startProblems },
        { ...timeValue(m.task_finish(), finish), lines },
        total,
      ];
    }

    let lastHour = speedValue(m.task_last_hour(), timing?.lastHourSpeedMetersPerSecond ?? null);
    if (isAat) {
      let secondsLeft = timing ? minimumMinutes * 60 - timing.elapsedSeconds : 0;
      let required = requiredValue(remainingDistance?.meters ?? null, secondsLeft);
      let timeLeft = { ...timeLeftValue(), lines: startProblems };
      return [timeLeft, remainingValue(), required, speed, lastHour, arrivalValue()];
    }
    let stale = timing?.stale;
    let missing = lastStart ? '–' : m.task_no_start();
    let sinceStart = timing ? elapsedTimeText(timing.elapsedSeconds, 'short') : missing;
    return [
      remainingValue(),
      arrivalValue(),
      speed,
      lastHour,
      { name: m.task_since_start(), text: sinceStart, stale, lines: startProblems },
    ];
  }

  /** Returns the plan of an AAT for its minimum time, with the distance range below its values. */
  function planValues(): NamedValue[] {
    let { minimumMinutes } = task.rules;
    let seconds = minimumMinutes * 60;
    let ends = [range.shortestMeters, range.longestMeters];
    let distances = ends.map((meters) => formatDistance(meters, distanceUnit));
    let speeds = ends.map((meters) => requiredSpeedText(meters, seconds, speedUnit));
    let total = distanceValue(m.task_distance(), values.distanceMeters);
    return [
      { name: m.task_minimum_time(), text: formatMinimumTime(minimumMinutes) },
      { ...total, lines: rangeLines(distances) },
      { ...requiredValue(values.distanceMeters, seconds), lines: rangeLines(speeds) },
    ];
  }

  /** Returns the line with both ends of a range, or none when they have the same text or an end has no text. */
  function rangeLines([shortest, longest]: (string | null)[]): Line[] {
    if (shortest === null || longest === null || shortest === longest) return [];
    return [{ text: `${shortest}–${longest}`, caution: false }];
  }

  /** Returns the time left of an AAT, or by how much the minimum time is over, such as `Minimum time +0:12`. */
  function timeLeftValue(): NamedValue {
    let { lastStart, timing } = values;
    if (!timing) return { name: m.task_time_left(), text: lastStart ? '–' : m.task_no_start() };
    let { elapsedSeconds, stale } = timing;
    let { minimumMinutes } = task.rules;
    let isOver = elapsedSeconds >= minimumMinutes * 60;
    let name = isOver ? m.task_minimum_time() : m.task_time_left();
    return { name, text: timeLeftText(minimumMinutes, elapsedSeconds), stale };
  }

  /** Returns the duration of the task, with a warning when it is shorter than the minimum time of an AAT. */
  function durationValue(): NamedValue {
    let name = m.task_duration();
    if (!values.timing) return { name, text: '–' };
    let { elapsedSeconds } = values.timing;
    let { minimumMinutes } = task.rules;
    let lines: Line[] = [];
    if (isAat && elapsedSeconds < minimumMinutes * 60) {
      let time = timeLeftText(minimumMinutes, elapsedSeconds);
      lines.push(warning(m.task_too_early({ time })));
    }
    return { name, text: elapsedTimeText(elapsedSeconds), lines };
  }

  /** Returns the present height and ground speed. A value without a limit for the start is left out. */
  function limitedValues(): NamedValue[] {
    let { maximumStartHeightMeters, maximumStartSpeedMetersPerSecond } = task.rules;
    let meters = altitude?.altitudeMslMeters ?? null;
    let metersPerSecond = gps?.groundSpeedMetersPerSecond ?? null;
    let shown: NamedValue[] = [];
    if (maximumStartHeightMeters !== undefined) {
      shown.push({
        ...altitudeValue(m.altitude_label(), meters),
        stale: altitude?.stale,
        lines: [limitLine(meters, maximumStartHeightMeters, altitudeQuantity(altitudeUnit))],
      });
    }
    if (maximumStartSpeedMetersPerSecond !== undefined) {
      let quantity = speedQuantity(speedUnit);
      shown.push({
        ...speedValue(m.infobox_ground_speed(), metersPerSecond),
        stale: gps?.stale,
        lines: [limitLine(metersPerSecond, maximumStartSpeedMetersPerSecond, quantity)],
      });
    }
    return shown;
  }

  /** Returns the line with a limit. It has the caution color while the value is above the limit. */
  function limitLine(value: number | null, maximum: number, quantity: Quantity): Line {
    let { unit } = quantity;
    let text = m.task_maximum({ value: formatDisplayQuantity(maximum, quantity), unit });
    return { text, caution: value !== null && value > maximum };
  }

  function warning(text: string): Line {
    return { text, caution: true };
  }

  function distanceValue(name: string, meters: number | null): NamedValue {
    if (meters === null) return { name, text: '–' };
    return { name, text: formatDistance(meters, distanceUnit), unit: distanceUnit };
  }

  function altitudeValue(name: string, meters: number | null): NamedValue {
    if (meters === null) return { name, text: '–' };
    return { name, text: formatAltitude(meters, altitudeUnit), unit: altitudeUnit };
  }

  function remainingValue(): NamedValue {
    let { meters = null, stale } = values.remainingDistance ?? {};
    return { ...distanceValue(m.task_remaining(), meters), stale };
  }

  function arrivalValue(): NamedValue {
    let name = m.arrival_label();
    if (!values.arrival) return { name, text: '–' };
    let { marginMeters, stale } = values.arrival;
    return {
      name,
      text: formatArrivalHeight(marginMeters, altitudeUnit),
      unit: altitudeUnit,
      stale,
    };
  }

  function speedValue(name: string, metersPerSecond: number | null): NamedValue {
    let stale = values.timing?.stale;
    if (metersPerSecond === null) return { name, text: '–', stale };
    return { name, text: taskSpeedText(metersPerSecond, speedUnit), unit: speedUnit, stale };
  }

  function requiredValue(meters: number | null, secondsLeft: number): NamedValue {
    let name = m.task_required_speed();
    let stale = values.timing?.stale;
    let text = meters === null ? null : requiredSpeedText(meters, secondsLeft, speedUnit);
    return text === null ? { name, text: '–', stale } : { name, text, unit: speedUnit, stale };
  }

  /** Shows `AM` and `PM` as a unit, so that a time needs less space. */
  function timeValue(name: string, time: TaskTime | null, missing = '–'): NamedValue {
    if (!time) return { name, text: missing };
    let [text, unit] = taskTimeText(time).split(/\s/);
    return { name, text, unit };
  }

  $effect(() => {
    void next;
    tapLock.lock();
  });

  async function select(event: MouseEvent, id: number) {
    if (tapLock.ignores(event)) return;
    tapLock.lock();
    error = null;
    try {
      await onSelect(id);
    } catch {
      error = m.task_failed();
    }
  }

  async function fly() {
    error = null;
    let saved = await onFly().catch(() => false);
    if (!saved) error = m.navigation_failed();
  }
</script>

{#snippet arrow(icon: string, label: string, point: { id: number } | undefined)}
  <button
    class="arrow"
    type="button"
    aria-label={label}
    disabled={disabled || !point}
    onclick={(event) => point && select(event, point.id)}
  >
    <span class={icon} aria-hidden="true"></span>
  </button>
{/snippet}

<MapSheet label={m.task_heading()} {onCoveredArea}>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader {compact} {onClose}>
      <div class="next">
        <div class="stepper">
          {@render arrow('i-mdi-chevron-left', m.task_previous_point(), previousPoint)}
          <div class="point" aria-live="polite">
            {#if next >= 0}
              {let role = $derived(pointRole(next, points.length, task.rules.ruleSet))}
              <p>{m.task_next_role({ role })}</p>
              <h2>{pointName(points[next])}</h2>
            {:else}
              <h2>{finished ? m.task_finished() : m.task_heading()}</h2>
            {/if}
          </div>
          {@render arrow('i-mdi-chevron-right', m.task_next_point(), nextPoint)}
        </div>
      </div>
    </SheetHeader>
  {/snippet}
  <div class="content">
    {#if notReached.length > 0}
      <p class="not-reached">{m.task_points_not_reached({ points: notReached.join(', ') })}</p>
    {/if}
    {#if shownValues.length > 0}
      <dl>
        {#each shownValues as { name, text, unit, stale, lines = [] } (name)}
          <div>
            <dt>{name}</dt>
            <dd class={{ stale }}>
              {text}
              {#if unit}<small>{unit}</small>{/if}
            </dd>
            {#each lines as { text, caution } (text)}
              <dd class={['line', { caution }]}>{text}</dd>
            {/each}
          </div>
        {/each}
      </dl>
    {/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <div class="actions">
      <Button size="large" variant="secondary" onclick={onEdit}>{m.task_edit()}</Button>
      {#if !guiding && next >= 0}<Button size="large" onclick={fly}>{m.task_fly()}</Button>{/if}
    </div>
  </div>
</MapSheet>

<style>
  .next {
    container-type: inline-size;
    flex: 1;
    min-width: 0;
  }

  .stepper {
    display: grid;
    grid-template-columns: 3.5rem minmax(0, 1fr) 3.5rem;
    gap: var(--space-2);
  }

  .point {
    align-self: center;
    min-width: 0;
    text-align: center;
  }

  .point p,
  h2 {
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .point p {
    color: var(--color-text-muted);
    font: 600 0.9375rem / 1.2 var(--font-ui);
  }

  h2 {
    font: 700 1.375rem / 1.2 var(--font-ui);
  }

  .arrow {
    display: grid;
    place-items: center;
    height: 3.5rem;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: var(--color-control-surface-raised);
    color: var(--color-text);
    font-size: 2.25rem;
    cursor: pointer;
    touch-action: manipulation;
  }

  .arrow:active:not(:disabled) {
    background: var(--color-action-secondary-surface-pressed);
  }

  .arrow:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }

  .arrow:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }

  /* With large text, the name has its own row below the arrows. */
  @container (max-width: 14rem) {
    .stepper {
      grid-template-columns: repeat(2, minmax(0, 3.5rem));
      justify-content: space-between;
    }

    .point {
      grid-row: 2;
      grid-column: 1 / -1;
      text-align: start;
    }

    .point p,
    h2 {
      overflow-wrap: anywhere;
      white-space: normal;
    }
  }

  .content {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-3);
    padding: var(--space-2) var(--space-4) var(--space-4);
  }

  /*
   * Three columns. They are smaller than a third, so that two times and a distance fit in a row of the side
   * panel on a small phone. A value that does not fit, for example with large text, starts a new row.
   */
  dl {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3) var(--space-2);
    margin: 0;
  }

  dl > div {
    flex: 0 0 28%;
    min-width: max-content;
  }

  dt {
    color: var(--color-text-muted);
    font: 600 0.9375rem / 1.2 var(--font-ui);
  }

  dd {
    margin: 0;
  }

  dt + dd {
    font: 700 1.625rem / 1.15 var(--font-numeric);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  small {
    color: var(--color-text-muted);
    font: 600 0.9375rem / 1 var(--font-numeric);
  }

  .stale,
  .stale small {
    color: var(--color-value-stale);
  }

  .not-reached,
  .line {
    font: 600 1.0625rem / 1.3 var(--font-ui);
  }

  .line {
    color: var(--color-text-muted);
  }

  .not-reached,
  .caution {
    color: var(--color-caution-text);
  }

  .not-reached {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .error {
    margin: 0;
    color: var(--color-error-text);
    font: var(--text-caption);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .actions > :global(button) {
    flex: 1 1 8rem;
    padding-inline: var(--space-1);
  }
</style>
