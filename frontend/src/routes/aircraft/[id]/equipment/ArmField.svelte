<!--
@component
The optional arm of an item. The number keyboard of some phones has no minus key, so a
button changes the sign.
-->

<script lang="ts">
  import type { QuantityField } from '#lib/quantity-field.svelte.js';

  import { selectText } from '#lib/field-focus.js';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import TextField from '#lib/TextField.svelte';

  type Props = {
    arm: QuantityField;
    error?: string;
    oninput: () => void;
  };

  let { arm, error, oninput }: Props = $props();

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

<div class="arm">
  <label for={id}>{m.arm_label()}</label>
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
        label={m.arm_label()}
        labelHidden
        unit={arm.quantity.unit}
        inputmode="decimal"
        autocomplete="off"
        enterkeyhint="done"
        hint={m.arm_hint()}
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
