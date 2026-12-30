<!--
@component
The sheet that selects the type of the task, the default zones of a racing task, the minimum time of an AAT, and
the limits for the start and the finish. It replaces `TaskSheet` while it is open.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import type { AltitudeUnit } from '#lib/protocol/generated/AltitudeUnit.js';
  import type { RuleSet } from '#lib/protocol/generated/RuleSet.js';
  import type { SpeedUnit } from '#lib/protocol/generated/SpeedUnit.js';
  import type { SheetSize } from '#lib/sheet-sizes.js';
  import type { TaskEditor } from '#lib/stores/task-editor.svelte.js';

  import InlineChoiceGroup from '#lib/InlineChoiceGroup.svelte';
  import MapSheet from '#lib/MapSheet.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import { altitudeQuantity, speedQuantity } from '#lib/quantity.js';
  import RadioList from '#lib/RadioList.svelte';
  import SheetHeader from '#lib/SheetHeader.svelte';
  import { LIMIT_FIELDS, RACING_ZONE_NAMES } from '#lib/task/rules.js';
  import FailureNotice from './FailureNotice.svelte';
  import HistoryButtons from './HistoryButtons.svelte';
  import LimitField from './LimitField.svelte';
  import MinimumTimeStepper from './MinimumTimeStepper.svelte';

  type Props = {
    /** Has the rules with the changes that the core has not published yet. */
    taskEditor: TaskEditor;
    altitudeUnit: AltitudeUnit;
    speedUnit: SpeedUnit;
    /** See `FailureNotice`. */
    onSave?: () => void;
    /** See `FailureNotice`. */
    saving?: boolean;
    size: SheetSize;
    /** Whether the sheet has the buttons for undo and redo. */
    showsHistory?: boolean;
    /** Receives the screen area that the sheet covers. See `MapSheet`. */
    onCoveredArea: ComponentProps<typeof MapSheet>['onCoveredArea'];
    /** Returns to the list of the points. */
    onBack: () => void;
    onClose: () => void;
  };

  let {
    taskEditor,
    altitudeUnit,
    speedUnit,
    onSave,
    saving,
    size = $bindable(),
    showsHistory = false,
    onCoveredArea,
    onBack,
    onClose,
  }: Props = $props();

  type RacingRuleSet = keyof typeof RACING_ZONE_NAMES;

  const ruleSet = $derived(taskEditor.rules.ruleSet);
  const types = $derived([
    { value: 'racing' as const, label: m.task_racing() },
    { value: 'aat' as const, label: m.task_aat() },
  ]);
  const descriptions: Record<RacingRuleSet, () => string> = {
    racing: m.task_zones_racing,
    dmst: m.task_zones_dmst,
    fai: m.task_zones_fai,
    grandPrix: m.task_zones_grand_prix,
  };
  const zones = $derived(
    (Object.keys(RACING_ZONE_NAMES) as RacingRuleSet[]).map((value) => ({
      value,
      label: RACING_ZONE_NAMES[value],
      description: descriptions[value](),
    })),
  );

  // The highest values are those that the core accepts.
  const height = $derived({
    detail: m.task_height_limit_detail(),
    quantity: altitudeQuantity(altitudeUnit),
    max: 5000,
    invalid: m.task_height_limit_invalid,
  });
  const speed = $derived({
    detail: m.task_speed_limit_detail(),
    quantity: speedQuantity(speedUnit),
    max: 100,
    invalid: m.task_speed_limit_invalid,
  });
  const limits = $derived([
    { limit: 'maximumStartHeight', label: m.task_maximum_start_height(), ...height } as const,
    { limit: 'maximumStartSpeed', label: m.task_maximum_start_speed(), ...speed } as const,
    { limit: 'minimumFinishHeight', label: m.task_minimum_finish_height(), ...height } as const,
  ]);

  /** Makes space for a text field above the on-screen keyboard. A lower sheet does not scroll. */
  function showCompletePage() {
    size = 'full';
  }

  function select(ruleSet: RuleSet) {
    taskEditor.setRuleSet(ruleSet);
  }
</script>

<MapSheet label={m.task_rules()} bind:size {onCoveredArea}>
  {#snippet header({ compact }: { compact: boolean })}
    <SheetHeader {compact} back={{ label: m.back(), onclick: onBack }} {onClose}>
      <h1>{m.task_rules()}</h1>
      {#if showsHistory && taskEditor.hasSteps}
        <HistoryButtons {taskEditor} variant="plain" />
      {/if}
    </SheetHeader>
  {/snippet}

  <FailureNotice rejected={taskEditor.failed} {onSave} {saving} />
  <div class="rules">
    <InlineChoiceGroup
      name="task-type"
      legend={m.task_type()}
      options={types}
      value={ruleSet === 'aat' ? 'aat' : 'racing'}
      onChange={select}
    />
    {#if ruleSet === 'aat'}
      <div class="time">
        <MinimumTimeStepper
          minutes={taskEditor.rules.minimumMinutes}
          onChange={(minutes) => taskEditor.setMinimumMinutes(minutes)}
          onFocus={showCompletePage}
        />
      </div>
      <p>{m.task_zones_aat()}</p>
    {:else}
      <RadioList
        name="task-zones"
        legend={m.task_default_zones()}
        options={zones}
        value={ruleSet}
        onChange={select}
      />
    {/if}
    {#each limits as { limit, ...field } (limit)}
      <LimitField
        {...field}
        value={taskEditor.rules[LIMIT_FIELDS[limit]]}
        onChange={(value) => taskEditor.setLimit(limit, value)}
        onFocus={showCompletePage}
      />
    {/each}
  </div>
</MapSheet>

<style>
  h1 {
    flex: 1;
    min-width: 0;
    margin: 0;
    font: var(--text-screen-title);
  }

  .rules {
    display: grid;
    gap: var(--space-4);
    padding: var(--space-3) var(--space-4) var(--space-4);
  }

  /* The row has its own padding, and its content is in line with the buttons above it. */
  .time {
    margin-inline: calc(-1 * var(--space-5));
  }

  p {
    margin: 0;
    color: var(--color-text-muted);
    font: var(--text-caption);
  }
</style>
