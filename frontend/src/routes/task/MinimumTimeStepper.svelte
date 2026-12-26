<!--
@component
The minimum time of an AAT. The buttons go to the next multiple of 15 minutes, and the pilot can type each
time.
-->

<script lang="ts">
  import { selectText } from '#lib/field-focus.js';
  import { m } from '#lib/paraglide/messages.js';
  import SavedTextField from '#lib/SavedTextField.svelte';
  import StepperRow from '#lib/StepperRow.svelte';
  import {
    formatMinimumTime,
    MAX_MINIMUM_TIME,
    MIN_MINIMUM_TIME,
    parseMinimumTime,
  } from '#lib/task/minimum-time.js';

  type Props = {
    minutes: number;
    onChange: (minutes: number) => void;
    /** Runs when the pilot starts to type. */
    onFocus: () => void;
  };

  let { minutes, onChange, onFocus }: Props = $props();

  const STEP = 15;
  let field = $state<HTMLElement>();
  const less = $derived((Math.ceil(minutes / STEP) - 1) * STEP);
  const more = $derived((Math.floor(minutes / STEP) + 1) * STEP);

  /** Returns a valid time in the form of the stored value, so that an equal time is no change. */
  function normalize(text: string): string {
    let time = parseMinimumTime(text);
    return time === null ? text.trim() : formatMinimumTime(time);
  }

  function validate(text: string): string | undefined {
    if (parseMinimumTime(text) !== null) return undefined;
    let [min, max] = [MIN_MINIMUM_TIME, MAX_MINIMUM_TIME].map(formatMinimumTime);
    return m.task_minimum_time_invalid({ min, max });
  }

  /**
   * Keeps the field in view when the on-screen keyboard makes the screen lower. The browser does not do
   * this in each case.
   */
  function showFocusedField() {
    field?.querySelector(':focus')?.scrollIntoView({ block: 'nearest' });
  }
</script>

<svelte:window onresize={showFocusedField} />

<StepperRow
  label={m.task_minimum_time()}
  step="{STEP} min"
  atMin={less < MIN_MINIMUM_TIME}
  atMax={more > MAX_MINIMUM_TIME}
  failed={false}
  onDecrease={() => onChange(less)}
  onIncrease={() => onChange(more)}
>
  <div class="field" bind:this={field}>
    <SavedTextField
      label={m.task_minimum_time()}
      labelHidden
      unit="h"
      inputmode="numeric"
      value={formatMinimumTime(minutes)}
      {normalize}
      {validate}
      onfocus={(event) => {
        selectText(event);
        onFocus();
      }}
      onSave={async (text) => onChange(parseMinimumTime(text)!)}
    />
  </div>
</StepperRow>

<style>
  .field {
    /* Without a width, older WebViews use the wide default size of the input to wrap the row. */
    width: 6.25rem;
    min-width: 0;
  }

  .field :global(input) {
    text-align: end;
  }
</style>
