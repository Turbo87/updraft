<!--
@component
A row with a text field and with a button on each side that changes its value. It is for a page of the
sheet of the task editor.
-->

<script lang="ts">
  import type { ComponentProps } from 'svelte';

  import { selectText } from '#lib/field-focus.js';
  import SavedTextField from '#lib/SavedTextField.svelte';
  import StepperRow from '#lib/StepperRow.svelte';

  type Props = Pick<ComponentProps<typeof StepperRow>, 'label' | 'detail' | 'step'> &
    Pick<
      ComponentProps<typeof SavedTextField>,
      'value' | 'unit' | 'inputmode' | 'normalize' | 'validate'
    > & {
      /** Selects the next lower value. Without it, the button is disabled. */
      onDecrease?: () => void;
      /** Selects the next higher value. Without it, the button is disabled. */
      onIncrease?: () => void;
      /** Receives the typed text when it is valid. */
      onSave: (text: string) => void;
      /** Runs when the pilot starts to type. */
      onFocus: () => void;
    };

  let { label, detail, step, onDecrease, onIncrease, onSave, onFocus, ...field }: Props = $props();

  let element = $state<HTMLElement>();

  /**
   * Keeps the field in view when the on-screen keyboard makes the screen lower. The browser does not do
   * this in each case.
   */
  function showFocusedField() {
    element?.querySelector(':focus')?.scrollIntoView({ block: 'nearest' });
  }
</script>

<svelte:window onresize={showFocusedField} />

<StepperRow
  {label}
  {detail}
  {step}
  atMin={!onDecrease}
  atMax={!onIncrease}
  failed={false}
  onDecrease={() => onDecrease?.()}
  onIncrease={() => onIncrease?.()}
>
  <div class="field" bind:this={element}>
    <SavedTextField
      {...field}
      {label}
      labelHidden
      onfocus={(event) => {
        selectText(event);
        onFocus();
      }}
      onSave={async (text) => onSave(text)}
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
