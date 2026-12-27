<!--
@component
A size or an angle of a zone. The buttons go to the next usual value, and the pilot can type each value
within the limits.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';

  import { m } from '#lib/paraglide/messages.js';
  import { formatDisplayNumber, parseQuantity } from '#lib/quantity.js';
  import { nearestSteps } from '#lib/task/zone-types.js';
  import SteppedField from './SteppedField.svelte';

  type Props = Pick<ComponentProps<typeof SteppedField>, 'label' | 'detail' | 'onFocus'> & {
    /** The value in this unit. */
    value: number;
    unit: 'km' | '°';
    min: number;
    max: number;
    /** The usual values in ascending order. The buttons use only those within the limits. */
    steps: number[];
    /** Whether the first step follows the last one, as for a bearing. */
    wraps?: boolean;
    onChange: (value: number) => void;
  };

  let {
    label,
    detail,
    value,
    unit,
    min,
    max,
    steps,
    wraps = false,
    onChange,
    onFocus,
  }: Props = $props();

  /** A field shows a size to the meter, because some contests use miles. */
  const decimals = $derived({ min: 0, max: unit === 'km' ? 3 : 1 });
  const rounded = $derived(Number(value.toFixed(decimals.max)));
  const allowed = $derived(steps.filter((step) => step >= min && step <= max));
  const near = $derived(nearestSteps(rounded, allowed));
  const less = $derived(near.less ?? (wraps ? allowed.at(-1) : undefined));
  const more = $derived(near.more ?? (wraps ? allowed[0] : undefined));

  function format(value: number): string {
    return formatDisplayNumber(value, decimals);
  }

  function parse(text: string): number | null {
    let number = parseQuantity(text, { unit, factor: 1, decimals });
    return number === null ? null : Number(number.toFixed(decimals.max));
  }

  /** Returns a number in the form of the shown value, so that an equal number is no change. */
  function normalize(text: string): string {
    let number = parse(text);
    return number === null ? text.trim() : format(number);
  }

  function validate(text: string): string | undefined {
    let number = parse(text);
    if (number !== null && number >= min && number <= max) return undefined;
    return m.task_zone_value_invalid({ min: format(min), max: format(max) });
  }
</script>

<SteppedField
  {label}
  {detail}
  {unit}
  inputmode="decimal"
  value={format(rounded)}
  {normalize}
  {validate}
  onDecrease={less === undefined ? undefined : () => onChange(less)}
  onIncrease={more === undefined ? undefined : () => onChange(more)}
  onSave={(text) => onChange(parse(text)!)}
  {onFocus}
/>
