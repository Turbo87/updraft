<script lang="ts">
  import type { ComponentProps } from 'svelte';

  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';
  import SavedTextField from '#lib/SavedTextField.svelte';

  type Props = Omit<ComponentProps<typeof SavedTextField>, 'onSave'> & {
    /** The text for the value of the preset, or `null` if the preset does not have the value. */
    presetValue: string | null;
    /** Saves the text. `null` is an empty field or the value of the preset. */
    onSave: (text: string | null) => Promise<void>;
    /**
     * The name of a button that changes the sign. The number keyboard of some phones has no
     * minus key. Without this name, the field has no such button.
     */
    signLabel?: string;
  };

  let { presetValue, onSave, signLabel, ...props }: Props = $props();

  let field = $state<SavedTextField>();

  /** Replaces the text and saves it. */
  export function replace(replacement: string): void {
    field?.replace(replacement);
  }

  /** Keeps the focus in the field, so that the on-screen keyboard stays open. */
  function keepFocus(event: MouseEvent): void {
    event.preventDefault();
  }
</script>

<!-- A field with a button that restores the value of the preset. -->
<div class="preset-text-field">
  {#if signLabel}
    <div class="action">
      <IconButton
        icon="i-mdi-plus-minus-variant"
        label={signLabel}
        onmousedown={keepFocus}
        onclick={() => field?.changeSign()}
      />
    </div>
  {/if}
  <SavedTextField
    {...props}
    bind:this={field}
    onSave={(text) => onSave(text === '' || text === presetValue ? null : text)}
  />
  {#if presetValue !== null && props.value !== presetValue}
    <div class="action">
      <IconButton
        icon="i-mdi-undo-variant"
        label={m.restore_preset_value({ value: presetValue })}
        onclick={() => replace(presetValue)}
      />
    </div>
  {/if}
</div>

<style>
  .preset-text-field {
    display: flex;
    gap: var(--space-3);
  }

  .preset-text-field > :global(form) {
    flex: 1;
    min-width: 0;
  }

  /* The margin is the height of the label above the field. */
  .action {
    margin-block-start: calc(1lh + 0.375rem);
    font: var(--text-row-label);
  }
</style>
