<!--
@component
The button with the three dots in the row of a finished log, and its menu.
-->

<script lang="ts">
  import { DropdownMenu } from 'bits-ui';

  import { closeOnBack } from '#lib/close-on-back.svelte.js';
  import IconButton from '#lib/IconButton.svelte';
  import { m } from '#lib/paraglide/messages.js';

  type Props = {
    /** The accessible name of the button and the menu. It includes the flight. */
    label: string;
    /** Android has a share sheet and no file manager. */
    android: boolean;
    onShare: () => void;
    onDelete: () => void;
  };

  let { label, android, onShare, onDelete }: Props = $props();

  let open = $state(false);

  closeOnBack(
    () => open,
    () => (open = false),
  );
</script>

<DropdownMenu.Root bind:open>
  <DropdownMenu.Trigger>
    {#snippet child({ props })}
      <IconButton {...props} icon="i-mdi-dots-vertical" {label} variant="plain" />
    {/snippet}
  </DropdownMenu.Trigger>
  <DropdownMenu.Portal>
    <DropdownMenu.Content
      align="end"
      aria-label={label}
      class="log-menu"
      collisionPadding={16}
      sideOffset={4}
    >
      <DropdownMenu.Item class="log-menu-item" onSelect={onShare}>
        {#if android}
          <span aria-hidden="true" class="i-mdi-share-variant"></span>
          {m.flights_share()}
        {:else}
          <span aria-hidden="true" class="i-mdi-folder-open-outline"></span>
          {m.flights_show_in_folder()}
        {/if}
      </DropdownMenu.Item>
      <DropdownMenu.Item class="log-menu-item log-menu-delete" onSelect={onDelete}>
        <span aria-hidden="true" class="i-mdi-delete-outline"></span>
        {m.confirm_delete()}
      </DropdownMenu.Item>
    </DropdownMenu.Content>
  </DropdownMenu.Portal>
</DropdownMenu.Root>

<style>
  /* A dialog of the app can open above the menu, so this is below the 100 of `ConfirmDialog`. */
  :global(.log-menu) {
    z-index: 90;
    min-width: 13rem;
    overflow: hidden;
    border: 1px solid var(--color-separator);
    border-radius: var(--radius-card);
    background: var(--color-card-surface);
    box-shadow: var(--shadow-overlay);
    color: var(--color-text);
  }

  /* The highlighted item shows the keyboard position. */
  :global(.log-menu:focus-visible) {
    outline: none;
  }

  :global(.log-menu-item) {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: var(--target-flight);
    padding-inline: var(--space-4) var(--space-5);
    font: var(--text-row-label);
    cursor: pointer;
    outline: none;
    user-select: none;
  }

  :global(.log-menu-item > span) {
    flex: 0 0 auto;
    font-size: 1.5rem;
  }

  :global(.log-menu-item:active, .log-menu-item[data-highlighted]) {
    background: var(--color-control-surface-pressed);
  }

  :global(.log-menu-delete) {
    border-block-start: 1px solid var(--color-separator);
  }

  :global(.log-menu-delete > span) {
    color: var(--color-error-text);
  }
</style>
