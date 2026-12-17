<!--
@component
The arm of an item or a limit for an arm. The number keyboard of some phones has no minus key, so a
button changes the sign.
-->

<script lang="ts">
  import type { QuantityField } from '#lib/quantity-field.svelte.js';

  import { selectText } from '#lib/field-focus.js';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import TextField from '#lib/TextField.svelte';

  type Props = {
    /** Without this property, the field is the optional arm of an item. */
    label?: string;
    hint?: string;
    arm: QuantityField;
    /** The key of the on-screen keyboard. The arm is usually the last field. */
    enterkeyhint?: 'next' | 'done';
    error?: string;
    oninput: () => void;
  };

  let {
    label = m.arm_label(),
    hint = m.arm_hint(),
    arm,
    enterkeyhint = 'done',
    error,
    oninput,
  }: Props = $props();

  const id = $props.id();

  function changeSign(): void {
    arm.text = arm.text.startsWith('-') ? arm.text.slice(1) : `-${arm.text}`;
    oninput();
  }

  /** Keeps the focus in the field, so that the on-screen keyboard stays open. */
  function keepFocus(event: MouseEvent): void {
    event.preventDefault();
  }
</script>

<div class="arm" role="group" aria-label={label}>
  <label for={id}>{label}</label>
  <div class="row">
    <IconButton
      icon="i-mdi-plus-minus-variant"
      label={m.arm_change_sign()}
      onmousedown={keepFocus}
      onclick={changeSign}
    />
    <div class="field">
      <TextField
        {id}
        type="text"
        {label}
        labelHidden
        unit={arm.quantity.unit}
        inputmode="decimal"
        autocomplete="off"
        {enterkeyhint}
        {hint}
        {error}
        onfocus={selectText}
        {oninput}
        bind:value={arm.text}
      />
    </div>
  </div>
</div>

<style>
  .arm {
    display: grid;
    gap: 0.375rem;
  }

  label {
    color: var(--color-text-muted);
    font: var(--text-row-label);
  }

  .row {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .field {
    flex: 1;
    min-width: 0;
  }
</style>
