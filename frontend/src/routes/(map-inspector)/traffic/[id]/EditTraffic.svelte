<!--
@component
A row that lists the data of a traffic target that the pilot changed, and opens a form for all data.
-->

<script lang="ts">
  import type { EnteredValues } from '#lib/protocol/generated/EnteredValues.js';
  import type { ReceivedValues } from '#lib/protocol/generated/ReceivedValues.js';

  import { m } from '#lib/paraglide/messages.js';
  import SheetDialog from '#lib/SheetDialog.svelte';
  import EditTrafficForm from './EditTrafficForm.svelte';
  import { FIELDS, isChanged } from './entered-fields';

  type Props = {
    /** The name of the aircraft for the title of the form. */
    name: string;
    /** The stored values, or `undefined` for an aircraft without a record. */
    entered?: EnteredValues;
    received: ReceivedValues;
    /** Disables the row. An open form stays open. */
    disabled?: boolean;
    onSave: (values: EnteredValues) => Promise<void>;
  };

  let { name, entered, received, disabled = false, onSave }: Props = $props();

  let editing = $state(false);

  /** The labels of the changed fields. A value that is equal to the received one is not a change. */
  const changedFields = $derived(
    FIELDS.filter(({ key }) => {
      let value = entered?.[key];
      return value && isChanged(key, value, received);
    }).map(({ label }) => label()),
  );

  async function save(values: EnteredValues): Promise<void> {
    await onSave(values);
    editing = false;
  }
</script>

<button type="button" {disabled} onclick={() => (editing = true)}>
  <span class="text">
    <span class="label">{m.traffic_edit_label()}</span>
    <span class="description">
      {#if changedFields.length > 0}
        {m.traffic_edit_changed({ fields: changedFields.join(', ') })}
      {:else}
        {m.traffic_edit_description()}
      {/if}
    </span>
  </span>
  <span class="i-mdi-pencil-outline icon" aria-hidden="true"></span>
</button>

<SheetDialog
  open={editing}
  title={m.traffic_edit_heading({ name })}
  description={m.traffic_edit_hint()}
  layout="adaptive"
  onClose={() => (editing = false)}
>
  <EditTrafficForm {entered} {received} onSave={save} />
</SheetDialog>

<style>
  button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: var(--target-min);
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-card);
    background: var(--color-control-surface-raised);
    color: var(--color-text);
    text-align: start;
    cursor: pointer;
  }

  button:active {
    background: var(--color-control-surface-raised-pressed);
  }

  button:focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: -2px;
  }

  button:disabled {
    background: var(--color-disabled-surface);
    color: var(--color-disabled-text);
    cursor: not-allowed;
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .label {
    font: var(--text-row-label);
  }

  .description {
    color: var(--color-normal-text);
    font: var(--text-row-detail);
  }

  button:disabled .description {
    color: inherit;
  }

  .icon {
    flex: none;
    font-size: 1.5rem;
  }
</style>
