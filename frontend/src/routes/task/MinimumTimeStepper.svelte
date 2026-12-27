<!--
@component
The minimum time of an AAT. The buttons go to the next multiple of 15 minutes, and the pilot can type each
time.
-->

<script lang="ts">
  import { m } from '#lib/paraglide/messages.js';
  import {
    formatMinimumTime,
    MAX_MINIMUM_TIME,
    MIN_MINIMUM_TIME,
    parseMinimumTime,
  } from '#lib/task/minimum-time.js';
  import SteppedField from './SteppedField.svelte';

  type Props = {
    minutes: number;
    onChange: (minutes: number) => void;
    /** Runs when the pilot starts to type. */
    onFocus: () => void;
  };

  let { minutes, onChange, onFocus }: Props = $props();

  const STEP = 15;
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
</script>

<SteppedField
  label={m.task_minimum_time()}
  step="{STEP} min"
  unit="h"
  inputmode="numeric"
  value={formatMinimumTime(minutes)}
  {normalize}
  {validate}
  onDecrease={less < MIN_MINIMUM_TIME ? undefined : () => onChange(less)}
  onIncrease={more > MAX_MINIMUM_TIME ? undefined : () => onChange(more)}
  onSave={(text) => onChange(parseMinimumTime(text)!)}
  {onFocus}
/>
